//! The voice gain arithmetic at `start_voice`, pinned to the bundle's product
//! `volume * t.gain * attenuation * jitter` (`c3e6031.pretty.js:8533-8536`).

use super::*;

const SEED: u32 = 0x1234_5678;

/// One voice's level at a given event `size`, with the mixer's stream reset so
/// every run draws the same take, rate and gain jitter.
fn voice_gain(event: Event, size: f32) -> f32 {
    let mut m = Mixer::new();
    m.set_state(SEED);
    let layer = event.route(Who::NONE, size, 0.0, 0.0).voices()[0];
    m.start_voice(layer, size, 50.0, 100.0, 0.0);
    m.voices.iter().find(|v| v.live).unwrap().gain
}

/// The bundle folds event `size` into the arm's `t.gain` (`:7422-7438`) and
/// `play` never multiplies it again. A raw `size` at 0.35 / 1 / 3 shifted the
/// level -9.1 / 0 / +9.5 dB, so a second application fails this per size.
#[test]
fn size_is_folded_once_into_voice_gain() {
    for size in [0.35, 1.0, 3.0] {
        let mut m = Mixer::new();
        m.set_state(SEED);
        let layer = Event::Shot.route(Who::NONE, size, 0.0, 0.0).voices()[0];
        m.start_voice(layer, size, 50.0, 100.0, 0.0);
        let got = m.voices.iter().find(|v| v.live).unwrap().gain;

        // `start_voice` draws four LCGs before the gain: thinning, take, rate,
        // then the jitter. A fresh mixer has `recent == 0`, so `n == 1`.
        let spec = m.row(layer);
        let mut state = SEED;
        for _ in 0..3 {
            lcg(&mut state);
        }
        let jitter = 0.85 + 0.3 * lcg(&mut state);
        let want = (spec.volume * layer.gain * jitter * attenuation(0)).min(VOICE_PEAK);
        assert!((got - want).abs() < 1e-6, "size {size}: {got} != {want}");
    }
}

/// A named arm carries its size-dependent gain in `Layer::gain` (`:7625`).
/// The rendered level must follow that gain alone: 0.675 at size 0.35 and a
/// capped 1.4 at size 3, relative to 1.0 at size 1. The old extra `size`
/// factor gave 0.236 and 4.2 instead.
#[test]
fn arm_size_gain_is_applied_once() {
    let base = voice_gain(Event::Trample, 1.0);
    for (size, want) in [(0.35, 0.675), (1.0, 1.0), (3.0, 1.4)] {
        let got = voice_gain(Event::Trample, size) / base;
        assert!(
            (got - want).abs() < 1e-4,
            "size {size}: ratio {got}, want {want}"
        );
    }
}
