//! The perceptual groups the reference's 109 named sounds collapse into.
//!
//! The bundle names 109 sounds (`c3e6031.pretty.js:7205-7356`) but a listener hears a
//! much smaller set of kinds: every sword, spear and club is a hit, every animal bite a
//! bite, every horse a gallop. One [`Preset`] per audible kind, each carrying the
//! extracted budget of its loudest member and one reconstructed waveform. [`variant`]
//! gives every preset four takes that differ in pitch, envelope and noise seed.

use super::synth::Spec;

/// One audible kind. The reference sound names that feed each row are in the table's
/// comments; [`super::catalog`] is the event-to-preset mapping built on them.
// A vocabulary wider than what the sim wires today: the ring only emits a subset.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Preset {
    Hit,
    Bite,
    Heavy,
    Thud,
    Shot,
    Arrow,
    Blast,
    Splash,
    Step,
    Roar,
    Fire,
    Spell,
    Slime,
    Voice,
    Charge,
    Mine,
    Place,
    Ui,
    Win,
    // Footstep families (`:8425-8447`): one row per buffer the brush picks.
    StepHeavy,
    StepGallop,
    StepApe,
    StepRat,
    StepWade,
    // Corrected families for three names the audit found on the wrong row.
    // Appended so every existing discriminant, seed and extracted row stays put.
    Hiss,
    Scream,
    Electric,
}

pub(super) const COUNT: usize = 27;

#[cfg(test)]
impl Preset {
    /// Every preset, in discriminant order; tests iterate this.
    pub(super) const ALL: [Preset; COUNT] = [
        Preset::Hit,
        Preset::Bite,
        Preset::Heavy,
        Preset::Thud,
        Preset::Shot,
        Preset::Arrow,
        Preset::Blast,
        Preset::Splash,
        Preset::Step,
        Preset::Roar,
        Preset::Fire,
        Preset::Spell,
        Preset::Slime,
        Preset::Voice,
        Preset::Charge,
        Preset::Mine,
        Preset::Place,
        Preset::Ui,
        Preset::Win,
        Preset::StepHeavy,
        Preset::StepGallop,
        Preset::StepApe,
        Preset::StepRat,
        Preset::StepWade,
        Preset::Hiss,
        Preset::Scream,
        Preset::Electric,
    ];
}

/// `const` row builder: the table is data, not a struct literal per row.
const fn spec(
    volume: f32,
    priority: u8,
    max_window: u8,
    jitter: f32,
    hz: (f32, f32),
    env: (f32, f32, f32),
    noise: f32,
) -> Spec {
    Spec {
        volume,
        priority,
        max_window,
        jitter,
        hz0: hz.0,
        hz1: hz.1,
        attack: env.0,
        sustain: env.1,
        decay: env.2,
        noise,
    }
}

