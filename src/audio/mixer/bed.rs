//! The held beds: continuous loops that start, follow their owner and stop with
//! it, outside the one-shot voice pool.
//!
//! The reference keeps flamethrower loops in their own `roars` map, apart from
//! `playing`, and starts at most four (`c3e6031.pretty.js:8298-8373`). Each has
//! a 0.05 s fade in (`:8332-8336`), a 0.05 s pan follow (`:8300`) and a 0.3 s
//! stop (`:8302-8306`). A bed is keyed by unit id, so a tick that still lists
//! that owner only retargets pan; it never restarts the clip.

use super::super::SAMPLE_RATE;
use super::super::beds::FlameBed;
use super::Mixer;
use super::pan::gains;
use super::pan_at;

/// Fade-in from silence, mirroring the reference's 0.05 s gain ramp.
const FADE_IN: f32 = 0.05;
/// Release after the owner leaves the list, mirroring its `stop(e + 0.3)`.
const FADE_OUT: f32 = 0.30;
/// Pan follow time constant: the reference's `setTargetAtTime(..., 0.05)`.
const PAN_TAU: f32 = 0.05;

/// One live or releasing bed. `release` is infinite while its owner is held.
#[derive(Clone, Copy, Default)]
pub(super) struct Bed {
    owner: u32,
    live: bool,
    start: f32,
    release: f32,
    gain: f32,
    pan: f32,
    target: f32,
    pos: f32,
}

impl Mixer {
    /// Reconcile the beds with this tick's live requests: hold the ones still
    /// listed, release the rest, and start any new owner in a free slot. Past
    /// [`MAX_FLAME_BEDS`] held beds a new owner is ignored, as the reference's
    /// `roars.size < 4` loop guard does (`:8312`).
    pub(crate) fn set_flame_beds(&mut self, requests: &[FlameBed], width: f32) {
        let now = self.clock;
        for b in &mut self.beds {
            if b.live && b.release.is_infinite() && !requests.iter().any(|r| r.owner == b.owner) {
                b.release = now;
            }
        }
        for r in requests {
            if let Some(b) = self
                .beds
                .iter_mut()
                .find(|b| b.live && b.owner == r.owner && b.release.is_infinite())
            {
                b.target = pan_at(r.x, width);
            }
        }
        for r in requests {
            if self
                .beds
                .iter()
                .any(|b| b.live && b.owner == r.owner && b.release.is_infinite())
            {
                continue;
            }
            self.start_bed(*r, width, now);
        }
    }

    fn start_bed(&mut self, r: FlameBed, width: f32, now: f32) {
        let slot = self.beds.iter().position(|b| !b.live).or_else(|| {
            self.beds
                .iter()
                .enumerate()
                .filter(|(_, b)| b.release.is_finite())
                .min_by(|a, b| a.1.release.total_cmp(&b.1.release))
                .map(|(i, _)| i)
        });
        let Some(i) = slot else {
            return;
        };
        let pan = pan_at(r.x, width);
        self.beds[i] = Bed {
            owner: r.owner,
            live: true,
            start: now,
            release: f32::INFINITY,
            gain: super::super::presets::FLAME_LOOP.volume,
            pan,
            target: pan,
            pos: 0.0,
        };
        self.bed_starts += 1;
    }

    /// Sum every live bed into the pre-master mix. The loop position wraps, and
    /// the envelope is evaluated per sample from the mixer clock, so a held bed
    /// keeps sounding for as long as its owner is listed.
    pub(super) fn mix_beds(&mut self, out: &mut [f32], frames: usize) {
        let now = self.clock;
        let rate = SAMPLE_RATE as f32;
        let dt = frames as f32 / rate;
        let k = (dt / PAN_TAU).min(1.0);
        let clip = &self.flame;
        let len = clip.len();
        if len == 0 {
            return;
        }
        for b in self.beds.iter_mut().filter(|b| b.live) {
            b.pan += (b.target - b.pan) * k;
            let (left, right) = gains(b.pan);
            let end = b.release;
            let mut done = false;
            for f in 0..frames {
                let t = now + f as f32 / rate;
                if end.is_finite() && t >= end + FADE_OUT {
                    done = true;
                    break;
                }
                let fade_in = ((t - b.start) / FADE_IN).clamp(0.0, 1.0);
                let fade_out = if end.is_finite() {
                    (1.0 - (t - end) / FADE_OUT).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let gain = b.gain * fade_in * fade_out;
                let i = b.pos as usize;
                let next = clip.get(i + 1).copied().unwrap_or(clip[0]);
                let s = (clip[i] + (next - clip[i]) * b.pos.fract()) * gain;
                out[f * 2] += s * left;
                out[f * 2 + 1] += s * right;
                b.pos += 1.0;
                if b.pos >= len as f32 {
                    b.pos -= len as f32;
                }
            }
            if done {
                b.live = false;
            }
        }
    }

    /// Free releases whose 0.3 s tail has elapsed, the clock-only path.
    pub(super) fn advance_beds(&mut self) {
        let now = self.clock;
        for b in &mut self.beds {
            if b.live && b.release.is_finite() && now >= b.release + FADE_OUT {
                b.live = false;
            }
        }
    }
}

#[cfg(test)]
impl Mixer {
    /// Beds still held by a listed owner.
    pub(crate) fn held_beds(&self) -> usize {
        self.beds
            .iter()
            .filter(|b| b.live && b.release.is_infinite())
            .count()
    }

    /// Beds still rendering, held or releasing.
    pub(crate) fn live_beds(&self) -> usize {
        self.beds.iter().filter(|b| b.live).count()
    }

    /// How many beds have ever started: a held bed must not raise this.
    pub(crate) fn bed_starts(&self) -> u64 {
        self.bed_starts
    }
}
