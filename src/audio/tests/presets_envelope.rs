//! Envelope-shape locks for the loud presets (P9). A roar must not decay like
//! a click and a blast must keep its low end; these pins catch a silent synth
//! rewrite that turns one into the other.

use super::mixer::Mixer;
use super::presets::{PRESETS, Preset};
use super::synth::{synth, variant};

fn fractions(p: Preset) -> (f32, f32, f32) {
    let spec = &PRESETS[p as usize];
    let total = spec.attack + spec.sustain + spec.decay;
    (
        spec.attack / total,
        spec.sustain / total,
        spec.decay / total,
    )
}

fn peak_of(p: Preset, take: usize) -> f32 {
    let m = Mixer::new();
    let clip = m.clip(p, take);
    clip.iter().fold(0.0f32, |x, y| x.max(y.abs()))
}

#[test]
fn heavy_has_a_short_attack_and_a_tail() {
    let (a, _s, d) = fractions(Preset::Heavy);
    assert!(a < 0.05, "heavy attack {a} is not short");
    assert!(d > 0.6, "heavy has no tail, decay fraction {d}");
    assert!((peak_of(Preset::Heavy, 0) - 1.0).abs() < 1e-6);
    let c = synth(
        &PRESETS[Preset::Heavy as usize],
        variant(Preset::Heavy as usize, 0),
    );
    let p2 = c.iter().fold(0.0f32, |x, y| x.max(y.abs()));
    assert!((p2 - 1.0).abs() < 1e-6);
}

#[test]
fn roar_is_sustained_and_rough() {
    let (a, s, d) = fractions(Preset::Roar);
    assert!(s > 0.3, "roar sustain fraction {s} too short");
    assert!(a < 0.1, "roar attack {a} too slow");
    assert!(d > 0.3, "roar decay {d} too short");
    assert!((peak_of(Preset::Roar, 0) - 1.0).abs() < 1e-6);
    assert!(PRESETS[Preset::Roar as usize].noise >= 0.45);
}

#[test]
fn blast_has_low_end_and_a_tail() {
    let spec = &PRESETS[Preset::Blast as usize];
    assert!(spec.hz1 <= 40.0, "blast low end missing, hz1 {}", spec.hz1);
    let (a, _s, d) = fractions(Preset::Blast);
    assert!(a < 0.02, "blast attack {a} not instant");
    assert!(d > 0.7, "blast decay fraction {d} too short");
    assert!((peak_of(Preset::Blast, 0) - 1.0).abs() < 1e-6);
}

#[test]
fn fire_is_a_sustained_hiss() {
    let (a, s, d) = fractions(Preset::Fire);
    assert!(s > 0.3, "fire sustain fraction {s} too short");
    assert!(PRESETS[Preset::Fire as usize].noise >= 0.75);
    assert!((peak_of(Preset::Fire, 0) - 1.0).abs() < 1e-6);
    let _ = (a, d);
}

#[test]
fn win_rings_out() {
    let (a, s, d) = fractions(Preset::Win);
    assert!(a < 0.02, "win attack {a} too slow");
    assert!(s > 0.05, "win has no sustain {s}");
    assert!(d > 0.7, "win decay fraction {d} too short");
    assert!((peak_of(Preset::Win, 0) - 1.0).abs() < 1e-6);
}
