//! Lap times from a RotorHazard timer, over its Socket.IO connection (the
//! one its own pages use): the race's state and clock, this seat's laps and
//! the pilot in the heat. Read only: nothing is ever sent that changes the
//! timer
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio_tungstenite::tungstenite::Message;

use super::{Race, RaceStatus, TimerLink};
use crate::settings::{RotorHazardSettings, SettingsStore};

const DEFAULT_PORT: u16 = 5000;
const RETRY: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
/// How often the clocks are compared again
const SYNC_EVERY: Duration = Duration::from_secs(30);
/// What the pages ask for when they open
const LOAD: &str =
    r#"42["load_data",{"load_types":["race_status","current_heat","current_laps"]}]"#;
const SYNC: &str = r#"421["get_server_time"]"#;
const SYNC_OLD: &str = r#"42["get_pi_time"]"#;

/// Runs for as long as the box does, following the settings
pub async fn run(store: Arc<SettingsStore>, race: Arc<Race>) {
    loop {
        let cfg = store.get().race.rotorhazard;
        if !cfg.enabled || cfg.address.trim().is_empty() {
            race.set_link(TimerLink::default());
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        let url = url(&cfg.address);
        let result = session(&url, &cfg, &store, &race).await;
        let error = match result {
            Ok(()) => None,
            Err(e) => {
                eprintln!("[rotorhazard] {url}: {e}");
                Some(e)
            }
        };
        race.set_link(TimerLink {
            connected: false,
            error,
        });
        // Settings changed: straight on; otherwise wait a bit
        if store.get().race.rotorhazard == cfg {
            tokio::time::sleep(RETRY).await;
        }
    }
}

pub fn url(address: &str) -> String {
    let address = address.trim();
    let host = if address
        .rsplit_once(':')
        .is_some_and(|(_, p)| p.parse::<u16>().is_ok())
    {
        address.to_string()
    } else {
        format!("{address}:{DEFAULT_PORT}")
    };
    format!("ws://{host}/socket.io/?EIO=4&transport=websocket")
}

/// One connection, until it drops or the settings change
async fn session(
    url: &str,
    cfg: &RotorHazardSettings,
    store: &SettingsStore,
    race: &Race,
) -> Result<(), String> {
    let (ws, _) = tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(url))
        .await
        .map_err(|_| "no answer".to_string())?
        .map_err(|e| e.to_string())?;
    let (mut tx, mut rx) = ws.split();
    let seat = cfg.seat.saturating_sub(1) as usize;
    let mut sync = Sync::default();
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    let mut synced_at = Instant::now();
    loop {
        tokio::select! {
            msg = rx.next() => {
                let Some(msg) = msg else { return Err("the timer closed the connection".into()) };
                let text = match msg.map_err(|e| e.to_string())? {
                    Message::Text(t) => t.to_string(),
                    Message::Close(_) => return Err("the timer closed the connection".into()),
                    _ => continue,
                };
                for reply in handle(&text, seat, &mut sync, race) {
                    tx.send(Message::Text(reply.into())).await.map_err(|e| e.to_string())?;
                }
            }
            _ = tick.tick() => {
                if store.get().race.rotorhazard != *cfg {
                    let _ = tx.send(Message::Close(None)).await;
                    return Ok(());
                }
                if synced_at.elapsed() > SYNC_EVERY {
                    synced_at = Instant::now();
                    tx.send(Message::Text(SYNC.into())).await.map_err(|e| e.to_string())?;
                }
            }
        }
    }
}

/// The timer's clock (seconds since it started) against this box's
#[derive(Default)]
struct Sync {
    at: Option<(Instant, f64)>,
    /// The race's start on the timer's clock, kept until the clocks are
    /// compared
    pending_start: Option<f64>,
}

impl Sync {
    fn set(&mut self, server_secs: f64) {
        self.at = Some((Instant::now(), server_secs));
    }

    /// `server_secs` on this box's clock
    fn local(&self, server_secs: f64) -> Option<Instant> {
        let (at, server) = self.at?;
        let diff = server_secs - server;
        if diff >= 0.0 {
            Some(at + Duration::from_secs_f64(diff))
        } else {
            at.checked_sub(Duration::from_secs_f64(-diff))
        }
    }
}

/// Engine.IO and Socket.IO framing; returns what to send back
fn handle(text: &str, seat: usize, sync: &mut Sync, race: &Race) -> Vec<String> {
    let mut out = Vec::new();
    match text.as_bytes().first() {
        // Engine.IO open: join the default namespace
        Some(b'0') => out.push("40".into()),
        // Engine.IO ping
        Some(b'2') => out.push("3".into()),
        Some(b'4') => {
            let packet = &text[1..];
            if packet.starts_with('0') {
                println!("[rotorhazard] connected");
                race.set_link(TimerLink {
                    connected: true,
                    error: None,
                });
                out.extend([SYNC.to_string(), SYNC_OLD.to_string(), LOAD.to_string()]);
            } else if let Some(body) = packet.strip_prefix('2') {
                if let Some((name, data)) = event(body) {
                    on_event(&name, &data, seat, sync, race);
                }
            } else if let Some(body) = packet.strip_prefix('3') {
                // An answer to `get_server_time`: `<id>[{...}]`
                let json = body.trim_start_matches(|c: char| c.is_ascii_digit());
                if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(json)
                    && let Some(t) = items.first().and_then(|v| v["server_time_s"].as_f64())
                {
                    sync.set(t);
                    resolve_start(sync, race);
                }
            } else if packet.starts_with('4') {
                race.set_link(TimerLink {
                    connected: false,
                    error: Some("the timer refused the connection".into()),
                });
            }
        }
        _ => {}
    }
    out
}

