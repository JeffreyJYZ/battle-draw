//! Tests for this module: synthesis, bounds, the voice/rate caps, mute and allocation.

use super::mixer::Mixer;
use super::synth::{CLIPS, SPECS, synth};
use super::*;
use crate::test_alloc;

pub(super) fn all_sfx() -> [Sfx; CLIPS] {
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
#[test]
fn synthesis_is_deterministic() {
    for (i, spec) in SPECS.iter().enumerate() {
        let a = synth(spec, 0x5EED_0000 + i as u32);
        let b = synth(spec, 0x5EED_0000 + i as u32);
        assert_eq!(a, b, "clip {i} differs between runs");
    }
    // A noise-free clip is seed-independent by construction; a noisy one must not be.
    let noisy = SPECS.iter().find(|s| s.noise > 0.0).unwrap();
    assert_ne!(
        synth(noisy, 1),
        synth(noisy, 2),
        "noise burst ignores its seed"
    );

    let (x, y) = (Mixer::new(), Mixer::new());
    for sfx in all_sfx() {
        assert_eq!(x.clip(sfx), y.clip(sfx), "{sfx:?} not reproducible");
    }
}

/// Every clip, and the full pre-master sum, stays inside `-1..1`.
#[test]
fn envelope_inside_bounds() {
    for sfx in all_sfx() {
        let clip = Mixer::new().clip(sfx).to_vec();
        assert!(!clip.is_empty(), "{sfx:?} is empty");
        let ok = clip
            .iter()
            .all(|s| s.is_finite() && *s >= -1.0 && *s <= 1.0);
        assert!(ok, "{sfx:?} leaves -1..1");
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
            buf.iter().all(|s| *s >= -1.0 && *s <= 1.0),
            "pre-master mix left -1..1"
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
    let sfx = all_sfx();

    let before = test_alloc::count();
    test_alloc::arm(true);
    for _ in 0..5000 {
        for s in sfx {
            m.play(s);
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
