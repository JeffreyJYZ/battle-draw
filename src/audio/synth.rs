//! The per-preset table shape and the synthesiser that turns one row into a clip.

use super::SAMPLE_RATE;

/// One preset's extracted budget plus its reconstructed waveform.
pub(super) struct Spec {
    /// Extracted `volume` (`c3e6031.pretty.js:7205-7356`).
    pub(super) volume: f32,
    /// Extracted `priority`: the cap evicts the lowest (`:8515-8527`).
    pub(super) priority: u8,
    /// Extracted `max` starts per 0.1 s (`:7704-7722`).
    pub(super) max_window: u8,
    /// Extracted `jitter` on playback rate (`:7194-7204`, `:8531`).
    pub(super) jitter: f32,
    /// Reconstructed: sweep start and end, attack, sustain and decay seconds, noise mix 0..1.
    pub(super) hz0: f32,
    pub(super) hz1: f32,
    pub(super) attack: f32,
    pub(super) sustain: f32,
    pub(super) decay: f32,
    pub(super) noise: f32,
}

/// One take of a preset: pitch, envelope and noise-seed offsets from its base row.
/// The reference draws among up to 12 recorded takes per sound (`:8529`); these are the
/// synthesised stand-ins, chosen per play.
#[derive(Clone, Copy)]
pub(super) struct Variant {
    pub(super) rate: f32,
    pub(super) decay: f32,
    pub(super) seed: u32,
}

/// Takes per preset. The brief's floor is 3; 4 gives the chooser something to rotate.
pub(super) const VARIANTS: usize = 4;

/// Derive take `take` of `preset` from a seeded stream: deterministic, distinct, and
/// different per preset because the seed carries the preset index.
pub(super) fn variant(preset: usize, take: usize) -> Variant {
    let mut s = 0x9E37_79B9 ^ ((preset as u32) << 8) ^ take as u32;
    let a = lcg(&mut s);
    let b = lcg(&mut s);
    Variant {
        rate: 0.92 + 0.16 * a,
        decay: 0.85 + 0.30 * b,
        seed: s,
    }
}

/// A deterministic LCG. The reference's per-voice gain and rate jitter come from
/// `Math.random` (`:8531`, `:8535`); a seeded stream keeps a render reproducible.
pub(super) fn lcg(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*state >> 8) as f32 / 16_777_216.0
}

/// Synthesise one take: a swept triangle plus a noise burst under an
/// attack / sustain / decay envelope, peak-normalised so the extracted `volume`
/// is the only gain applied.
pub(super) fn synth(spec: &Spec, v: Variant) -> Box<[f32]> {
    let attack = spec.attack;
    let sustain = spec.sustain;
    let decay = spec.decay * v.decay;
    let total = attack + sustain + decay;
    let n = (total * SAMPLE_RATE as f32).ceil() as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut state = v.seed | 1;
    for (i, s) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = if t < attack {
            t / attack.max(1e-6)
        } else if t < attack + sustain {
            1.0
        } else {
            (1.0 - (t - attack - sustain) / decay.max(1e-6))
                .max(0.0)
                .powi(2)
        };
        let hz = (spec.hz0 + (spec.hz1 - spec.hz0) * (t / total.max(1e-6))) * v.rate;
        phase += hz / SAMPLE_RATE as f32;
        let tone = (phase.fract() * 4.0 - 1.0).abs() * 2.0 - 1.0; // triangle
        *s = (tone * (1.0 - spec.noise) + (lcg(&mut state) * 2.0 - 1.0) * spec.noise) * env;
    }
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    for s in out.iter_mut() {
        *s /= peak;
    }
    out.into_boxed_slice()
}

/// Synthesise the held flame bed: a looping roar, not a retriggered burst. The
/// clip runs `spec.seconds` and the last `spec.crossfade` of a longer render is
/// folded back into the head with an equal-power law, so the wrapped seed is
/// continuous. Frequencies are integer cycles over the loop, so the tonal half
/// is periodic on its own and only the noise needs the seam blend.
pub(super) fn synth_loop(spec: &super::presets::BedSpec) -> Box<[f32]> {
    let rate = SAMPLE_RATE as f32;
    let n = (spec.seconds * rate).round() as usize;
    let cf = (spec.crossfade * rate).round() as usize;
    let mut out = vec![0.0f32; n + cf];
    let mut state = 0x2545_F491u32;
    let mut lp = 0.0f32;
    for (i, s) in out.iter_mut().enumerate() {
        let t = i as f32 / rate;
        let tone = (t * spec.hz_lo * std::f32::consts::TAU).sin() * 0.6
            + (t * spec.hz_hi * std::f32::consts::TAU + 0.7).sin() * 0.25;
        // One-pole low-pass on white noise: the broadband hiss of the jet.
        lp += (lcg(&mut state) * 2.0 - 1.0 - lp) * 0.05;
        let am = 0.82 + 0.18 * (t * std::f32::consts::TAU).sin();
        *s = (tone * (1.0 - spec.noise) + lp * 2.0 * spec.noise) * am;
    }
    for i in 0..cf {
        let x = i as f32 / cf as f32;
        let a = (x * std::f32::consts::FRAC_PI_2).cos();
        let b = (x * std::f32::consts::FRAC_PI_2).sin();
        out[i] = out[i] * b + out[n + i] * a;
    }
    out.truncate(n);
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    for s in out.iter_mut() {
        *s /= peak;
    }
    out.into_boxed_slice()
}
