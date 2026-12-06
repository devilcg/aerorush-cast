//! The instant replay: the last seconds of video kept in memory, to show
//! again on every output or to save as a clip
use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app::AppSrc;
use serde::Serialize;

use crate::input::h264::has_keyframe;

/// Whatever the length asked for, never more than this in memory
const MAX_BYTES: usize = 160 * 1024 * 1024;
const SAVE_TIMEOUT: Duration = Duration::from_secs(20);

/// Pictures from one keyframe to the next: a replay starts at one
struct Gop {
    start: Instant,
    chunks: Vec<(Instant, Vec<u8>)>,
    bytes: usize,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct ReplayStatus {
    /// Seconds of video kept right now
    pub seconds: f64,
    pub playing: bool,
    pub last_clip: Option<String>,
    pub error: Option<String>,
}

pub struct Replay {
    gops: Mutex<VecDeque<Gop>>,
    keep_secs: AtomicU64,
    playing: AtomicBool,
    /// After a replay, live video waits for a keyframe: the pictures before
    /// it refer to ones the decoders never had
    resume_on_keyframe: AtomicBool,
    last_clip: Mutex<Option<String>>,
    error: Mutex<Option<String>>,
}

pub type Sink = Arc<dyn Fn(&[u8]) + Send + Sync>;

impl Replay {
    pub fn new(keep_secs: u16) -> Arc<Self> {
        Arc::new(Self {
            gops: Mutex::new(VecDeque::new()),
            keep_secs: AtomicU64::new(keep_secs as u64),
            playing: AtomicBool::new(false),
            resume_on_keyframe: AtomicBool::new(false),
            last_clip: Mutex::new(None),
            error: Mutex::new(None),
        })
    }

    pub fn set_keep(&self, secs: u16) {
        self.keep_secs.store(secs as u64, Ordering::Relaxed);
    }

    pub fn playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    /// Live video: kept, and whether it should go on to the outputs now
    pub fn live(&self, chunk: &[u8]) -> bool {
        self.keep(chunk);
        if self.playing() {
            return false;
        }
        if self.resume_on_keyframe.load(Ordering::Relaxed) {
            if !has_keyframe(chunk) {
                return false;
            }
            self.resume_on_keyframe.store(false, Ordering::Relaxed);
        }
        true
    }

    /// Forget everything, e.g. when the input changes
    pub fn clear(&self) {
        self.gops.lock().unwrap().clear();
    }

    fn keep(&self, chunk: &[u8]) {
        let now = Instant::now();
        let mut gops = self.gops.lock().unwrap();
        if has_keyframe(chunk) || gops.is_empty() {
            if !has_keyframe(chunk) {
                // Nothing to start a replay from yet
                return;
            }
            gops.push_back(Gop {
                start: now,
                chunks: Vec::new(),
                bytes: 0,
            });
        }
        let gop = gops.back_mut().expect("pushed above");
        gop.bytes += chunk.len();
        gop.chunks.push((now, chunk.to_vec()));
        let keep = Duration::from_secs(self.keep_secs.load(Ordering::Relaxed));
        // The oldest go while the next one still starts early enough
        while gops.len() > 1 && now.duration_since(gops[1].start) >= keep {
            gops.pop_front();
        }
        let mut total: usize = gops.iter().map(|g| g.bytes).sum();
        while gops.len() > 1 && total > MAX_BYTES {
            total -= gops.pop_front().map(|g| g.bytes).unwrap_or(0);
        }
    }

    fn snapshot(&self) -> Vec<(Instant, Vec<u8>)> {
        self.snapshot_since(None)
    }

    /// From the last keyframe at or before `since` (all of it if `None`
    /// or if nothing is that old)
    fn snapshot_since(&self, since: Option<Instant>) -> Vec<(Instant, Vec<u8>)> {
        let gops = self.gops.lock().unwrap();
        let first = since
            .and_then(|at| gops.iter().rposition(|g| g.start <= at))
            .unwrap_or(0);
        gops.iter()
            .skip(first)
            .flat_map(|g| g.chunks.iter().cloned())
            .collect()
    }

