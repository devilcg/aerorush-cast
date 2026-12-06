//! Draws the pilot and the clock into H.264 video: ffmpeg decodes it, draws
//! the text, and the Pi's encoder makes H.264 again. Everything downstream
//! (HDMI, browsers, streams, recordings) gets the new picture. Until it has
//! pictures, and whenever it stops having them, the video goes on unchanged
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::input::h264::has_keyframe;
use crate::input::hevc::{
    BITRATE_KBPS, FIRST_PICTURE, KEYFRAME_FRAMES, MAX_FPS, OnPicture, RESTART_PAUSE, RETRY,
    STALLED, STOP_AFTER_INPUT, STOP_AFTER_KILL, STOP_AFTER_TERM, bitstream_filters, exited_within,
    log_errors, read_pictures,
};

const INPUT_QUEUE: usize = 1024;
/// Pictures this recent count as coming out
const FRESH: Duration = Duration::from_millis(700);

struct Running {
    child: Child,
    input: SyncSender<Vec<u8>>,
    started: Instant,
    generation: u64,
    software: bool,
    refused: Arc<AtomicBool>,
}

pub struct Burner {
    on_picture: OnPicture,
    running: Mutex<Option<Running>>,
    last_out: Arc<AtomicU64>,
    retry_at: Mutex<Option<Instant>>,
    stopped_at: Mutex<Option<Instant>>,
    /// The hardware decoder didn't work out: decode in software instead
    software: AtomicBool,
}

impl Burner {
    pub fn new(on_picture: OnPicture) -> Arc<Self> {
        Arc::new(Self {
            on_picture,
            running: Mutex::new(None),
            last_out: Arc::new(AtomicU64::new(0)),
            retry_at: Mutex::new(None),
            stopped_at: Mutex::new(None),
            software: AtomicBool::new(false),
        })
    }

    pub fn active(&self) -> bool {
        self.running.lock().unwrap().is_some()
    }

    /// Feed H.264; returns whether its pictures come out of here instead,
    /// i.e. the caller should not send `chunk` on itself
    pub fn push(&self, chunk: &[u8], filters: &str, generation: u64) -> bool {
        let mut running = self.running.lock().unwrap();
        if let Some(r) = running.as_mut() {
            let reason = if r.generation != generation {
                Some("the text changed".to_string())
            } else {
                self.failed(r)
            };
            if let Some(reason) = reason {
                if reason != "the text changed" {
                    eprintln!("[burn] stopped working ({reason})");
                    // Nothing ever came out of the hardware decoder: try
                    // without it
                    let never = self.last_out.load(Ordering::Relaxed) == 0;
                    if !r.software && (never || r.refused.load(Ordering::Relaxed)) {
                        eprintln!("[burn] decoding in software from now on");
                        self.software.store(true, Ordering::Relaxed);
                    }
                    *self.retry_at.lock().unwrap() = Some(Instant::now() + RETRY);
                }
                retire(running.take());
                *self.stopped_at.lock().unwrap() = Some(Instant::now());
            }
        }
        if running.is_none() {
            // A decoder can only start from a keyframe
            if !has_keyframe(chunk) || !self.may_start() {
                return false;
            }
            match self.start(filters, generation) {
                Ok(r) => *running = Some(r),
                Err(e) => {
                    eprintln!("[burn] can't start: {e}");
                    *self.retry_at.lock().unwrap() = Some(Instant::now() + RETRY);
                    return false;
                }
            }
        }
        let r = running.as_mut().expect("started above");
        match r.input.try_send(chunk.to_vec()) {
            Ok(()) | Err(TrySendError::Disconnected(_)) => {}
            Err(TrySendError::Full(_)) => {}
        }
        self.fresh()
    }

    pub fn stop(&self) {
        if let Some(r) = self.running.lock().unwrap().take() {
            println!("[burn] text off");
            retire(Some(r));
            *self.stopped_at.lock().unwrap() = Some(Instant::now());
        }
        *self.retry_at.lock().unwrap() = None;
    }

    fn may_start(&self) -> bool {
        let now = Instant::now();
        if self.retry_at.lock().unwrap().is_some_and(|at| now < at) {
            return false;
        }
        self.stopped_at
            .lock()
            .unwrap()
            .is_none_or(|at| at.elapsed() >= RESTART_PAUSE)
    }

    fn fresh(&self) -> bool {
        let last = self.last_out.load(Ordering::Relaxed);
        last != 0 && now_millis().saturating_sub(last) < FRESH.as_millis() as u64
    }

    fn failed(&self, r: &mut Running) -> Option<String> {
        if let Ok(Some(status)) = r.child.try_wait() {
            return Some(format!("ffmpeg exited, {status}"));
        }
        let last = self.last_out.load(Ordering::Relaxed);
        if last == 0 {
            return (r.started.elapsed() > FIRST_PICTURE).then(|| "no pictures came out".into());
        }
        (now_millis().saturating_sub(last) > STALLED.as_millis() as u64)
            .then(|| "pictures stopped coming out".into())
    }

