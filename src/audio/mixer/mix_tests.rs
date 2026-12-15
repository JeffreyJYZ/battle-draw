//! Pre-master summing: a plain addition, with no invented waveshaper.

use super::*;
use crate::audio::presets::Preset;
use crate::audio::synth::VARIANTS;

/// A pool holding `gains` identical voices reading one known clip at step 1.
fn pools(gains: &[f32]) -> Mixer {
    let mut m = Mixer::new();
    let clip = (Preset::Shot as usize * VARIANTS) as u16;
    for (slot, v) in m.voices.iter_mut().enumerate() {
        *v = super::super::Voice {
            clip,
            pos: 0.0,
            step: 1.0,
            gain: gains.get(slot).copied().unwrap_or(0.0),
            left: 1.0,
            right: 1.0,
            priority: 0,
            started: 0.0,
            wait: 0.0,
            ends: f32::INFINITY,
            live: slot < gains.len(),
        };
    }
    m
}

/// Below full scale the pre-master path is linear: two voices at 0.25 sum to
/// one at 0.5. The removed `s/(1+|s|)` stage gave 0.4 against 0.333, so it
/// fails this by about 10% at a 0.5 peak.
#[test]
fn premaster_sum_is_linear_below_full_scale() {
    let n = 1024;
    let mut one = vec![0.0f32; n * 2];
    let mut double = vec![0.0f32; n * 2];
    let mut pair = vec![0.0f32; n * 2];
    pools(&[0.25]).mix_into(&mut one);
    pools(&[0.5]).mix_into(&mut double);
    pools(&[0.25, 0.25]).mix_into(&mut pair);
    let peak = one.iter().fold(0.0f32, |p, s| p.max(s.abs()));
    assert!((peak - 0.25).abs() < 1e-5, "one-voice peak {peak}");
    for (i, (got, want)) in pair.iter().zip(&double).enumerate() {
        assert!(
            (got - want).abs() < 1e-5,
            "sample {i}: pair {got} != double {want}"
        );
    }
}

/// An extreme sum is not shaped before the master: the pre-master signal stays
/// linear at 1.5, and the bundle's compressor and clamp bound the device output.
#[test]
fn extreme_sum_is_left_to_the_master_compressor() {
    let mut m = pools(&[1.5]);
    let mut buf = vec![0.0f32; 2048];
    m.mix_into(&mut buf);
    let peak = buf.iter().fold(0.0f32, |p, s| p.max(s.abs()));
    assert!((peak - 1.5).abs() < 1e-5, "pre-master peak {peak}");
    m.render(&mut buf);
    assert!(
        buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0),
        "master output left full scale"
    );
}
