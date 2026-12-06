use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::header,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};

use crate::race::downloads::{self, LastOffer};
use crate::race::replay::ReplayStatus;
use crate::race::{RaceInfo, burn_generation};
use crate::settings::{MAX_PILOT_CHARS, RaceSettings};

use super::settings::{SAVING, commit};
use super::{ApiError, Services, bad, failed};

#[derive(Serialize)]
pub(super) struct RaceStatusBody {
    #[serde(flatten)]
    info: RaceInfo,
    replay: ReplayStatus,
    download: Option<LastOffer>,
    /// Whether the burner has pictures to show, i.e. the text is in them
    drawing: bool,
    generation: u64,
}

pub(super) async fn race_status(State(sv): State<Services>) -> Json<RaceStatusBody> {
    Json(RaceStatusBody {
        info: sv.race.info(),
        replay: sv.replay.status(),
        download: sv.downloads.last(),
        drawing: sv.fanout.burner.active(),
        generation: burn_generation(),
    })
}

pub(super) async fn timer(
    State(sv): State<Services>,
    Path(action): Path<String>,
) -> Result<Json<RaceStatusBody>, ApiError> {
    sv.race.stopwatch(&action).map_err(bad)?;
    Ok(race_status(State(sv)).await)
}

#[derive(Deserialize)]
pub(super) struct Pilot {
    name: String,
}

/// The next student: just the name, without the rest of the settings page
pub(super) async fn set_pilot(
    State(sv): State<Services>,
    Json(body): Json<Pilot>,
) -> Result<Json<RaceStatusBody>, ApiError> {
    let name = body.name.trim().to_string();
    if name.chars().count() > MAX_PILOT_CHARS {
        return Err(bad(format!(
            "The pilot's name can be at most {MAX_PILOT_CHARS} characters"
        )));
    }
    {
        let _saving = SAVING.lock().await;
        let mut next = sv.store.get();
        next.race = RaceSettings {
            pilot: name,
            ..next.race
        };
        let _ = commit(&sv, next).await?;
    }
    Ok(race_status(State(sv)).await)
}

pub(super) async fn replay_play(
    State(sv): State<Services>,
) -> Result<Json<RaceStatusBody>, ApiError> {
    let fanout = Arc::clone(&sv.fanout);
    let race = Arc::clone(&sv.race);
    sv.race.set_replaying(true);
    if let Err(e) = sv
        .replay
        .play(Arc::new(move |chunk| fanout.replayed(chunk)), move || {
            race.set_replaying(false)
        })
    {
        sv.race.set_replaying(false);
        return Err(bad(e));
    }
    Ok(race_status(State(sv)).await)
}

#[derive(Serialize)]
pub(super) struct Saved {
    name: String,
    download: LastOffer,
}

/// Into the recordings folder, with a link to take it home
pub(super) async fn replay_save(State(sv): State<Services>) -> Result<Json<Saved>, ApiError> {
    let dir = sv.recorder.dir();
    let pilot = crate::output::recording::sanitize_label(&sv.race.pilot());
    let stamp = chrono_stamp();
    let stem = if pilot.is_empty() {
        format!("replay-{stamp}")
    } else {
        format!("replay-{pilot}-{stamp}")
    };
    let replay = Arc::clone(&sv.replay);
    let save_dir = dir.clone();
    let name = tokio::task::spawn_blocking(move || replay.save(&save_dir, &stem))
        .await
        .map_err(|e| failed(e.to_string()))?
        .map_err(failed)?;
    let download = sv.downloads.offer(
        dir,
        name.clone(),
        crate::system::update::PORT.get().copied().unwrap_or(80),
    );
    Ok(Json(Saved { name, download }))
}

/// The QR code of the last link, for the page
pub(super) async fn download_qr(State(sv): State<Services>) -> Result<impl IntoResponse, ApiError> {
    let offer = sv
        .downloads
        .last()
        .filter(|o| !o.url.is_empty())
        .ok_or_else(|| bad("No download to show"))?;
    let svg = downloads::qr_svg(&offer.url).ok_or_else(|| failed("Couldn't make the QR code"))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        svg,
    ))
}

/// `YYYYMMDD-HHMMSS` on the box's clock
fn chrono_stamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    crate::system::reload_timezone();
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