    fn start(&self, filters: &str, generation: u64) -> Result<Running, String> {
        self.last_out.store(0, Ordering::Relaxed);
        let software = self.software.load(Ordering::Relaxed);
        let mut command = Command::new("ffmpeg");
        command
            .args(ffmpeg_args(filters, software))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // See hevc.rs: one left behind holds the codec
        unsafe {
            command.pre_exec(|| {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut child = command.spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "ffmpeg isn't installed".to_string(),
            _ => format!("ffmpeg: {e}"),
        })?;
        let (Some(mut stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            let _ = child.kill();
            return Err("ffmpeg's pipes".into());
        };
        let (input, chunks) = mpsc::sync_channel::<Vec<u8>>(INPUT_QUEUE);
        let refused = Arc::new(AtomicBool::new(false));
        let spawned = thread::Builder::new()
            .name("burn-in".into())
            .spawn(move || {
                for chunk in chunks {
                    if stdin.write_all(&chunk).is_err() {
                        break;
                    }
                }
            })
            .and_then(|_| {
                let on_picture = Arc::clone(&self.on_picture);
                let last_out = Arc::clone(&self.last_out);
                thread::Builder::new()
                    .name("burn-out".into())
                    .spawn(move || read_pictures(stdout, &on_picture, &last_out))
            })
            .and_then(|_| {
                let refused = Arc::clone(&refused);
                thread::Builder::new()
                    .name("burn-log".into())
                    .spawn(move || log_errors(stderr, &refused))
            });
        if let Err(e) = spawned {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e.to_string());
        }
        println!(
            "[burn] drawing text into the video (ffmpeg, {} decoder)",
            if software { "software" } else { "hardware" }
        );
        Ok(Running {
            child,
            input,
            started: Instant::now(),
            generation,
            software,
            refused,
        })
    }
}

impl Drop for Burner {
    fn drop(&mut self) {
        if let Some(r) = self.running.lock().unwrap().take() {
            stop_gently(r);
        }
    }
}

/// H.264 in on stdin, H.264 with the text out on stdout
pub fn ffmpeg_args(filters: &str, software: bool) -> Vec<String> {
    let decoder: &[&str] = if software {
        &["-threads", "2"]
    } else {
        &["-c:v", "h264_v4l2m2m"]
    };
    let vf = format!("fps={MAX_FPS},format=yuv420p,{filters}");
    // For trying it on a computer without the Pi's encoder, e.g. libx264
    let encoder = std::env::var("AERORUSH_BURN_ENCODER").unwrap_or_else(|_| "h264_v4l2m2m".into());
    let mut args: Vec<String> = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostats",
        "-flags",
        "low_delay",
        "-probesize",
        "32",
        "-analyzeduration",
        "0",
        // The goggles' pictures carry no times: take them as they arrive,
        // so `fps` keeps every other one of 60 rather than guessing 25
        "-use_wallclock_as_timestamps",
        "1",
    ]
    .iter()
    .chain(decoder)
    .chain(&["-f", "h264", "-i", "pipe:0"])
    .map(|a| a.to_string())
    .collect();
    args.extend(
        [
            "-vf",
            &vf,
            "-fpsmax",
            &MAX_FPS.to_string(),
            "-c:v",
            &encoder,
            "-b:v",
            &format!("{BITRATE_KBPS}k"),
            "-g",
            &KEYFRAME_FRAMES.to_string(),
            "-bf",
            "0",
            "-bsf:v",
            &bitstream_filters(),
            "-flush_packets",
            "1",
            "-f",
            "h264",
            "pipe:1",
        ]
        .iter()
        .map(|a| a.to_string()),
    );
    args
}

fn retire(running: Option<Running>) {
    if let Some(r) = running {
        let _ = thread::Builder::new()
            .name("burn-stop".into())
            .spawn(move || stop_gently(r));
    }
}

/// As hevc.rs: out of input first, then asked, then made to
fn stop_gently(r: Running) {
    let Running {
        mut child, input, ..
    } = r;
    drop(input);
    if exited_within(&mut child, STOP_AFTER_INPUT) {
        return;
    }
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) };
    if exited_within(&mut child, STOP_AFTER_TERM) {
        return;
    }
    let _ = child.kill();
    if !exited_within(&mut child, STOP_AFTER_KILL) {
        eprintln!(
            "[burn] ffmpeg (pid {}) won't exit; the Pi may need restarting for its video codec to work again",
            child.id()
        );
    }
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_decoder_and_text() {
        let args = ffmpeg_args("drawtext=x=1", false).join(" ");
        assert!(args.contains("-c:v h264_v4l2m2m -f h264 -i pipe:0"));
        assert!(args.contains("-vf fps=30,format=yuv420p,drawtext=x=1"));
        assert!(args.ends_with("-f h264 pipe:1"));
    }

    #[test]
    fn software_decoder() {
        let args = ffmpeg_args("drawtext", true).join(" ");
        assert!(args.contains("-threads 2 -f h264 -i pipe:0"));
    }
}