/// Extracted `volume / priority / max / jitter` from each group's representative, with
/// its waveform rebuilt to sit under the reference's 20-voice, 8-per-frame budget. The
/// comments quote the reference in its own argument order, `volume / max / priority /
/// jitter` (`v()` at `:7194-7204`), which is not the order this builder takes.
///
/// A row is per preset; `perSecond`, `burst` and `always` are per reference sound name
/// (`:7205-7356`) and live in `names`, keyed by the name a layer carries.
pub(super) static PRESETS: [Spec; COUNT] = [
    // Hit: punch 0.25 / 2 / 3 / 0.1 (`:7265`); blade `:7247`, spear `:7248`, club `:7266`.
    spec(0.25, 3, 2, 0.10, (190.0, 92.0), (0.002, 0.0, 0.085), 0.35),
    // Bite: gator-bite 0.3 / 2 / 6 / 0.08 (`:7273`); rat-bite `:7278`, snake-bite `:7275`.
    spec(0.30, 6, 2, 0.08, (150.0, 80.0), (0.001, 0.0, 0.090), 0.55),
    // Heavy: trample 0.4 / 2 / 4 / 0.1 (`:7269`); smash `:7267`, chest-beat `:7284`.
    spec(0.40, 4, 2, 0.10, (110.0, 48.0), (0.006, 0.12, 0.320), 0.40),
    // Thud: death 0.2 / 3 / 4 / 0.1 (`:7270`); flop `:7283`, land `:7690`, tree-uproot `:7296`.
    spec(0.20, 4, 3, 0.10, (150.0, 58.0), (0.006, 0.0, 0.280), 0.18),
    // Shot: shot-rifle 0.2645 / 2 / 4 / 0.08 (`:7206`); shot-sniper `:7207`.
    spec(
        0.2645,
        4,
        2,
        0.08,
        (900.0, 300.0),
        (0.001, 0.0, 0.070),
        0.50,
    ),
    // Arrow: bow 0.2 / 2 / 3 / 0.08 (`:7211`); arrow-hit `:7213`, throw `:7214`, hat-off `:7233`.
    spec(0.20, 3, 2, 0.08, (600.0, 240.0), (0.001, 0.0, 0.090), 0.45),
    // Blast: explosion 0.484 / 2 / 10 / 0.1 (`:7234`).
    spec(0.484, 10, 2, 0.10, (90.0, 35.0), (0.002, 0.05, 0.450), 0.80),
    // Splash: splash 0.22 / 2 / 1 / 0.15 (`:7280`); splash-big `:7281`, steam `:7225`, ice-break `:7305`.
    spec(0.22, 1, 2, 0.15, (400.0, 120.0), (0.004, 0.0, 0.160), 0.80),
    // Step: footstep 0.0714 / 99 / 0 / 0.12 (`:7254`); wade `:7255`, gallop `:7258`, hoof `:7261`.
    spec(
        0.0714,
        0,
        99,
        0.12,
        (120.0, 70.0),
        (0.002, 0.0, 0.060),
        0.30,
    ),
    // Roar: dragon-roar 0.5 / 1 / 10 / 0.05 (`:7297`); gorilla `:7285`, boar `:7287`.
    // `chest-beat` `:7284` and `dragon-land` `:7299` also collapse here but no Sfx reaches them.
    spec(0.50, 10, 1, 0.05, (160.0, 70.0), (0.030, 0.25, 0.400), 0.50),
    // Fire: dragon-breath 0.45 / 1 / 9 / 0.05 (`:7298`); flame `:7235` and ignite `:7236` are empty.
    spec(0.45, 9, 1, 0.05, (500.0, 250.0), (0.010, 0.20, 0.300), 0.80),
    // Spell: spell 0.3 / 1 / 5 / 0.08 (`:7245`); raise `:7217`, teleport `:7218`.
    spec(0.30, 5, 1, 0.08, (523.0, 1046.0), (0.008, 0.0, 0.380), 0.10),
    // Slime: slime-hit 0.14 / 2 / 3 / 0.12 (`:7229`); slime-hop `:7226`, slime-split `:7227`.
    spec(0.14, 3, 2, 0.12, (220.0, 110.0), (0.005, 0.0, 0.120), 0.60),
    // Voice: grunt 0.055 / 1 / 3 / 0.08 (`:7252`); cough `:7253`.
    spec(0.055, 3, 1, 0.08, (200.0, 150.0), (0.008, 0.0, 0.150), 0.25),
    // Charge: roman-charge 0.3 / 1 / 8 / 0.04 (`:7250`); roman-charge-crowd `:7251`.
    spec(0.30, 8, 1, 0.04, (80.0, 120.0), (0.010, 0.0, 0.300), 0.50),
    // Mine: mine-beep 0.22 / 3 / 6 / 0.03 (`:7219`); mine-ping `:7221`.
    spec(
        0.22,
        6,
        3,
        0.03,
        (1200.0, 1200.0),
        (0.001, 0.0, 0.080),
        0.05,
    ),
    // Place: place-soldier 0.1 / 99 / 10 / 0 (`:7306`), and its five siblings `:7307-7311`.
    spec(
        0.10,
        10,
        99,
        0.00,
        (520.0, 780.0),
        (0.003, 0.0, 0.050),
        0.00,
    ),
    // Ui: ui 0.3 / 2 / 10 / 0.05 (`:7302`).
    spec(0.30, 10, 2, 0.05, (900.0, 900.0), (0.001, 0.0, 0.035), 0.00),
    // Win: win 0.55 / 1 / 10 / 0 (`:7303`).
    spec(
        0.55,
        10,
        1,
        0.00,
        (523.0, 784.0),
        (0.004, 0.08, 0.620),
        0.00,
    ),
    // Heavy step: heavy-step 0.16 / 99 / 0 / 0.1 (`:7257`).
    spec(0.16, 0, 99, 0.10, (95.0, 55.0), (0.003, 0.0, 0.120), 0.35),
    // Gallop: gallop 0.14 / 99 / 0 / 0.06 (`:7258`); gallop-run 0.16 (`:7260`).
    spec(0.14, 0, 99, 0.06, (180.0, 120.0), (0.002, 0.0, 0.090), 0.30),
    // Ape step: ape-step 0.14 / 99 / 0 / 0.08 (`:7259`).
    spec(0.14, 0, 99, 0.08, (140.0, 90.0), (0.003, 0.0, 0.100), 0.35),
    // Rat step: rat-step 0.075 / 99 / 0 / 0.1 (`:7256`).
    spec(
        0.075,
        0,
        99,
        0.10,
        (260.0, 160.0),
        (0.001, 0.0, 0.050),
        0.40,
    ),
    // Wade: wade 0.11 / 99 / 0 / 0.12 (`:7255`).
    spec(0.11, 0, 99, 0.12, (90.0, 60.0), (0.004, 0.0, 0.140), 0.75),
    // Hiss: gator-hiss 0.15 / 1 / 6 / 0.06 (`:7277`), called by Alligator Charge
    // (`:7517`). Broadband and gently rising 2.4 -> 3.2 kHz, no tonal sweep.
    spec(
        0.15,
        6,
        1,
        0.06,
        (2400.0, 3200.0),
        (0.020, 0.0, 0.300),
        0.90,
    ),
    // Scream: 0.12 / 1 / 6 / 0.08 (`:7237`), a person's ignite cry (`:7545-7547`).
    // 700 -> 420 Hz, a short hold then a 350 ms tail, unlike the 158 ms grunt.
    spec(
        0.12,
        6,
        1,
        0.08,
        (700.0, 420.0),
        (0.010, 0.050, 0.350),
        0.15,
    ),
    // Electric: lightning 0.3 / 1 / 8 (`:7238`), the bank `lightning-water`
    // aliases with `from` (`:7239-7243`). High-frequency crack, near-instant attack.
    spec(
        0.30,
        8,
        1,
        0.08,
        (4200.0, 1800.0),
        (0.001, 0.0, 0.150),
        0.85,
    ),
];