/// `["name", data]`, after an optional ack id
fn event(body: &str) -> Option<(String, Value)> {
    let json = body.trim_start_matches(|c: char| c.is_ascii_digit());
    let Value::Array(mut items) = serde_json::from_str::<Value>(json).ok()? else {
        return None;
    };
    if items.is_empty() {
        return None;
    }
    let name = items.remove(0).as_str()?.to_string();
    Some((name, items.into_iter().next().unwrap_or(Value::Null)))
}

fn on_event(name: &str, data: &Value, seat: usize, sync: &mut Sync, race: &Race) {
    match name {
        "pi_time" => {
            if let Some(t) = data["pi_time_s"].as_f64() {
                sync.set(t);
                resolve_start(sync, race);
            }
        }
        "race_status" => {
            let status = RaceStatus::from_rotorhazard(data["race_status"].as_i64().unwrap_or(0));
            let start = data["pi_starts_at_s"].as_f64().filter(|s| *s > 0.0);
            sync.pending_start = start;
            let started = start.and_then(|s| sync.local(s));
            race.set_heat(|h| {
                if status == RaceStatus::Done && h.status != RaceStatus::Done {
                    h.ended = Some(Instant::now());
                }
                if status != RaceStatus::Done {
                    h.ended = None;
                }
                if matches!(status, RaceStatus::Ready | RaceStatus::Staging) {
                    h.laps = 0;
                    h.last_lap = None;
                    h.best_lap = None;
                    h.last_lap_ms = None;
                    h.best_lap_ms = None;
                    h.finished = false;
                }
                h.status = status;
                h.started = started;
            });
        }
        "stage_ready" => {
            let start = data["pi_starts_at_s"].as_f64().filter(|s| *s > 0.0);
            sync.pending_start = start;
            let started = start.and_then(|s| sync.local(s));
            race.set_heat(|h| {
                h.status = RaceStatus::Staging;
                h.started = started;
                h.ended = None;
                h.laps = 0;
                h.last_lap = None;
                h.best_lap = None;
                h.last_lap_ms = None;
                h.best_lap_ms = None;
                h.finished = false;
            });
        }
        "stop_timer" => race.set_heat(|h| {
            if h.status != RaceStatus::Done {
                h.ended = Some(Instant::now());
            }
            h.status = RaceStatus::Done;
        }),
        "current_heat" => {
            let callsign = data["heatNodes"][seat.to_string()]["callsign"]
                .as_str()
                .map(str::to_string);
            race.set_heat(|h| h.pilot = callsign.filter(|c| !c.is_empty()));
        }
        "current_laps" => {
            let node = &data["current"]["node_index"][seat];
            if node.is_null() {
                return;
            }
            let laps = Laps::from(node);
            race.set_heat(|h| {
                h.laps = laps.count;
                h.last_lap = laps.last;
                h.best_lap = laps.best;
                h.last_lap_ms = laps.last_ms;
                h.best_lap_ms = laps.best_ms;
                h.finished = laps.finished;
                if let Some(p) = laps.pilot {
                    h.pilot = Some(p);
                }
            });
        }
        _ => {}
    }
}

/// A start heard before the clocks were compared
fn resolve_start(sync: &Sync, race: &Race) {
    if let Some(start) = sync.pending_start.and_then(|s| sync.local(s)) {
        race.set_heat(|h| {
            if h.status != RaceStatus::Ready {
                h.started = Some(start);
            }
        });
    }
}

#[derive(Debug, Default, PartialEq)]
struct Laps {
    count: u32,
    last: Option<String>,
    best: Option<String>,
    last_ms: Option<u64>,
    best_ms: Option<u64>,
    pilot: Option<String>,
    finished: bool,
}

impl Laps {
    /// One seat of `current_laps`. Lap 0 is the hole shot, not a lap
    fn from(node: &Value) -> Self {
        let empty = Vec::new();
        let laps = node["laps"].as_array().unwrap_or(&empty);
        let counted: Vec<&Value> = laps
            .iter()
            .filter(|l| !l["deleted"].as_bool().unwrap_or(false))
            .filter(|l| l["lap_number"].as_i64().unwrap_or(0) > 0)
            .collect();
        let formatted = |l: &Value| l["lap_time_formatted"].as_str().map(str::to_string);
        // Milliseconds, sometimes with a fraction
        let ms = |l: &Value| l["lap_time"].as_f64().map(|t| t.round() as u64);
        let fastest = node["fastest_lap_index"]
            .as_u64()
            .and_then(|i| laps.get(i as usize));
        let best = fastest.and_then(formatted);
        Self {
            count: counted.len() as u32,
            last: counted.last().and_then(|l| formatted(l)),
            best,
            last_ms: counted.last().and_then(|l| ms(l)),
            best_ms: fastest.and_then(ms),
            pilot: node["pilot"]["callsign"]
                .as_str()
                .filter(|c| !c.is_empty())
                .map(str::to_string),
            finished: node["finished_flag"].as_bool().unwrap_or(false),
        }
    }
}

#[cfg(test)]
#[path = "rotorhazard.test.rs"]
mod tests;
