pub mod aio;
pub mod codec;
pub mod dji;
pub mod duml;
pub mod flv;
pub mod gadget;
pub mod goggles;
pub mod h264;
pub mod h265;
pub mod hevc;
pub mod legacy;
pub mod passthrough;
pub mod rtmp;
pub mod uvc;

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use tokio::sync::mpsc;

use crate::output::decoded::SharedDecoder;
use crate::output::recording::Recorder;
use crate::output::rtmp::RtmpOutput;
use crate::output::rtsp::RtspServer;
use crate::output::splash::Splash;
use crate::output::srt::SrtOutput;
use crate::output::udp::UdpOutput;
use crate::race::Race;
use crate::race::burn::Burner;
use crate::race::replay::Replay;
use crate::settings::InputMode;

/// Shared between the sources, the fan-out and the splash screen
#[derive(Default)]
pub struct InputState {
    mode: AtomicU8,
    pub dji: Mutex<dji::DjiStatus>,
    pub uvc: Mutex<uvc::UvcStatus>,
    pub legacy: Mutex<legacy::LegacyStatus>,
    pub rtmp: Mutex<rtmp::RtmpInputStatus>,
}

impl InputState {
    pub fn new(mode: InputMode) -> Arc<Self> {
        let state = Arc::new(Self::default());
        state.set_mode(mode);
        state
    }

    pub fn mode(&self) -> InputMode {
        match self.mode.load(Ordering::Relaxed) {
            1 => InputMode::Uvc,
            2 => InputMode::DjiFpvLegacy,
            3 => InputMode::Rtmp,
            _ => InputMode::DjiFpv,
        }
    }

    pub fn set_mode(&self, mode: InputMode) {
        let v = match mode {
            InputMode::DjiFpv => 0,
            InputMode::Uvc => 1,
            InputMode::DjiFpvLegacy => 2,
            InputMode::Rtmp => 3,
        };
        self.mode.store(v, Ordering::Relaxed);
    }
}

/// Hands the selected source's H.264 to every output, through the splash so
/// it can take over when the video stops
pub struct Fanout {
    pub state: Arc<InputState>,
    pub splash: Arc<Splash>,
    /// Pictures for HDMI, NDI and OMT
    pub decoder: Arc<SharedDecoder>,
    pub rtsp: Arc<RtspServer>,
    pub srt: Arc<SrtOutput>,
    pub rtmp: Arc<RtmpOutput>,
    pub udp: Arc<UdpOutput>,
    pub recorder: Arc<Recorder>,
    pub web_tx: mpsc::UnboundedSender<Vec<u8>>,
    pub metrics: Arc<crate::system::metrics::Metrics>,
    /// The pilot and the clock, drawn into the picture when switched on
    pub race: Arc<Race>,
    pub burner: Arc<Burner>,
    pub replay: Arc<Replay>,
    /// The last video came from the H.265 converter, text already in
    pub converted: AtomicBool,
}

impl Fanout {
    /// Returns whether the chunk went out, i.e. `source` is the one selected
    pub fn video(&self, source: InputMode, chunk: &[u8]) -> bool {
        if source != self.state.mode() {
            return false;
        }
        self.converted.store(false, Ordering::Relaxed);
        if self.replay.live(chunk) {
            self.with_text(source, chunk);
        }
        true
    }

    /// H.264 from the H.265 converter, which drew the text in already
    pub fn video_converted(&self, source: InputMode, chunk: &[u8]) -> bool {
        if source != self.state.mode() {
            return false;
        }
        self.converted.store(true, Ordering::Relaxed);
        if self.burner.active() {
            self.burner.stop();
        }
        if self.replay.live(chunk) {
            self.emit(chunk);
        }
        true
    }

    /// What the replay shows, the way live video of the same kind goes
    pub fn replayed(&self, chunk: &[u8]) {
        if self.converted.load(Ordering::Relaxed) {
            self.emit(chunk);
        } else {
            self.with_text(self.state.mode(), chunk);
        }
    }

    /// Through the burner while the text is on and it has pictures
    fn with_text(&self, source: InputMode, chunk: &[u8]) {
        // A USB camera's own encoder is busy already
        let burns = self.race.burning() && source != InputMode::Uvc;
        if burns {
            if let Some(filters) = self.race.filters()
                && self
                    .burner
                    .push(chunk, &filters, crate::race::burn_generation())
            {
                return;
            }
        } else if self.burner.active() {
            self.burner.stop();
        }
        self.emit(chunk);
    }

    /// To every output
    pub fn emit(&self, chunk: &[u8]) {
        self.splash.video(chunk, || {
            self.metrics.video(chunk);
            self.decoder.push(chunk);
            self.rtsp.push(chunk);
            self.srt.push(chunk);
            self.rtmp.push(chunk);
            self.udp.push(chunk);
            self.recorder.push(chunk);
            let _ = self.web_tx.send(chunk.to_vec());
        });
    }

    /// Splash frames go everywhere live video goes, except the recording
    pub fn start_splash(self: &Arc<Self>) {
        let this = Arc::clone(self);
        self.splash.start(move |au| {
            this.decoder.push_au(au);
            this.rtsp.push(au);
            this.srt.push(au);
            this.rtmp.push(au);
            this.udp.push(au);
            let _ = this.web_tx.send(au.to_vec());
        });
    }
}
