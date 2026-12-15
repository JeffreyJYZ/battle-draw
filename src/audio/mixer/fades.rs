//! The two recorded audible fades: a stolen voice's release tail and the master
//! mute ramp. Both are `setTargetAtTime` in the bundle (`c3e6031.pretty.js:8558`,
//! `:7990-7993`), which approaches its target exponentially. We use the same
//! time constants but clamp at the end so the result reaches exact values.

use super::super::SAMPLE_RATE;
use super::{Mixer, VOICES, Voice};

/// The stolen source stops 0.08 s later (`:8560`).
pub(super) const RELEASE_TAIL: f32 = 0.08;
/// Its gain heads for zero with a 0.015 s time constant (`:8558`).
pub(super) const RELEASE_TAU: f32 = 0.015;
/// Two full voice pools: one playing, one releasing. An overflow drops its
/// oldest entry, which has already had the longest to decay.
pub(super) const RELEASE_CAP: usize = VOICES * 2;
/// Mute and unmute ramp the master over 0.05 s (`:7993`).
pub(super) const MUTE_RAMP: f32 = 0.05;

/// One stolen voice, still rendering its tail after its slot was reused.
#[derive(Clone, Copy, Default)]
pub(super) struct Release {
    pub(super) voice: Voice,
    /// Seconds left before this entry is dropped; zero means exact silence.
    pub(super) tail: f32,
}

/// The master's mute/unmute gain ramp. `gain` is what the bus receives this
/// frame; `left` hits zero exactly at the target, never asymptotically.
#[derive(Clone, Copy)]
pub(super) struct Ramp {
    from: f32,
    to: f32,
    left: f32,
    gain: f32,
}

impl Ramp {
    pub(super) fn at(gain: f32) -> Self {
        Self {
            from: gain,
            to: gain,
            left: 0.0,
            gain,
        }
    }

    /// Start a fresh ramp toward `to`, holding the current level as its start.
    pub(super) fn toward(&mut self, to: f32) {
        self.from = self.gain;
        self.to = to;
        self.left = MUTE_RAMP;
    }

    /// Change an unmuted target mid-ramp, or set it outright when settled.
    pub(super) fn retarget(&mut self, to: f32) {
        self.to = to;
        if self.left == 0.0 {
            self.from = to;
            self.gain = to;
        }
    }

    /// Advance one frame and return the effective master gain.
    pub(super) fn step(&mut self) -> f32 {
        if self.left > 0.0 {
            self.left = (self.left - 1.0 / SAMPLE_RATE as f32).max(0.0);
            if self.left == 0.0 {
                self.gain = self.to;
            } else {
                let t = 1.0 - self.left / MUTE_RAMP;
                self.gain = self.from + (self.to - self.from) * t;
            }
        }
        self.gain
    }
}

impl Mixer {
    /// Ramp the master to zero or back to `master`, as the bundle's
    /// `setTargetAtTime` does (`c3:7990-7993`). `muted` is the target state the
    /// app reads; the bus keeps rendering until the ramp reaches exact zero.
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        let to = if muted { 0.0 } else { self.master };
        self.ramp.toward(to);
        self.silent_reset = false;
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn set_master(&mut self, gain: f32) {
        // A NaN gain would poison the compressor's envelope for good; ignore it.
        if gain.is_finite() {
            self.master = gain.clamp(0.0, 1.0);
            if !self.muted {
                self.ramp.retarget(self.master);
            }
        }
    }

    /// Push a stolen voice into the release pool, dropping the oldest if full.
    pub(super) fn release(&mut self, voice: Voice) {
        if !voice.live {
            return;
        }
        if self.release_len == RELEASE_CAP {
            self.releases.copy_within(1.., 0);
            self.release_len -= 1;
        }
        self.releases[self.release_len] = Release {
            voice,
            tail: RELEASE_TAIL,
        };
        self.release_len += 1;
    }

    /// Age un-rendered releases (the `--no-audio` clock path) and drop the done.
    pub(super) fn drain_releases(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.release_len {
            self.releases[i].tail -= dt;
            if self.releases[i].tail <= 0.0 {
                self.releases[i] = self.releases[self.release_len - 1];
                self.release_len -= 1;
            } else {
                i += 1;
            }
        }
    }
}