/// The held `flame-loop` bed (`c3e6031.pretty.js:7223`). It is not a one-shot
/// group: the reference loops it under a continuous gain, so it has no take,
/// envelope or window. The row is `v(0.21, 99, 5, 0)` in the bundle's own
/// order; only `volume` is read here, since a bed is neither gated nor panned
/// by a start window. Length and seam crossfade are ours (2.0 s, 60 ms).
pub(super) struct BedSpec {
    pub(super) volume: f32,
    /// The two tonal partials under the noise, Hz.
    pub(super) hz_lo: f32,
    pub(super) hz_hi: f32,
    /// Noise share, 0..1.
    pub(super) noise: f32,
    pub(super) seconds: f32,
    pub(super) crossfade: f32,
    /// Extracted `rate`, the loop's playback rate; a bed with none plays at 1.
    pub(super) rate: f32,
}

pub(super) const FLAME_LOOP: BedSpec = BedSpec {
    volume: 0.21,
    hz_lo: 70.0,
    hz_hi: 187.0,
    noise: 0.85,
    seconds: 2.0,
    crossfade: 0.060,
    rate: 1.0,
};

/// The `amb-march` bed (`c3e6031.pretty.js:7341`): `v(0.191, 1, 0, 0)` with
/// `loop: !0`. Waveform, length and seam are ours, the same audio-synthesis
/// divergence as every reconstructed voice.
pub(super) const MARCH_LOOP: BedSpec = BedSpec {
    volume: 0.191,
    hz_lo: 55.0,
    hz_hi: 110.0,
    noise: 0.55,
    seconds: 4.0,
    crossfade: 0.080,
    rate: 1.0,
};

/// The `amb-march-crowd` bed (`c3e6031.pretty.js:7348`): `v(0.166, 1, 0, 0)`
/// with `loop: !0` and `rate: 0.94`.
pub(super) const MARCH_CROWD_LOOP: BedSpec = BedSpec {
    volume: 0.166,
    hz_lo: 44.0,
    hz_hi: 88.0,
    noise: 0.75,
    seconds: 4.0,
    crossfade: 0.080,
    rate: 0.94,
};
