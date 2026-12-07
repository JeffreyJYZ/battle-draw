//! Procedural sound effects: a fixed voice pool over clips synthesised once at startup.
//!
//! What the reference bundle gives us, and what it does not. Its *mixer* is fully
//! readable — buses at `c3e6031.pretty.js:7905-7923`, a voice at `:8528-8551`, the
//! per-sound budget at `:7205-7356`, the simultaneity cap at `:8515-8527`, the per-frame
//! gate at `:8221-8245` — but its *source* is decoded sample files
//! (`:7927-7958`, `fetch("/battle-draw/sounds/index.json")`), and the bundle never calls
//! `createOscillator` or `setPeriodicWave` at all. So no oscillator type, frequency or
//! envelope value exists to port: every mixer number here is extracted and cited, and
//! each waveform is reconstructed to fit the extracted volume, priority and rate budget.
//! Those reconstructed numbers live in one table, [`synth::SPECS`], so they are retuned
//! in one place.

#[cfg(all(not(test), not(feature = "null-audio")))]
mod device;
pub mod events;
mod gates;
mod master;
mod mixer;
mod synth;

pub use events::Events;
pub use mixer::Mixer;

use std::sync::{Arc, Mutex};

/// Mixer rate. The reference lets the device choose; a fixed rate means clips are
/// synthesised once and never resampled per voice.
pub const SAMPLE_RATE: u32 = 48_000;
/// Extracted: master gain `0.8` (`c3e6031.pretty.js:7913`).
pub const MASTER_GAIN: f32 = 0.8;
/// Extracted: `this.playing.length >= 20` is the simultaneous cap (`:8515`).
pub const VOICES: usize = 20;
/// Extracted: `Math.min(1.5, ...)` on a voice's gain (`:8535`).
pub const VOICE_PEAK: f32 = 1.5;
/// Extracted: at most 8 sounds start in one frame (`:8221`).
pub const FRAME_STARTS: usize = 8;
/// Extracted: the frame window and the per-sound rate window, both `0.1` s
/// (`:8244` for the first, `:7718` for the second).
pub const WINDOW: f32 = 0.1;
/// Extracted compressor: threshold `-20` dB, ratio `3`, attack `0.01` s, release `0.25` s
/// (`:7906-7911`).
const THRESHOLD: f32 = 0.1;
const ATTACK: f32 = 0.01;
const RELEASE: f32 = 0.25;
const RATIO: f32 = 3.0;

/// The sounds the sim's event stream can ask for. One variant per sound the reference
/// maps (`c3e6031.pretty.js:7452-7698`), not one per unit type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// Melee strike: `Strike` -> `blade` / `spear` / `punch` (`:7560-7618`).
    MeleeHit,
    /// `Death` -> `death` (`:7634-7661`).
    Death,
    /// `Shot` -> `shot-rifle` (`:7453-7454`), `Bow` -> `bow` (`:7463-7464`).
    Launch,
    /// `BulletHit` -> `bullet-hit` (`:7455-7458`), `ArrowHit` -> `arrow-hit` (`:7525-7528`).
    Impact,
    /// Placement: `place-soldier` and its siblings (`:7306-7312`), rate `0.92 + 0.16r` (`:8111`).
    Spawn,
    /// `ui`, rate `1 + 0.12 * (2r - 1)` (`:8121-8136`).
    UiClick,
    /// `win`, gain 1, rate 1 (`:8118-8120`).
    Victory,
}

/// The mixer plus an optional output stream. Under `--no-audio`, or in any test, no
/// device is touched and the mixer still runs, so the sim's events stay harmless.
pub struct Engine {
    mixer: Arc<Mutex<Mixer>>,
    #[cfg(all(not(test), not(feature = "null-audio")))]
    stream: Option<cpal::Stream>,
    #[cfg(any(test, feature = "null-audio"))]
    stream: Option<()>,
    enabled: bool,
}

impl Engine {
    /// [`Self::from_args_muted`] with the saved flag applied: `--no-audio` disables the
    /// device and keeps the mixer, and an already-saved mute makes the stream's very first
    /// render silent, as the reference's `master.gain.value = this.muted ? 0 : 0.8`
    /// (`c3e6031.pretty.js:7913`) does.
    pub fn from_args_muted(muted: bool) -> Self {
        Self::new_muted(!std::env::args().any(|a| a == "--no-audio"), muted)
    }

    /// A device on or off, muted at construction: `false`/`false` is the test and demo shape.
    pub fn new_muted(enabled: bool, muted: bool) -> Self {
        let mut mixer = Mixer::new();
        mixer.set_muted(muted);
        let mixer = Arc::new(Mutex::new(mixer));
        #[cfg(any(test, feature = "null-audio"))]
        let stream = None;
        #[cfg(all(not(test), not(feature = "null-audio")))]
        let stream = if enabled {
            device::open(mixer.clone())
        } else {
            None
        };
        Self {
            mixer,
            stream,
            enabled,
        }
    }

    /// Once per frame, after the ticks: hand the sim's new events to the mixer. Without a
    /// device there is no callback, so the caller's `dt` also advances the mixer's clock,
    /// which is what reopens the 0.1 s window.
    pub fn pump(&self, events: &mut Events, dt: f32) {
        let Ok(mut mixer) = self.mixer.try_lock() else {
            return;
        };
        events.drain_into(&mut mixer);
        if !self.output() {
            mixer.advance(dt);
        }
    }

    /// Never blocks the caller: a busy audio callback drops the request rather than
    /// stalling a frame.
    pub fn play(&self, sfx: Sfx) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.play(sfx);
        }
    }

    pub fn set_muted(&self, muted: bool) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.set_muted(muted);
        }
    }

    pub fn muted(&self) -> bool {
        self.mixer.try_lock().map(|m| m.muted()).unwrap_or(false)
    }

    /// Sounds actually started since startup: what a test or the demo can assert on,
    /// since nothing else about the mixer is observable from outside.
    pub fn played(&self) -> u64 {
        self.mixer.try_lock().map(|m| m.played()).unwrap_or(0)
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// True once a real output stream exists: `false` under `--no-audio` and in tests.
    pub fn output(&self) -> bool {
        self.stream.is_some()
    }
}

#[cfg(test)]
#[path = "audio/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "audio/tests/caps.rs"]
mod caps;
