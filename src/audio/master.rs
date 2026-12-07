//! The master gain and the reference's peak compressor (`c3e6031.pretty.js:7905-7915`).
//!
//! The reference's chain is compressor -> `master.gain` -> `sfx` bus -> lowpass at 8.5 kHz
//! (`:7915-7921`). Order does not change a peak limiter's job, and master gain first keeps
//! the muted state an exact silence instead of a gain-0 tail.

use super::{ATTACK, RATIO, RELEASE, SAMPLE_RATE, THRESHOLD};

/// One sample of the master stage: peak-detect, gain, compress, clamp.
pub(super) struct Compressor {
    env: f32,
}

impl Compressor {
    pub(super) fn new() -> Self {
        Self { env: 0.0 }
    }

    pub(super) fn reset(&mut self) {
        self.env = 0.0;
    }

    pub(super) fn apply(&mut self, x: f32, master: f32) -> f32 {
        let a = 1.0 - (-1.0 / (ATTACK * SAMPLE_RATE as f32)).exp();
        let r = 1.0 - (-1.0 / (RELEASE * SAMPLE_RATE as f32)).exp();
        let x = x * master;
        let level = x.abs();
        self.env += (level - self.env) * if level > self.env { a } else { r };
        let over = (self.env / THRESHOLD).max(1.0);
        (x / over.powf(1.0 - 1.0 / RATIO)).clamp(-1.0, 1.0)
    }
}
