//! The master bus: the sfx lowpass, master gain and the reference's peak compressor
//! (`c3e6031.pretty.js:7905-7919`).
//!
//! The reference's chain is source -> panner -> `sfx` gain -> lowpass 8500 Hz Q 0.5 ->
//! `master` gain -> DynamicsCompressor -> destination (`:7915-7914`). This bus keeps
//! that order per channel, including the compressor's 20 dB soft knee.

use super::{ATTACK, KNEE, RATIO, RELEASE, SAMPLE_RATE, THRESHOLD};

/// Extracted: `lowpass`, `frequency.value = 8500`, `Q.value = 0.5` (`:7915-7919`).
const LOWPASS_HZ: f32 = 8500.0;
const LOWPASS_Q: f32 = 0.5;

/// Stereo master stage: one filter and one compressor per channel.
pub(super) struct Bus {
    low: [Lowpass; 2],
    comp: [Compressor; 2],
}

impl Bus {
    pub(super) fn new() -> Self {
        Self {
            low: [Lowpass::new(), Lowpass::new()],
            comp: [Compressor::new(), Compressor::new()],
        }
    }

    pub(super) fn reset(&mut self) {
        for l in &mut self.low {
            l.reset();
        }
        for c in &mut self.comp {
            c.reset();
        }
    }

    /// One stereo frame through lowpass -> master gain -> compressor -> clamp.
    pub(super) fn process(&mut self, l: f32, r: f32, master: f32) -> (f32, f32) {
        let l = self.low[0].apply(l);
        let r = self.low[1].apply(r);
        (self.comp[0].apply(l, master), self.comp[1].apply(r, master))
    }
}

/// Extracted topology: a 12 dB/octave resonant lowpass, the `BiquadFilterNode`'s
/// lowpass (`:7916`). WebAudio reads `Q` for lowpass in dB (`10^(Q/20)`), so the
/// extracted 0.5 is a linear Q of ~1.06, barely resonant.
pub(super) struct Lowpass {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Lowpass {
    /// RBJ cookbook lowpass at [`LOWPASS_HZ`], transposed direct form II.
    pub(super) fn new() -> Self {
        let q = 10f32.powf(LOWPASS_Q / 20.0);
        let w0 = std::f32::consts::TAU * LOWPASS_HZ / SAMPLE_RATE as f32;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self {
            b0: (1.0 - cos) * 0.5 / a0,
            b1: (1.0 - cos) / a0,
            b2: (1.0 - cos) * 0.5 / a0,
            a1: -2.0 * cos / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    pub(super) fn apply(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    pub(super) fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}

/// One channel of the master stage: peak-detect, gain, compress, clamp.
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
        (x * 10f32.powf(gain_db(self.env) / 20.0)).clamp(-1.0, 1.0)
    }
}

/// Static gain in dB for an envelope level: the `DynamicsCompressorNode`'s
/// soft-knee curve with threshold `-20` dB, knee [`KNEE`] and ratio [`RATIO`]
/// (`:7906-7911`). Below the knee it is exactly 0; above it the slope is
/// `1/ratio`; inside it the two lines are joined quadratically.
fn gain_db(env: f32) -> f32 {
    if env <= 1e-9 {
        return 0.0;
    }
    let level = 20.0 * env.log10();
    let threshold = 20.0 * THRESHOLD.log10();
    let over = level - threshold;
    let slope = 1.0 / RATIO - 1.0;
    if 2.0 * over <= -KNEE {
        0.0
    } else if 2.0 * over.abs() <= KNEE {
        slope * (over + KNEE * 0.5).powi(2) / (2.0 * KNEE)
    } else {
        slope * over
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feed a constant amplitude long enough for the envelope to settle.
    fn steady(c: &mut Compressor, x: f32) -> f32 {
        let mut y = 0.0;
        for _ in 0..SAMPLE_RATE {
            y = c.apply(x, 1.0);
        }
        y
    }

    /// Below the knee's lower edge (threshold - 10 dB) the signal is untouched.
    #[test]
    fn below_the_knee_is_transparent() {
        let x = 0.01; // -40 dB, under -30 dB
        let y = steady(&mut Compressor::new(), x);
        assert!((y - x).abs() < 1e-5, "{y} != {x}");
    }

    /// Above the knee's upper edge the output follows the 3:1 line.
    #[test]
    fn above_the_knee_compresses_at_the_ratio() {
        let x = 0.5; // -6.02 dB
        let y = steady(&mut Compressor::new(), x);
        let in_db = 20.0 * x.log10();
        let out_db = 20.0 * y.abs().log10();
        let want = -20.0 + (in_db + 20.0) / 3.0;
        assert!((out_db - want).abs() < 0.1, "{out_db} dB, want {want} dB");
    }

    /// Inside the knee the gain sits between no compression and the full ratio.
    #[test]
    fn the_knee_bends_between_the_two_lines() {
        let x = 0.1; // exactly the threshold, -20 dB
        let y = steady(&mut Compressor::new(), x);
        let out_db = 20.0 * y.abs().log10();
        assert!(out_db < -20.0, "no compression at the threshold: {out_db}");
        assert!(out_db > -20.0 - 20.0 / 3.0, "hard knee: {out_db}");
    }
}
