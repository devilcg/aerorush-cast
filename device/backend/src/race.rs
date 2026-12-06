//! Race and classroom tools: who's flying and a clock, drawn into the
//! picture; lap times from a RotorHazard timer; the instant replay; a QR
//! code to take a recording home
pub mod auto;
pub mod burn;
pub mod downloads;
pub mod replay;
pub mod rotorhazard;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::settings::RaceSettings;

/// How often the text drawn into the picture is brought up to date
const TEXT_EVERY: Duration = Duration::from_millis(100);

/// Fonts tried for the text, first found wins: Hangul needs Nanum or Noto CJK
const FONTS: [&str; 5] = [
    "/usr/share/fonts/truetype/nanum/NanumGothicBold.ttf",
    "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/freefont/FreeSansBold.ttf",
];

/// Bumped whenever what's drawn into the picture changes shape (on/off,
/// size, which lines): converters started before then start again
static BURN_GENERATION: AtomicU64 = AtomicU64::new(1);
static RACE: OnceLock<Arc<Race>> = OnceLock::new();

pub fn burn_generation() -> u64 {
    BURN_GENERATION.load(Ordering::Relaxed)
}

/// The one started by `main`, for code far from it (the converters)
pub fn get() -> Option<&'static Arc<Race>> {
    RACE.get()
}

/// What RotorHazard last said about this box's seat
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Heat {
    pub status: RaceStatus,
    /// When the race started (or will, while staging), on this box's clock
    #[serde(skip)]
    pub started: Option<Instant>,
    /// When the race was seen to end
    #[serde(skip)]
    pub ended: Option<Instant>,
    pub pilot: Option<String>,
    pub laps: u32,
    pub last_lap: Option<String>,
    pub best_lap: Option<String>,
    /// The last lap's time, for cutting its clip
    #[serde(skip)]
    pub last_lap_ms: Option<u64>,
    #[serde(skip)]
    pub best_lap_ms: Option<u64>,
    pub finished: bool,
}

/// What happened in a race, for whatever acts on it (see `auto`)
#[derive(Clone, Debug, PartialEq)]
pub enum RaceEvent {
    /// Staging or racing began
    Started,
    Ended,
    /// A lap that's this seat's best of the heat so far
    BestLap {
        number: u32,
        ms: u64,
    },
}

