use serde::{Deserialize, Serialize};

/// Race and classroom tools: the pilot's name and a clock drawn into the
/// video, lap times from a RotorHazard timer, the instant replay and the
/// other boxes shown side by side
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct RaceSettings {
    /// Draws the pilot and the clock into the picture itself, so streams
    /// and recordings carry them too. Costs a decode and an encode
    pub overlay: bool,
    pub show_pilot: bool,
    pub show_clock: bool,
    pub show_laps: bool,
    /// Text height as a share of the picture's height
    pub text_percent: u8,
    /// Who's flying now; also goes into the names of recordings
    pub pilot: String,
    pub rotorhazard: RotorHazardSettings,
    /// How much the instant replay keeps
    pub replay_seconds: u16,
    /// Other boxes shown on the multiview page, as addresses
    pub multiview: Vec<String>,
}

impl Default for RaceSettings {
    fn default() -> Self {
        Self {
            overlay: false,
            show_pilot: true,
            show_clock: true,
            show_laps: true,
            text_percent: 5,
            pilot: String::new(),
            rotorhazard: RotorHazardSettings::default(),
            replay_seconds: 30,
            multiview: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct RotorHazardSettings {
    pub enabled: bool,
    /// `host` or `host:port` of the timer
    pub address: String,
    /// The seat (node) this box's pilot flies on, from 1
    pub seat: u8,
    /// Takes the pilot's name from the heat instead of `pilot`
    pub use_heat_pilot: bool,
    /// Records each race: from staging until a little after it ends
    pub auto_record: bool,
    /// Saves this seat's best lap of each heat as a clip
    pub best_lap_clips: bool,
}

impl Default for RotorHazardSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            address: String::new(),
            seat: 1,
            use_heat_pilot: true,
            auto_record: false,
            best_lap_clips: false,
        }
    }
}

pub const MAX_PILOT_CHARS: usize = 32;
pub const MAX_MULTIVIEW: usize = 4;

impl RaceSettings {
    pub fn validate(&self) -> Result<(), String> {
        if self.pilot.chars().count() > MAX_PILOT_CHARS {
            return Err(format!(
                "The pilot's name can be at most {MAX_PILOT_CHARS} characters"
            ));
        }
        if self.pilot.chars().any(char::is_control) {
            return Err("The pilot's name can't contain control characters".into());
        }
        if !(2..=15).contains(&self.text_percent) {
            return Err("Text size must be 2-15% of the picture height".into());
        }
        if !(10..=60).contains(&self.replay_seconds) {
            return Err("The replay can keep 10-60 seconds".into());
        }
        if self.multiview.len() > MAX_MULTIVIEW {
            return Err(format!("Multiview shows at most {MAX_MULTIVIEW} boxes"));
        }
        for address in &self.multiview {
            validate_address(address).map_err(|e| format!("Multiview: {e}"))?;
        }
        let rh = &self.rotorhazard;
        if !(1..=8).contains(&rh.seat) {
            return Err("The RotorHazard seat must be 1-8".into());
        }
        if rh.enabled {
            validate_address(&rh.address).map_err(|e| format!("RotorHazard: {e}"))?;
        }
        Ok(())
    }
}

/// `host` or `host:port`: no scheme, path or spaces
pub fn validate_address(address: &str) -> Result<(), String> {
    let address = address.trim();
    if address.is_empty() {
        return Err("enter an address".into());
    }
    if address.contains("://") || address.contains('/') || address.contains(char::is_whitespace) {
        return Err(format!(
            "'{address}' should be just a host, e.g. 192.168.1.20 or timer.local:5000"
        ));
    }
    if let Some((_, port)) = address.rsplit_once(':')
        && !address.starts_with('[')
        && port.parse::<u16>().is_err()
    {
        return Err(format!("'{port}' isn't a port"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "race.test.rs"]
mod tests;
