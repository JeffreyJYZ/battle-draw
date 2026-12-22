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

/// A sample format the output stream can write. This mirrors cpal's `SampleFormat`
/// so the choice is a pure function that tests can drive without a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleKind {
    F32,
    I16,
    I32,
    U16,
    U32,
    F64,
    I8,
    U8,
    I64,
    U64,
}

impl SampleKind {
    /// Cheapest first: `F32` is what the mixer renders, so it needs no conversion.
    fn rank(self) -> u8 {
        match self {
            Self::F32 => 0,
            Self::I16 => 1,
            Self::I32 => 2,
            Self::U16 => 3,
            Self::U32 => 4,
            Self::F64 => 5,
            Self::I8 => 6,
            Self::U8 => 7,
            Self::I64 => 8,
            Self::U64 => 9,
        }
    }
}

/// One format a device offers, as a range of sample rates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offered {
    pub channels: u16,
    pub min_rate: u32,
    pub max_rate: u32,
    pub kind: SampleKind,
}

/// What the stream will actually run at after [`choose_format`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen {
    pub sample_rate: u32,
    pub channels: u16,
    pub kind: SampleKind,
}

impl Chosen {
    /// True when the mixer's 48 kHz output goes to the device unchanged.
    pub fn native_rate(&self) -> bool {
        self.sample_rate == SAMPLE_RATE
    }
}

/// Why no stream can be built. Carries the sentence the player is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoStream(pub String);

/// Pick a format from what the device offers.
///
/// Policy: ask for the mixer's own 48 kHz whenever an offered format carries it,
/// because a device can almost always do it and then no resampling happens at all.
/// When nothing offers 48 kHz, take the device's default rate and resample to it in
/// the output callback: resampling one stream is cheaper and far less lossy than
/// synthesising every clip twice, and a refused stream is silence rather than a
/// wrong pitch.
///
/// Among formats at the chosen rate, prefer `F32` (no conversion per sample), then
/// the closest channel count to the device default.
pub fn choose_format(offered: &[Offered], default: Offered) -> Result<Chosen, NoStream> {
    if offered.is_empty() {
        return Err(NoStream(
            "the output device reports no supported config".to_string(),
        ));
    }
    let covers_48k = |o: &Offered| o.min_rate <= SAMPLE_RATE && SAMPLE_RATE <= o.max_rate;
    let at_48k = offered.iter().any(covers_48k);
    // Only candidates that can carry the chosen rate may win.
    let pool: Vec<&Offered> = offered
        .iter()
        .filter(|o| !at_48k || covers_48k(o))
        .collect();
    let best = pool
        .into_iter()
        .reduce(|a, b| if better(b, a, default.channels) { b } else { a })
        .expect("pool is non-empty: offered is non-empty and 48 kHz is optional");
    let sample_rate = if at_48k {
        SAMPLE_RATE
    } else {
        default.min_rate.clamp(best.min_rate, best.max_rate)
    };
    Ok(Chosen {
        sample_rate,
        channels: best.channels.max(1),
        kind: best.kind,
    })
}

/// Preference among candidates that all carry the chosen rate: no conversion first,
/// then the channel count closest to what the device calls its default.
fn better(a: &Offered, b: &Offered, default_channels: u16) -> bool {
    if a.kind.rank() != b.kind.rank() {
        return a.kind.rank() < b.kind.rank();
    }
    let da = (a.channels as i32 - default_channels as i32).abs();
    let db = (b.channels as i32 - default_channels as i32).abs();
    if da != db {
        return da < db;
    }
    a.channels < b.channels
}

/// Stereo linear resampler: 48 kHz mixer frames in, `rate` device frames out.
///
/// It keeps the source frames it has not consumed yet in a small FIFO plus a
/// fractional read position, so the number of source frames consumed is exactly the
/// number the output clock asks for, across any callback size. Linear interpolation
/// is enough because every clip is already peak-normalised and band-limited below
/// 8.5 kHz; the alternative, resynthesising each clip at the device rate, would
/// change the timbre of every sound whose envelope is generated per sample.
#[derive(Debug)]
pub struct Resampler {
    step: f64,
    pos: f64,
    buf: Vec<f32>,
}

impl Resampler {
    pub fn new(rate: u32) -> Self {
        Self {
            step: SAMPLE_RATE as f64 / rate.max(1) as f64,
            pos: 0.0,
            buf: Vec::new(),
        }
    }

    pub fn identity(&self) -> bool {
        (self.step - 1.0).abs() < f64::EPSILON
    }

    /// Source frames per output frame: 48 kHz / device rate.
    pub fn step(&self) -> f64 {
        self.step
    }

    /// Total source frames the FIFO must hold to produce `out_frames` device frames.
    pub fn wanted(&self, out_frames: usize) -> usize {
        if out_frames == 0 {
            return self.buffered();
        }
        (self.pos + (out_frames - 1) as f64 * self.step).floor() as usize + 2
    }

    /// Source frames already buffered.
    pub fn buffered(&self) -> usize {
        self.buf.len() / 2
    }

