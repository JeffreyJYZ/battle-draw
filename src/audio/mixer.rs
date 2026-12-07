//! The fixed voice pool and the master stage.

use super::VOICES;
use super::gates::Gates;
use super::master::Bus;
use super::presets::{COUNT, PRESETS as SPECS};
use super::synth::{VARIANTS, synth, variant};

/// One clip per take of every preset, flattened: `preset * VARIANTS + take`.
const CLIPS: usize = COUNT * VARIANTS;

#[derive(Clone, Copy, Default)]
struct Voice {
    clip: u16,
    /// Fractional read position: `jitter` resamples, as `playbackRate` does (`:8530`).
    pos: f32,
    /// Read increment: `1 + (2r - 1) * jitter`.
    step: f32,
    gain: f32,
    /// Equal-power stereo gains from the pan (`:8537-8538`).
    left: f32,
    right: f32,
    priority: u8,
    started: f32,
    /// Frames left before this layer's own delay ends (`:8550`): the source is silent
    /// until then, but the voice already holds its pool slot as `playing` does.
    wait: f32,
    /// When the clip runs out, so the voice frees exactly as `onended` does (`:8546`).
    ends: f32,
    live: bool,
}

/// Stereo mixer with every buffer allocated up front: `play` only writes the fixed
/// voice array, `mix_into` only reads it. The pre-master mix is soft-limited, so a burst
/// cannot clip however many events arrive, and `render` adds the reference's lowpass,
/// master gain and compressor on top.
pub struct Mixer {
    clips: [Box<[f32]>; CLIPS],
    voices: [Voice; VOICES],
    gates: Gates,
    muted: bool,
    master: f32,
    clock: f32,
    state: u32,
    bus: Bus,
    played: u64,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    /// Synthesise every take. This and the fixed arrays are the only allocation the
    /// module ever performs.
    pub fn new() -> Self {
        Self {
            clips: std::array::from_fn(|i| {
                synth(&SPECS[i / VARIANTS], variant(i / VARIANTS, i % VARIANTS))
            }),
            voices: [Voice::default(); VOICES],
            gates: Gates::new(),
            muted: false,
            master: super::MASTER_GAIN,
            clock: 0.0,
            state: 0x1234_5678,
            bus: Bus::new(),
            played: 0,
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn set_master(&mut self, gain: f32) {
        self.master = gain.clamp(0.0, 1.0);
    }

    /// Sounds handed to a voice since startup: the reference's `played` (`:8551`).
    pub fn played(&self) -> u64 {
        self.played
    }

    /// Move the clock forward without rendering: what `--no-audio` needs to reopen the
    /// 0.1 s window and free finished voices. With a device, `mix_into` does both.
    pub fn advance(&mut self, dt: f32) {
        self.clock += dt.max(0.0);
        for v in self.voices.iter_mut().filter(|v| v.live) {
            if self.clock >= v.ends {
                v.live = false;
            }
        }
    }
}

/// Extracted recent-start attenuation (`c3e6031.pretty.js:8242`): `1 / sqrt(1 + 0.35 l)`,
/// with `l` the starts of that sound inside the last 0.1 s (`:7723-7729`).
pub(super) fn attenuation(recent: u8) -> f32 {
    1.0 / (1.0 + 0.35 * recent as f32).sqrt()
}

/// Extracted thinning (`:8238-8239`): a sound that already started recently is dropped
/// on a draw whose odds rise with `recent` and demand. `burst` is exempt (`:8219`,
/// `:8239`); `always` is not, it only skips the frame cap (`:8221-8224`).
pub(super) fn thins(recent: u8, demand: f32, random: f32, burst: bool) -> bool {
    !burst && recent > 0 && random * (1.0 + 0.6 * recent as f32 * demand) >= 1.0
}

mod mix;
mod pan;
mod play;
pub(crate) use pan::pan_at;

#[cfg(test)]
#[path = "mixer/test_impl.rs"]
mod test_impl;
