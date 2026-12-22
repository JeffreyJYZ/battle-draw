//! The global ambience beds: name-keyed loops that always run and only change
//! gain, unlike the owner-held flame beds.
//!
//! The reference starts each bed once in `startBed` (`c3e6031.pretty.js:7959-7981`)
//! with gain 0 over a looping source, then `bed` (`:8661-8676`) calls
//! `setTargetAtTime(target * volume, now, 0.6)` every 0.25 s: an exponential
//! approach with a 0.6 s time constant, never a linear ramp. `amb-march` is
//! `:7341` (volume 0.191) and `amb-march-crowd` `:7348` (0.166, rate 0.94). The
//! on/off targets come from the Roman march count (`:8613-8639`); the bed is
//! silent while the round is paused, the `t` argument of `update` (`:10240`).

use super::super::SAMPLE_RATE;
use super::super::presets::{MARCH_CROWD_LOOP, MARCH_LOOP};
use super::Mixer;

/// Index of the `amb-march` bed.
pub(super) const MARCH: usize = 0;
/// Index of the `amb-march-crowd` bed.
pub(super) const CROWD: usize = 1;

/// `setTargetAtTime`'s time constant: the reference passes `0.6` (`:8674`).
const GAIN_TAU: f32 = 0.6;

/// One always-running ambience loop: a read position and the gain approaching
/// its target exponentially.
#[derive(Clone, Copy)]
pub(super) struct Ambience {
    pub(super) gain: f32,
    pub(super) target: f32,
    pub(super) pos: f32,
    pub(super) rate: f32,
}

impl Ambience {
    pub(super) fn new(rate: f32) -> Self {
        Self {
            gain: 0.0,
            target: 0.0,
            pos: 0.0,
            rate,
        }
    }
}

impl Mixer {
    /// The `bed(...)` targets (`:8638-8639`): `amb-march` at `A >= 4`,
    /// `amb-march-crowd` at `A >= 11`, both silent while paused. The name
    /// volumes are applied here exactly as `bed` multiplies them in (`:8668-8672`).
    pub(crate) fn set_march_beds(&mut self, march: bool, crowd: bool) {
        self.amb[MARCH].target = if march { MARCH_LOOP.volume } else { 0.0 };
        self.amb[CROWD].target = if crowd { MARCH_CROWD_LOOP.volume } else { 0.0 };
    }

    /// Sum the ambience loops into the pre-master mix. Per sample the gain takes
    /// the exact `setTargetAtTime` step `g += (target - g) * (1 - exp(-dt / tau))`,
    /// and each loop wraps at its own length times its playback rate.
    pub(super) fn mix_ambience(&mut self, out: &mut [f32], frames: usize) {
        let dt = 1.0 / SAMPLE_RATE as f32;
        let k = 1.0 - (-dt / GAIN_TAU).exp();
        for (a, clip) in self.amb.iter_mut().zip(self.amb_clips.iter()) {
            let len = clip.len();
            if len == 0 {
                continue;
            }
            for f in 0..frames {
                a.gain += (a.target - a.gain) * k;
                let i = a.pos as usize;
                let next = clip.get(i + 1).copied().unwrap_or(clip[0]);
                let s = (clip[i] + (next - clip[i]) * a.pos.fract()) * a.gain;
                out[f * 2] += s;
                out[f * 2 + 1] += s;
                a.pos += a.rate;
                if a.pos >= len as f32 {
                    a.pos -= len as f32;
                }
            }
        }
    }

    /// The clock-only path (`--no-audio`, tests): the same exponential law over
    /// `dt`, with no samples to render.
    pub(super) fn advance_ambience(&mut self, dt: f32) {
        let decay = (-dt / GAIN_TAU).exp();
        for (a, clip) in self.amb.iter_mut().zip(self.amb_clips.iter()) {
            a.gain = a.target + (a.gain - a.target) * decay;
            let len = clip.len() as f32;
            if len > 0.0 {
                a.pos = (a.pos + a.rate * dt * SAMPLE_RATE as f32) % len;
            }
        }
    }
}

#[cfg(test)]
impl Mixer {
    /// A bed's current gain, for the fade tests.
    pub(crate) fn amb_gain(&self, bed: usize) -> f32 {
        self.amb[bed].gain
    }

    /// A bed's target gain, for the threshold tests.
    pub(crate) fn amb_target(&self, bed: usize) -> f32 {
        self.amb[bed].target
    }
}
