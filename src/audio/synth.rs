//! The per-sound table and the synthesiser that turns one row into a mono clip.

use super::SAMPLE_RATE;

/// One sound's extracted budget plus its reconstructed waveform.
pub(super) struct Spec {
    /// Extracted `volume` (`c3e6031.pretty.js:7205-7356`).
    pub volume: f32,
    /// Extracted `priority`: the cap evicts the lowest (`:8515-8527`).
    pub priority: u8,
    /// Extracted `max` starts per 0.1 s (`:7704-7722`).
    pub max_window: u8,
    /// Extracted `jitter` on playback rate (`:7194-7204`, `:8531`).
    pub jitter: f32,
    /// Reconstructed: sweep start and end, attack and decay seconds, noise mix 0..1.
    pub hz0: f32,
    pub hz1: f32,
    pub attack: f32,
    pub decay: f32,
    pub noise: f32,
}

/// Extracted `volume / priority / max / jitter` per sound, with each waveform rebuilt
/// to sit under the reference's 20-voice, 8-per-frame budget. Sources: `blade` /
/// `spear` / `punch` `:7247-7265`, `death` `:7270`, `shot-rifle` / `bow` `:7206-7211`,
/// `bullet-hit` / `arrow-hit` `:7208-7213`, `place-soldier` `:7306`, `ui` `:7302`,
/// `win` `:7303`.
pub(super) const SPECS: [Spec; 7] = [
    // MeleeHit: blade 0.22 / 3 / 2 / 0.1, spear 0.187 / 3 / 2 / 0.08, punch 0.25 / 3 / 2.
    Spec {
        volume: 0.22,
        priority: 3,
        max_window: 2,
        jitter: 0.10,
        hz0: 190.0,
        hz1: 92.0,
        attack: 0.002,
        decay: 0.085,
        noise: 0.35,
    },
    // Death: 0.2 / 4 / 3 / 0.1; gain `0.4 + 0.3 * size` (`:7639`).
    Spec {
        volume: 0.20,
        priority: 4,
        max_window: 3,
        jitter: 0.10,
        hz0: 150.0,
        hz1: 58.0,
        attack: 0.006,
        decay: 0.280,
        noise: 0.18,
    },
    // Launch: shot-rifle 0.2645 / 4 / 2 (`:7206`), bow 0.2 / 3 / 2 (`:7211`).
    Spec {
        volume: 0.2645,
        priority: 4,
        max_window: 2,
        jitter: 0.08,
        hz0: 320.0,
        hz1: 620.0,
        attack: 0.001,
        decay: 0.070,
        noise: 0.30,
    },
    // Impact: bullet-hit 0.3 / 4 / 2 (`:7208`), arrow-hit 0.16 / 2 / 2 / 0.12 (`:7213`).
    Spec {
        volume: 0.30,
        priority: 4,
        max_window: 2,
        jitter: 0.12,
        hz0: 780.0,
        hz1: 210.0,
        attack: 0.001,
        decay: 0.060,
        noise: 0.55,
    },
    // Spawn: place-soldier 0.1 / 10 / 99 (`:7306`); 0.35 s spacing is the caller's guard.
    Spec {
        volume: 0.10,
        priority: 10,
        max_window: 8,
        jitter: 0.00,
        hz0: 520.0,
        hz1: 780.0,
        attack: 0.003,
        decay: 0.050,
        noise: 0.00,
    },
    // UiClick: ui 0.3 / 10 / 2 / 0.05 (`:7302`).
    Spec {
        volume: 0.30,
        priority: 10,
        max_window: 2,
        jitter: 0.05,
        hz0: 900.0,
        hz1: 900.0,
        attack: 0.001,
        decay: 0.035,
        noise: 0.00,
    },
    // Victory: win 0.55 / 10 / 1 (`:7303`).
    Spec {
        volume: 0.55,
        priority: 10,
        max_window: 1,
        jitter: 0.00,
        hz0: 523.0,
        hz1: 784.0,
        attack: 0.004,
        decay: 0.700,
        noise: 0.00,
    },
];
pub(super) const CLIPS: usize = SPECS.len();

/// A deterministic LCG. The reference's per-voice gain and rate jitter come from
/// `Math.random` (`:8531`, `:8535`); a seeded stream keeps a render reproducible.
pub(super) fn lcg(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*state >> 8) as f32 / 16_777_216.0
}

/// Synthesise one clip: a swept triangle plus a noise burst under one attack/decay
/// envelope, peak-normalised so the extracted `volume` is the only gain applied.
pub(super) fn synth(spec: &Spec, seed: u32) -> Box<[f32]> {
    let total = spec.attack + spec.decay;
    let n = (total * SAMPLE_RATE as f32).ceil() as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut state = seed | 1;
    for (i, s) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = if t < spec.attack {
            t / spec.attack.max(1e-6)
        } else {
            (1.0 - (t - spec.attack) / spec.decay.max(1e-6))
                .max(0.0)
                .powi(2)
        };
        let hz = spec.hz0 + (spec.hz1 - spec.hz0) * (t / total.max(1e-6));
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