    pub fn status(&self) -> ReplayStatus {
        let seconds = {
            let gops = self.gops.lock().unwrap();
            match (gops.front(), gops.back().and_then(|g| g.chunks.last())) {
                (Some(first), Some((last, _))) => last.duration_since(first.start).as_secs_f64(),
                _ => 0.0,
            }
        };
        ReplayStatus {
            seconds,
            playing: self.playing(),
            last_clip: self.last_clip.lock().unwrap().clone(),
            error: self.error.lock().unwrap().clone(),
        }
    }

    /// Shows what's kept on every output, at the pace it came in. Live
    /// video waits meanwhile; `done` runs at the end
    pub fn play(
        self: &Arc<Self>,
        sink: Sink,
        done: impl FnOnce() + Send + 'static,
    ) -> Result<(), String> {
        let chunks = self.snapshot();
        if chunks.is_empty() {
            return Err("Nothing to replay yet".into());
        }
        if self.playing.swap(true, Ordering::Relaxed) {
            return Err("Already replaying".into());
        }
        let this = Arc::clone(self);
        thread::Builder::new()
            .name("replay".into())
            .spawn(move || {
                let started = Instant::now();
                let first = chunks[0].0;
                for (at, chunk) in &chunks {
                    let due = started + at.duration_since(first);
                    if let Some(wait) = due.checked_duration_since(Instant::now()) {
                        thread::sleep(wait);
                    }
                    sink(chunk);
                }
                this.resume_on_keyframe.store(true, Ordering::Relaxed);
                this.playing.store(false, Ordering::Relaxed);
                done();
            })
            .map_err(|e| {
                self.playing.store(false, Ordering::Relaxed);
                e.to_string()
            })?;
        Ok(())
    }

    /// Writes what's kept to `dir` as an MP4; returns the file's name
    pub fn save(&self, dir: &Path, stem: &str) -> Result<String, String> {
        self.save_since(dir, stem, None)
    }