    /// Append interleaved stereo source frames to the FIFO.
    pub fn push(&mut self, src: &[f32]) {
        self.buf.extend_from_slice(&src[..src.len() / 2 * 2]);
    }

    /// Interleave-resample the FIFO into `out` (stereo, device rate). The FIFO must
    /// hold at least `self.wanted(out.len() / 2)` frames.
    pub fn process(&mut self, out: &mut [f32]) {
        let n = self.buffered();
        if n == 0 {
            out.fill(0.0);
            return;
        }
        let mut t = self.pos;
        for frame in out.chunks_mut(2) {
            let i = (t.floor() as usize).min(n - 1);
            let j = (i + 1).min(n - 1);
            let f = (t - i as f64) as f32;
            let (a0, a1) = (self.buf[i * 2], self.buf[i * 2 + 1]);
            let (b0, b1) = (self.buf[j * 2], self.buf[j * 2 + 1]);
            frame[0] = a0 + (b0 - a0) * f;
            if frame.len() > 1 {
                frame[1] = a1 + (b1 - a1) * f;
            }
            t += self.step;
        }
        // Drop the whole frames now behind the read head; `pos` keeps the fraction.
        let drop = (t.floor() as usize).min(n.saturating_sub(1));
        if drop > 0 {
            self.buf.drain(..drop * 2);
            t -= drop as f64;
        }
        self.pos = t;
    }
}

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
    /// Why no output stream exists, if one was asked for and could not be built.
    /// Kept so the app can show it: a silent failure is the defect this reports.
    audio_error: Option<String>,
    enabled: bool,
}

impl Engine {
    /// [`Self::from_args_muted`] with the saved flag applied: `--no-audio` disables the
    /// device and keeps the mixer, and an already-saved mute makes the stream's very first
    /// render silent, as the reference's `master.gain.value = this.muted ? 0 : 0.8`
    /// (`c3e6031.pretty.js:7913`) does.
    pub fn from_args_muted(muted: bool) -> Self {
        Self::new_muted_device(!std::env::args().any(|a| a == "--no-audio"), muted, None)
    }

    /// A device on or off, muted at construction: `false`/`false` is the test and demo shape.
    pub fn new_muted(enabled: bool, muted: bool) -> Self {
        Self::new_muted_device(enabled, muted, None)
    }

    /// Like [`Self::new_muted`] but asks for a named output device when `device_name`
    /// is `Some`. `None` is the default device, so a normal launch is unchanged. A
    /// name no machine has makes `device::open` return `Err` from the same code path
    /// a player's launch uses; this is a debug/capture entry point only.
    pub fn new_muted_device(enabled: bool, muted: bool, device_name: Option<&str>) -> Self {
        #[cfg(test)]
        let _ = device_name; // the device-open call below is cfg(not(test))
        let mut mixer = Mixer::new();
        mixer.set_muted(muted);
        let mixer = Arc::new(Mutex::new(mixer));
        #[cfg(any(test, feature = "null-audio"))]
        let (stream, audio_error) = (None, None);
        #[cfg(all(not(test), not(feature = "null-audio")))]
        let (stream, audio_error) = if enabled {
            match device::open(mixer.clone(), device_name) {
                Ok(stream) => (Some(stream), None),
                Err(e) => {
                    // One line, not a swallowed `eprintln` behind a `None`: the reason
                    // is also kept on the engine for the app to show.
                    eprintln!("audio: {e}");
                    (None, Some(e))
                }
            }
        } else {
            (None, None)
        };
        Self {
            mixer,
            stream,
            audio_error,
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

    /// Why the device could not be opened, when one was asked for: a player-visible
    /// reason instead of running mute with no explanation.
    pub fn audio_error(&self) -> Option<&str> {
        self.audio_error.as_deref()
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
#[path = "audio/tests/march_bed.rs"]
mod march_bed;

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

#[cfg(test)]
#[path = "audio/tests/device.rs"]
mod device_tests;

#[cfg(test)]
#[path = "audio/tests/risen_voice.rs"]
mod risen_voice_tests;

#[cfg(test)]
#[path = "audio/tests/name_rows_spell_hit.rs"]
mod name_rows_spell_hit;

#[cfg(test)]
#[path = "audio/tests/boar_rat_audio_rows.rs"]
mod boar_rat_audio_rows;

#[cfg(test)]
#[path = "audio/tests/cheetah_zombie_spear_rows.rs"]
mod cheetah_zombie_spear_rows;

#[cfg(test)]
#[path = "audio/tests/remaining_name_rows.rs"]
mod remaining_name_rows;

#[cfg(test)]
#[path = "audio/tests/routing_key_rows.rs"]
mod routing_key_rows;

#[cfg(test)]
#[path = "audio/tests/throw_rows.rs"]
mod throw_rows;

#[cfg(test)]
#[path = "audio/tests/slip_name_row.rs"]
mod slip_name_row;

#[cfg(test)]
#[path = "audio/tests/ice_name_row.rs"]
mod ice_name_row;
