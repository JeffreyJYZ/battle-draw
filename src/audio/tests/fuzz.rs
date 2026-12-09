//! A long deterministic run over the whole event table at extreme parameters,
//! plus the non-finite inputs the public entry points must contain.

use super::super::catalog::ALL;
use super::super::mixer::Mixer;
use super::super::synth::lcg;
use super::super::*;
use super::check_block;

/// Every block is finite and inside full scale, the pool stays capped, and it
/// drains when the run stops.
#[test]
fn a_fuzz_run_never_leaves_full_scale_or_nan() {
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; 512];
    let mut state = 0x9E37_79B9u32;
    let sizes = [
        0.0,
        0.01,
        0.2,
        0.4,
        1.0,
        1.2,
        3.0,
        11.0,
        1e6,
        f32::MAX,
        -1.0,
    ];
    let xs = [
        0.5,
        0.0,
        1.0,
        100.0,
        -1e6,
        1e30,
        -1e30,
        f32::MIN_POSITIVE,
        f32::MAX,
    ];
    let widths = [100.0, 1.0, 0.0, -1.0, 1e-30, 1e30, f32::MAX];
    let pick = |state: &mut u32, len: usize| (lcg(state) * len as f32) as usize % len;
    for i in 0..3000 {
        let event = ALL[i % ALL.len()];
        let size = sizes[pick(&mut state, sizes.len())];
        let x = xs[pick(&mut state, xs.len())];
        let width = widths[pick(&mut state, widths.len())];
        m.play_event(event, size, x, width);
        if i % 7 == 0 {
            m.render(&mut buf);
            check_block(&buf, &format!("fuzz {i}"));
            assert!(m.live_voices() <= VOICES);
        }
        if i % 53 == 0 {
            m.advance(0.13);
        }
        if i % 101 == 0 {
            m.set_muted(!m.muted());
        }
    }
    m.set_muted(false);
    for _ in 0..400 {
        m.render(&mut buf);
        check_block(&buf, "fuzz settle");
    }
    assert_eq!(m.live_voices(), 0, "a fuzz voice never freed");
}

/// A non-finite placement or master gain is contained, never propagated: a
/// single NaN used to poison the bus for every later block.
#[test]
fn non_finite_inputs_are_contained() {
    let mut buf = vec![0.0f32; 512];
    let mut m = Mixer::new();
    m.play_event(ALL[0], 1.0, f32::NAN, 100.0);
    m.render(&mut buf);
    check_block(&buf, "NaN x");
    // The bus is not poisoned: a normal voice after it renders clean.
    m.play(Sfx::Victory);
    m.render(&mut buf);
    check_block(&buf, "after NaN x");

    let mut m = Mixer::new();
    m.set_master(f32::NAN);
    m.play(Sfx::Victory);
    m.render(&mut buf);
    check_block(&buf, "NaN master");
}
