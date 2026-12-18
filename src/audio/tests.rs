//! Tests for this module: synthesis, bounds, the voice/rate caps, mute and allocation.

use super::catalog::ALL;
use super::mixer::Mixer;
use super::presets::{COUNT, Preset};
use super::synth::{VARIANTS, variant};
use super::*;
use crate::test_alloc;

/// Every rendered sample finite and within full scale: the master compressor's
/// final clamp can land exactly on 1, so the bound is inclusive.
pub(super) fn check_block(buf: &[f32], label: &str) {
    for (i, s) in buf.iter().enumerate() {
        assert!(s.is_finite(), "{label}: sample {i} is {s}");
        assert!(
            s.abs() <= 1.0,
            "{label}: sample {i} is {s}, past full scale"
        );
    }
}

/// The pre-master sum is a plain addition with no shaper: finite, but not
/// bounded to full scale until the master compressor runs.
pub(super) fn check_finite(buf: &[f32], label: &str) {
    for (i, s) in buf.iter().enumerate() {
        assert!(s.is_finite(), "{label}: sample {i} is {s}");
    }
}

/// Energy of one interleaved channel: how a stereo image is measured.
pub(super) fn energy(buf: &[f32], channel: usize) -> f32 {
    buf.iter().skip(channel).step_by(2).map(|s| s * s).sum()
}

/// The seven legacy sounds, in discriminant order.
pub(super) fn all_sfx() -> [Sfx; 7] {
    [
        Sfx::MeleeHit,
        Sfx::Death,
        Sfx::Launch,
        Sfx::Impact,
        Sfx::Spawn,
        Sfx::UiClick,
        Sfx::Victory,
    ]
}

/// Same parameters, same samples: the synth has no clock and no unseeded randomness.
/// Every take of every preset differs from its siblings, in pitch, envelope or noise.
#[test]
fn synthesis_is_deterministic_and_takes_differ() {
    let m = Mixer::new();
    for p in Preset::ALL {
        for take in 0..VARIANTS {
            assert_eq!(
                m.clip(p, take),
                m.clip(p, take),
                "{p:?} take {take} differs between runs"
            );
        }
        for take in 1..VARIANTS {
            assert_ne!(
                m.clip(p, 0),
                m.clip(p, take),
                "{p:?} take {take} repeats take 0"
            );
        }
    }
    // The derivation is pure: same preset and take, same parameters.
    for p in 0..COUNT {
        for t in 0..VARIANTS {
            let (a, b) = (variant(p, t), variant(p, t));
            assert_eq!((a.rate, a.decay, a.seed), (b.rate, b.decay, b.seed));
        }
    }
}

/// Every clip stays inside `-1..1`. The pre-master sum is a plain addition, as
/// in the bundle, so it stays finite but need not be inside full scale; the
/// master compressor and clamp bound the rendered output.
#[test]
fn envelope_inside_bounds() {
    let m = Mixer::new();
    for p in Preset::ALL {
        for take in 0..VARIANTS {
            let clip = m.clip(p, take);
            assert!(!clip.is_empty(), "{p:?} take {take} is empty");
            assert!(
                clip.iter()
                    .all(|s| s.is_finite() && *s >= -1.0 && *s <= 1.0),
                "{p:?} take {take} leaves -1..1"
            );
        }
    }

    // Every sound from every slot, over several buffers of decay.
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; 1024];
    for _ in 0..40 {
        for sfx in all_sfx() {
            m.play(sfx);
        }
        m.mix_into(&mut buf);
        assert!(
            buf.iter().all(|s| s.is_finite()),
            "pre-master mix went non-finite"
        );
        m.render(&mut buf);
        assert!(
            buf.iter().all(|s| *s >= -1.0 && *s <= 1.0),
            "output left -1..1"
        );
    }
}

/// Muted output is exact silence, and unmuting brings the signal back.
#[test]
fn mute_silences_output() {
    let mut m = Mixer::new();
    m.set_muted(true);
    let mut buf = vec![0.0f32; 4096];
    for sfx in all_sfx() {
        m.play(sfx);
    }
    // The master ramps over 0.05 s; render through it before demanding silence.
    m.render(&mut vec![0.0f32; 4800]); // 2400 frames = 0.05 s
    m.render(&mut buf);
    assert!(buf.iter().all(|s| *s == 0.0), "muted output was not silent");
    assert!(m.muted());

    m.set_muted(false);
    m.play(Sfx::Victory);
    m.render(&mut buf);
    assert!(
        buf.iter().any(|s| s.abs() > 0.0),
        "unmuted output stayed silent"
    );
}

/// After startup, playing and rendering never allocate: a burst is a write to arrays.
#[test]
fn no_allocation_after_startup() {
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; 512];
    m.render(&mut buf);

    let before = test_alloc::count();
    test_alloc::arm(true);
    for _ in 0..5000 {
        for e in ALL {
            m.play_event(e, 1.0, 25.0, 100.0);
        }
        m.render(&mut buf);
        m.set_muted(true);
        m.set_muted(false);
    }
    test_alloc::arm(false);
    let n = m.played();
    let allocated = test_alloc::count() - before;
    assert_eq!(allocated, 0, "allocated while playing");
    assert!(n > 0, "nothing played");
}

#[path = "tests/arrowhit_gain.rs"]
mod arrowhit_gain;
#[path = "tests/bounce_name_row.rs"]
mod bounce_name_row;
#[path = "tests/burst.rs"]
mod burst;
#[path = "tests/emit.rs"]
mod emit;
#[path = "tests/emit_ranged.rs"]
mod emit_ranged;
#[path = "tests/engine.rs"]
mod engine;
#[path = "tests/events.rs"]
mod events;
#[path = "tests/fuzz.rs"]
mod fuzz;
#[path = "tests/hatoff_gain_delay.rs"]
mod hatoff_gain_delay;
#[path = "tests/limits.rs"]
mod limits;
#[path = "tests/mute.rs"]
mod mute;
#[path = "tests/presets_envelope.rs"]
mod presets_envelope;
#[path = "tests/shock_emit.rs"]
mod shock_emit;
#[path = "tests/shot_sniper_row.rs"]
mod shot_sniper_row;
#[path = "tests/splash_silence.rs"]
mod splash_silence;
#[path = "tests/steam_gain.rs"]
mod steam_gain;
#[path = "tests/strike_random_gate.rs"]
mod strike_random_gate;
#[path = "tests/ui_rate.rs"]
mod ui_rate;
