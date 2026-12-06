//! What the box does on its own during a RotorHazard race: records it,
//! and keeps this seat's best lap as a clip
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use super::replay::Replay;
use super::{Race, RaceEvent};
use crate::output::recording::{Recorder, sanitize_label};

/// Recording goes on this long after the race ends, for the landing
const AFTER_RACE: Duration = Duration::from_secs(5);
/// A lap clip starts this much before the lap did
const LAP_LEAD_IN: Duration = Duration::from_secs(2);
/// ...and is saved this long after it ended
const LAP_TAIL: Duration = Duration::from_secs(1);

pub fn start(race: Arc<Race>, recorder: Arc<Recorder>, replay: Arc<Replay>) {
    let events = race.subscribe();
    let _ = thread::Builder::new()
        .name("race-auto".into())
        .spawn(move || run(events, &race, &recorder, &replay));
}

#[derive(Default)]
struct Heat {
    /// The recording this started, to stop only that one
    recording: bool,
    stop_at: Option<Instant>,
    best_clip: Option<PathBuf>,
    /// A best lap waiting for its tail before it's saved
    lap: Option<(u32, u64, Instant)>,
}

fn run(events: Receiver<RaceEvent>, race: &Race, recorder: &Recorder, replay: &Replay) {
    let mut heat = Heat::default();
    loop {
        let event = match events.recv_timeout(Duration::from_millis(250)) {
            Ok(e) => Some(e),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let cfg = race.cfg().rotorhazard;
        match event {
            Some(RaceEvent::Started) => {
                heat.best_clip = None;
                heat.lap = None;
                // The last race's recording, still in its tail, ends now
                if heat.stop_at.take().is_some() && recorder.is_active() {
                    let _ = recorder.stop();
                    heat.recording = false;
                }
                if cfg.enabled && cfg.auto_record && !recorder.is_active() {
                    match recorder.start() {
                        Ok(()) => {
                            println!("[race] recording the race");
                            heat.recording = true;
                        }
                        Err(e) => eprintln!("[race] can't record the race: {e}"),
                    }
                }
            }
            Some(RaceEvent::Ended) => {
                if heat.recording {
                    heat.stop_at = Some(Instant::now() + AFTER_RACE);
                }
            }
            Some(RaceEvent::BestLap { number, ms }) if cfg.enabled && cfg.best_lap_clips => {
                heat.lap = Some((number, ms, Instant::now()));
            }
            Some(RaceEvent::BestLap { .. }) => {}
            None => {}
        }
        if let Some((number, ms, ended)) = heat.lap
            && ended.elapsed() >= LAP_TAIL
        {
            heat.lap = None;
            save_lap(race, recorder, replay, &mut heat, number, ms, ended);
        }
        if heat.stop_at.is_some_and(|at| Instant::now() >= at) {
            heat.stop_at = None;
            heat.recording = false;
            if recorder.is_active() {
                println!("[race] race over, recording stopped");
                if let Err(e) = recorder.stop() {
                    eprintln!("[race] {e}");
                }
            }
        }
    }
}

/// The new best replaces this heat's earlier one: one clip per heat
fn save_lap(
    race: &Race,
    recorder: &Recorder,
    replay: &Replay,
    heat: &mut Heat,
    number: u32,
    ms: u64,
    ended: Instant,
) {
    let since = ended.checked_sub(Duration::from_millis(ms) + LAP_LEAD_IN);
    let dir = recorder.dir();
    let pilot = sanitize_label(&race.pilot());
    let secs = format!("{}.{:03}", ms / 1000, ms % 1000);
    let stem = match pilot.is_empty() {
        true => format!("bestlap-{}-L{number}-{secs}s", stamp()),
        false => format!("bestlap-{pilot}-{}-L{number}-{secs}s", stamp()),
    };
    match replay.save_since(&dir, &stem, since) {
        Ok(name) => {
            println!("[race] best lap {number} ({secs} s) saved as {name}");
            if let Some(old) = heat.best_clip.replace(dir.join(&name)) {
                let _ = std::fs::remove_file(old);
            }
        }
        Err(e) => eprintln!("[race] couldn't save the best lap: {e}"),
    }
}

fn stamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&now, &mut tm) };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}