impl Heat {
    /// What changed from `before` to `self`
    pub fn events(&self, before: &Heat) -> Vec<RaceEvent> {
        let running = |s: RaceStatus| matches!(s, RaceStatus::Staging | RaceStatus::Racing);
        let mut out = Vec::new();
        if running(self.status) && !running(before.status) {
            out.push(RaceEvent::Started);
        }
        if self.status == RaceStatus::Done && running(before.status) {
            out.push(RaceEvent::Ended);
        }
        if self.laps > before.laps
            && let (Some(last), Some(best)) = (self.last_lap_ms, self.best_lap_ms)
            && last == best
        {
            out.push(RaceEvent::BestLap {
                number: self.laps,
                ms: last,
            });
        }
        out
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RaceStatus {
    #[default]
    Ready,
    Staging,
    Racing,
    Done,
}

impl RaceStatus {
    pub fn from_rotorhazard(code: i64) -> Self {
        match code {
            1 => Self::Racing,
            2 => Self::Done,
            3 => Self::Staging,
            _ => Self::Ready,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TimerLink {
    pub connected: bool,
    pub error: Option<String>,
}

#[derive(Default)]
struct Stopwatch {
    started: Option<Instant>,
    banked: Duration,
}

impl Stopwatch {
    fn elapsed(&self, now: Instant) -> Duration {
        self.banked + self.started.map(|s| now - s).unwrap_or_default()
    }
}

#[derive(Default)]
struct State {
    stopwatch: Stopwatch,
    heat: Heat,
    events: Option<std::sync::mpsc::Sender<RaceEvent>>,
    link: TimerLink,
    replaying: bool,
}

/// Lines drawn into the picture; empty ones aren't drawn
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Lines {
    pub pilot: String,
    pub clock: String,
    pub laps: String,
}

#[derive(Serialize)]
pub struct RaceInfo {
    pub pilot: String,
    pub lines: Lines,
    pub stopwatch_running: bool,
    pub timer: TimerLink,
    pub heat: Heat,
    pub burning: bool,
    pub font: Option<String>,
}

pub struct Race {
    cfg: RwLock<RaceSettings>,
    state: Mutex<State>,
    text_dir: PathBuf,
    font: Option<PathBuf>,
}

impl Race {
    pub fn start(cfg: &RaceSettings) -> Arc<Self> {
        let text_dir = text_dir();
        if let Err(e) = fs::create_dir_all(&text_dir) {
            eprintln!("[race] can't use {}: {e}", text_dir.display());
        }
        let font = FONTS.iter().map(PathBuf::from).find(|p| p.exists());
        if font.is_none() {
            eprintln!("[race] no font found for the overlay; install fonts-nanum");
        }
        let race = Arc::new(Self {
            cfg: RwLock::new(cfg.clone()),
            state: Mutex::new(State::default()),
            text_dir,
            font,
        });
        let _ = RACE.set(Arc::clone(&race));
        race.write_texts(&Lines::default());
        let writer = Arc::clone(&race);
        let _ = thread::Builder::new()
            .name("race-text".into())
            .spawn(move || writer.keep_texts());
        race
    }

    pub fn cfg(&self) -> RaceSettings {
        self.cfg.read().unwrap().clone()
    }

    pub fn set_cfg(&self, cfg: &RaceSettings) {
        let mut current = self.cfg.write().unwrap();
        let shape = |c: &RaceSettings| {
            (
                c.overlay,
                c.show_pilot,
                c.show_clock,
                c.show_laps,
                c.text_percent,
            )
        };
        if shape(&current) != shape(cfg) {
            BURN_GENERATION.fetch_add(1, Ordering::Relaxed);
        }
        *current = cfg.clone();
    }

    /// Whether the text is drawn into the picture
    pub fn burning(&self) -> bool {
        self.cfg.read().unwrap().overlay && self.font.is_some()
    }

    /// The pilot now: from the heat on the timer, when it says, otherwise
    /// the one typed in
    pub fn pilot(&self) -> String {
        let cfg = self.cfg();
        if cfg.rotorhazard.enabled && cfg.rotorhazard.use_heat_pilot {
            let st = self.state.lock().unwrap();
            if st.link.connected
                && let Some(p) = st.heat.pilot.as_ref().filter(|p| !p.trim().is_empty())
            {
                return p.clone();
            }
        }
        cfg.pilot.trim().to_string()
    }

    pub fn stopwatch(&self, action: &str) -> Result<(), String> {
        let mut st = self.state.lock().unwrap();
        let now = Instant::now();
        let sw = &mut st.stopwatch;
        match action {
            "start" => {
                if sw.started.is_none() {
                    sw.started = Some(now);
                }
            }
            "stop" => {
                if let Some(s) = sw.started.take() {
                    sw.banked += now - s;
                }
            }
            "reset" => *sw = Stopwatch::default(),
            other => return Err(format!("No timer action '{other}'")),
        }
        Ok(())
    }

    pub fn set_heat(&self, update: impl FnOnce(&mut Heat)) {
        let mut st = self.state.lock().unwrap();
        let before = st.heat.clone();
        update(&mut st.heat);
        let events = st.heat.events(&before);
        if let Some(tx) = &st.events {
            for e in events {
                let _ = tx.send(e);
            }
        }
    }

    /// Where race events go from now on
    pub fn subscribe(&self) -> std::sync::mpsc::Receiver<RaceEvent> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.state.lock().unwrap().events = Some(tx);
        rx
    }

    pub fn set_link(&self, link: TimerLink) {
        let mut st = self.state.lock().unwrap();
        if !link.connected {
            st.heat = Heat::default();
        }
        st.link = link;
    }

    pub fn set_replaying(&self, on: bool) {
        self.state.lock().unwrap().replaying = on;
    }

    pub fn info(&self) -> RaceInfo {
        let lines = self.lines(Instant::now());
        let pilot = self.pilot();
        let burning = self.burning();
        let st = self.state.lock().unwrap();
        RaceInfo {
            pilot,
            lines,
            stopwatch_running: st.stopwatch.started.is_some(),
            timer: st.link.clone(),
            heat: st.heat.clone(),
            burning,
            font: self.font.as_ref().map(|f| f.display().to_string()),
        }
    }

    /// What the picture says at `now`
    pub fn lines(&self, now: Instant) -> Lines {
        let cfg = self.cfg();
        let pilot = self.pilot();
        let st = self.state.lock().unwrap();
        let use_timer = cfg.rotorhazard.enabled && st.link.connected;
        let mut lines = Lines::default();
        if cfg.show_pilot || st.replaying {
            lines.pilot = match (st.replaying, pilot.is_empty()) {
                (true, true) => "REPLAY".into(),
                (true, false) => format!("REPLAY · {pilot}"),
                (false, _) => pilot,
            };
        }
        if cfg.show_clock {
            lines.clock = if use_timer {
                heat_clock(&st.heat, now)
            } else {
                clock(st.stopwatch.elapsed(now).as_secs_f64())
            };
        }
        if cfg.show_laps && use_timer {
            let h = &st.heat;
            let mut parts = Vec::new();
            if h.laps > 0 {
                parts.push(format!("LAP {}", h.laps));
            }
            if let Some(last) = &h.last_lap {
                parts.push(last.clone());
            }
            if let Some(best) = &h.best_lap {
                parts.push(format!("BEST {best}"));
            }
            lines.laps = parts.join("  ");
        }
        lines
    }

    /// The `drawtext` filters, while the text is drawn into the picture.
    /// They read the text from files this keeps up to date
    pub fn filters(&self) -> Option<String> {
        if !self.burning() {
            return None;
        }
        let cfg = self.cfg();
        let font = self.font.as_ref()?;
        let size = format!("h*{}/100", cfg.text_percent);
        let small = format!("h*{}/100", (cfg.text_percent as u32 * 3 / 4).max(2));
        let margin = "h*0.03";
        let common = |file: &str, color: &str, size: &str| {
            format!(
                "drawtext=fontfile='{}':textfile='{}':reload=1:expansion=none:fontcolor=white:fontsize={size}:box=1:boxcolor={color}:boxborderw=10",
                escape(font),
                escape(&self.text_dir.join(file)),
            )
        };
        let mut parts = Vec::new();
        // The replay label goes where the pilot is, so that one is always on
        parts.push(format!(
            "{}:x={margin}:y={margin}",
            common("pilot.txt", "0xF5770F@0.85", &size)
        ));
        if cfg.show_clock {
            parts.push(format!(
                "{}:x=w-tw-{margin}:y={margin}",
                common("clock.txt", "black@0.6", &size)
            ));
        }
        if cfg.show_laps {
            parts.push(format!(
                "{}:x=w-tw-{margin}:y={margin}+h*{}/100",
                common("laps.txt", "black@0.6", &small),
                cfg.text_percent as u32 * 17 / 10,
            ));
        }
        Some(parts.join(","))
    }

    fn keep_texts(&self) {
        let mut last = None;
        loop {
            let lines = self.lines(Instant::now());
            if last.as_ref() != Some(&lines) {
                self.write_texts(&lines);
                last = Some(lines);
            }
            thread::sleep(TEXT_EVERY);
        }
    }

    /// Each file swapped in whole, so `drawtext` never reads half of one
    fn write_texts(&self, lines: &Lines) {
        for (name, text) in [
            ("pilot.txt", &lines.pilot),
            ("clock.txt", &lines.clock),
            ("laps.txt", &lines.laps),
        ] {
            let path = self.text_dir.join(name);
            let tmp = path.with_extension("tmp");
            // drawtext draws nothing for an empty file, box included
            if fs::write(&tmp, text)
                .and_then(|_| fs::rename(&tmp, &path))
                .is_err()
            {
                eprintln!("[race] can't write {}", path.display());
            }
        }
    }
}

/// RAM, not the card: the text changes ten times a second
fn text_dir() -> PathBuf {
    let shm = Path::new("/dev/shm");
    let base = if shm.is_dir() {
        shm.to_path_buf()
    } else {
        std::env::temp_dir()
    };
    base.join("aerorush-cast")
}

/// For a value inside a quoted filter option: `\` and `'` and `:`
fn escape(path: &Path) -> String {
    path.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace(':', "\\:")
}

/// `m:ss.t`, with a minus while counting down to the start
pub fn clock(secs: f64) -> String {
    let negative = secs < 0.0;
    let tenths = (secs.abs() * 10.0).floor() as u64;
    let (m, s, t) = (tenths / 600, (tenths / 10) % 60, tenths % 10);
    format!("{}{m}:{s:02}.{t}", if negative { "-" } else { "" })
}

fn heat_clock(heat: &Heat, now: Instant) -> String {
    let since = |start: Instant, at: Instant| -> f64 {
        if at >= start {
            (at - start).as_secs_f64()
        } else {
            -(start - at).as_secs_f64()
        }
    };
    match (heat.status, heat.started) {
        (RaceStatus::Ready, _) | (_, None) => clock(0.0),
        (RaceStatus::Done, Some(start)) => clock(since(start, heat.ended.unwrap_or(now))),
        (_, Some(start)) => clock(since(start, now)),
    }
}

#[cfg(test)]
#[path = "race.test.rs"]
mod tests;
