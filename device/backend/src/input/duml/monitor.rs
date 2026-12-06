use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use super::Frame;

const MAX_PAYLOAD: usize = 1024;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    src: u8,
    dst: u8,
    response: bool,
    cmd_set: u8,
    cmd_id: u8,
}

struct Entry {
    count: u64,
    changes: u64,
    len: usize,
    payload: Vec<u8>,
    last_seen: Instant,
    last_change: Instant,
}

#[derive(serde::Serialize)]
pub struct FrameStats {
    src: u8,
    dst: u8,
    response: bool,
    cmd_set: u8,
    cmd_id: u8,
    count: u64,
    changes: u64,
    /// Full payload length; `payload` may be truncated
    len: usize,
    payload: String,
    seen_ms_ago: u64,
    changed_ms_ago: u64,
}

pub struct Monitor {
    entries: Mutex<HashMap<Key, Entry>>,
    capture: Mutex<Option<Capture>>,
}

/// Every frame, in order, for working out what telemetry the link
/// carries: fly something known (climb, hold, sprint), mark it, compare
const CAPTURE_MAX_LINES: usize = 400_000;

struct Capture {
    started: Instant,
    lines: Vec<String>,
    dropped: u64,
}

#[derive(serde::Serialize)]
pub struct CaptureStatus {
    pub active: bool,
    pub frames: usize,
    pub seconds: u64,
    pub dropped: u64,
}

impl Monitor {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            capture: Mutex::new(None),
        }
    }

    pub fn start_capture(&self) {
        *self.capture.lock().unwrap() = Some(Capture {
            started: Instant::now(),
            lines: Vec::new(),
            dropped: 0,
        });
    }

    /// The capture so far, one JSON object a line; ends it if `stop`
    pub fn capture_log(&self, stop: bool) -> Option<String> {
        let mut guard = self.capture.lock().unwrap();
        let log = guard.as_ref().map(|c| {
            let mut out = c.lines.join("\n");
            out.push('\n');
            out
        });
        if stop {
            *guard = None;
        }
        log
    }

    /// A note in the capture, e.g. "climbing" at the moment it starts
    pub fn mark(&self, label: &str) -> bool {
        let mut guard = self.capture.lock().unwrap();
        let Some(c) = guard.as_mut() else {
            return false;
        };
        let line = serde_json::json!({
            "t_ms": c.started.elapsed().as_millis() as u64,
            "mark": label,
        })
        .to_string();
        c.lines.push(line);
        true
    }

    pub fn capture_status(&self) -> CaptureStatus {
        let guard = self.capture.lock().unwrap();
        match guard.as_ref() {
            Some(c) => CaptureStatus {
                active: true,
                frames: c.lines.len(),
                seconds: c.started.elapsed().as_secs(),
                dropped: c.dropped,
            },
            None => CaptureStatus {
                active: false,
                frames: 0,
                seconds: 0,
                dropped: 0,
            },
        }
    }

    pub fn record(&self, f: &Frame) {
        if let Some(c) = self.capture.lock().unwrap().as_mut() {
            if c.lines.len() < CAPTURE_MAX_LINES {
                c.lines.push(
                    serde_json::json!({
                        "t_ms": c.started.elapsed().as_millis() as u64,
                        "src": f.src,
                        "dst": f.dst,
                        "resp": f.is_response(),
                        "set": f.cmd_set,
                        "id": f.cmd_id,
                        "payload": hex::encode(f.payload),
                    })
                    .to_string(),
                );
            } else {
                c.dropped += 1;
            }
        }
        let key = Key {
            src: f.src,
            dst: f.dst,
            response: f.is_response(),
            cmd_set: f.cmd_set,
            cmd_id: f.cmd_id,
        };
        let head = &f.payload[..f.payload.len().min(MAX_PAYLOAD)];
        let now = Instant::now();
        let mut entries = self.entries.lock().unwrap();
        let e = entries.entry(key).or_insert_with(|| Entry {
            count: 0,
            changes: 0,
            len: f.payload.len(),
            payload: head.to_vec(),
            last_seen: now,
            last_change: now,
        });
        e.count += 1;
        e.last_seen = now;
        if e.payload != head || e.len != f.payload.len() {
            e.changes += 1;
            e.last_change = now;
            e.len = f.payload.len();
            e.payload.clear();
            e.payload.extend_from_slice(head);
        }
    }

    pub fn snapshot(&self) -> Vec<FrameStats> {
        let now = Instant::now();
        let entries = self.entries.lock().unwrap();
        let mut out: Vec<FrameStats> = entries
            .iter()
            .map(|(k, e)| FrameStats {
                src: k.src,
                dst: k.dst,
                response: k.response,
                cmd_set: k.cmd_set,
                cmd_id: k.cmd_id,
                count: e.count,
                changes: e.changes,
                len: e.len,
                payload: hex::encode(&e.payload),
                seen_ms_ago: (now - e.last_seen).as_millis() as u64,
                changed_ms_ago: (now - e.last_change).as_millis() as u64,
            })
            .collect();
        out.sort_by_key(|s| (s.cmd_set, s.cmd_id, s.src, s.dst, s.response));
        out
    }

    pub fn clear(&self) {
        self.entries.lock().unwrap().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(payload: &[u8]) -> Frame<'_> {
        Frame {
            src: 0x2a,
            dst: 0x02,
            seq: 1,
            flags: 0,
            cmd_set: 0x03,
            cmd_id: 0x43,
            payload,
        }
    }

    #[test]
    fn capture_keeps_frames_and_marks_in_order() {
        let m = Monitor::new();
        m.record(&frame(&[1]));
        assert!(!m.capture_status().active);
        assert!(!m.mark("climb"));
        m.start_capture();
        m.record(&frame(&[0xab, 0xcd]));
        assert!(m.mark("climb"));
        m.record(&frame(&[0xef]));
        let log = m.capture_log(true).unwrap();
        let lines: Vec<&str> = log.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains(r#""payload":"abcd""#));
        assert!(lines[1].contains(r#""mark":"climb""#));
        assert!(m.capture_log(false).is_none());
    }
}