    /// Only what came after `since` (from the keyframe before it)
    pub fn save_since(
        &self,
        dir: &Path,
        stem: &str,
        since: Option<Instant>,
    ) -> Result<String, String> {
        let chunks = self.snapshot_since(since);
        if chunks.is_empty() {
            return Err("Nothing to save yet".into());
        }
        std::fs::create_dir_all(dir).map_err(|e| format!("Can't use {}: {e}", dir.display()))?;
        let name = format!("{stem}.mp4");
        let path = dir.join(&name);
        let result = write_mp4(&path, &chunks);
        match &result {
            Ok(()) => {
                eprintln!("[replay] saved {}", path.display());
                *self.last_clip.lock().unwrap() = Some(name.clone());
                *self.error.lock().unwrap() = None;
            }
            Err(e) => {
                let _ = std::fs::remove_file(&path);
                *self.error.lock().unwrap() = Some(e.clone());
            }
        }
        result.map(|_| name)
    }
}

/// Timed by when each chunk arrived, so the clip plays at the real speed
fn write_mp4(path: &Path, chunks: &[(Instant, Vec<u8>)]) -> Result<(), String> {
    gst::init().map_err(|e| e.to_string())?;
    let pipeline = gst::Pipeline::new();
    let make = |name: &str| {
        gst::ElementFactory::make(name)
            .build()
            .map_err(|e| format!("{name}: {e}"))
    };
    let appsrc = gst::ElementFactory::make("appsrc")
        .property("format", gst::Format::Time)
        .property(
            "caps",
            gst::Caps::builder("video/x-h264")
                .field("stream-format", "byte-stream")
                .field("alignment", "stream")
                .build(),
        )
        .build()
        .map_err(|e| format!("appsrc: {e}"))?;
    let parse = make("h264parse")?;
    let mux = make("mp4mux")?;
    let sink = gst::ElementFactory::make("filesink")
        .property("location", path.to_string_lossy().as_ref())
        .build()
        .map_err(|e| format!("filesink: {e}"))?;
    pipeline
        .add_many([&appsrc, &parse, &mux, &sink])
        .map_err(|e| e.to_string())?;
    gst::Element::link_many([&appsrc, &parse, &mux, &sink]).map_err(|e| e.to_string())?;
    // As in recording.rs: a picture h264parse leaves without a time gets
    // the previous one's, which mp4mux needs
    if let Some(pad) = parse.static_pad("src") {
        let last = Mutex::new(None::<gst::ClockTime>);
        pad.add_probe(gst::PadProbeType::BUFFER, move |_, info| {
            if let Some(gst::PadProbeData::Buffer(ref mut buffer)) = info.data {
                let mut last = last.lock().unwrap();
                match buffer.pts() {
                    Some(pts) => *last = Some(pts),
                    None => {
                        let buffer = buffer.make_mut();
                        buffer.set_pts(*last);
                        buffer.set_dts(*last);
                    }
                }
            }
            gst::PadProbeReturn::Ok
        });
    }
    let appsrc = appsrc
        .dynamic_cast::<AppSrc>()
        .map_err(|_| "appsrc".to_string())?;
    pipeline
        .set_state(gst::State::Playing)
        .map_err(|e| format!("Couldn't save the replay: {e}"))?;
    let first = chunks[0].0;
    for (at, chunk) in chunks {
        let mut buffer = gst::Buffer::from_slice(chunk.clone());
        let pts = gst::ClockTime::from_nseconds(at.duration_since(first).as_nanos() as u64);
        if let Some(b) = buffer.get_mut() {
            b.set_pts(pts);
            b.set_dts(pts);
        }
        if appsrc.push_buffer(buffer).is_err() {
            break;
        }
    }
    let _ = appsrc.end_of_stream();
    let result = match pipeline.bus().and_then(|bus| {
        bus.timed_pop_filtered(
            gst::ClockTime::from_mseconds(SAVE_TIMEOUT.as_millis() as u64),
            &[gst::MessageType::Eos, gst::MessageType::Error],
        )
    }) {
        Some(msg) => match msg.view() {
            gst::MessageView::Error(e) => Err(format!("Couldn't save the replay: {}", e.error())),
            _ => Ok(()),
        },
        None => Err("Saving the replay took too long".into()),
    };
    let _ = pipeline.set_state(gst::State::Null);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDR: &[u8] = &[0, 0, 0, 1, 0x65, 0x88];
    const P: &[u8] = &[0, 0, 0, 1, 0x41, 0x9a];

    #[test]
    fn waits_for_a_keyframe_and_counts_time() {
        let r = Replay::new(30);
        assert!(r.live(P));
        assert_eq!(r.snapshot().len(), 0);
        assert!(r.live(IDR));
        assert!(r.live(P));
        assert_eq!(r.snapshot().len(), 2);
        assert!(!r.status().playing);
    }

    #[test]
    fn live_after_a_replay_waits_for_a_keyframe() {
        let r = Replay::new(30);
        r.live(IDR);
        r.resume_on_keyframe.store(true, Ordering::Relaxed);
        assert!(!r.live(P));
        assert!(r.live(IDR));
        assert!(r.live(P));
    }

    #[test]
    fn a_window_starts_at_the_keyframe_before_it() {
        let r = Replay::new(30);
        r.live(IDR);
        r.live(P);
        std::thread::sleep(Duration::from_millis(5));
        let mid = Instant::now();
        std::thread::sleep(Duration::from_millis(5));
        r.live(IDR);
        r.live(P);
        assert_eq!(r.snapshot_since(Some(mid)).len(), 4);
        assert_eq!(r.snapshot_since(Some(Instant::now())).len(), 2);
        assert_eq!(r.snapshot_since(None).len(), 4);
    }

    #[test]
    fn drops_old_gops() {
        let r = Replay::new(0);
        r.live(IDR);
        r.live(P);
        r.live(IDR);
        // Keeping 0 s still leaves the newest keyframe to start from
        assert_eq!(r.gops.lock().unwrap().len(), 1);
    }
}
