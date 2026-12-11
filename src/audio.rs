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
//! The reference's 109 sounds collapse into `presets::PRESETS` (one row per audible
//! kind, four takes each), the 42 event cases map onto those rows in `catalog`, and a
//! voice is panned by source x, attenuated by its recent starts and filtered at 8.5 kHz
//! exactly where the bundle does it.

mod beds;
mod catalog;
#[cfg(all(not(test), not(feature = "null-audio")))]
mod device;
pub mod events;
mod gates;
mod master;
mod mixer;
mod names;
mod presets;
mod route;
mod sfx;
mod source;
mod synth;
mod voice;

pub use beds::{FlameBed, MAX_FLAME_BEDS};
pub use events::Events;
pub use mixer::Mixer;
pub use sfx::Sfx;
pub use source::{Brush, Who};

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
/// (`:7906-7911`), knee `20` dB (`AUDIO.md` §1, the node's own default is 30).
const THRESHOLD: f32 = 0.1;
const ATTACK: f32 = 0.01;
const RELEASE: f32 = 0.25;
const RATIO: f32 = 3.0;
const KNEE: f32 = 20.0;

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

    #[cfg(test)]
    pub fn set_recording(&self, on: bool) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.set_recording(on);
        }
    }

    #[cfg(test)]
    pub fn started_voices(&self) -> Vec<(Option<String>, String, f32)> {
        self.mixer
            .try_lock()
            .map(|m| {
                m.started_voices()
                    .iter()
                    .map(|v| {
                        (
                            v.voice.map(|n| format!("{n:?}")),
                            format!("{:?}", v.preset),
                            v.pan,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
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
#[path = "audio/tests/bed.rs"]
mod beds_test;

#[cfg(test)]
#[path = "audio/tests/caps.rs"]
mod caps;

#[cfg(test)]
#[path = "audio/tests/coverage.rs"]
mod coverage;

#[cfg(test)]
#[path = "audio/tests/route.rs"]
mod route_tests;

#[cfg(test)]
#[path = "audio/tests/route_battle.rs"]
mod route_battle;

#[cfg(test)]
#[path = "audio/tests/pan.rs"]
mod pan;

#[cfg(test)]
#[path = "audio/tests/filter.rs"]
mod filter;

#[cfg(test)]
#[path = "audio/tests/attenuation.rs"]
mod attenuation;

#[cfg(test)]
#[path = "audio/tests/gates.rs"]
mod gate_tests;

#[cfg(test)]
#[path = "audio/tests/names.rs"]
mod name_tests;

#[cfg(test)]
#[path = "audio/tests/params.rs"]
mod params;

#[cfg(test)]
#[path = "audio/tests/shock.rs"]
mod shock;
