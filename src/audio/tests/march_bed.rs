//! The two global march beds: thresholds, exponential fade, and real output.
//!
//! `c3e6031.pretty.js:8638-8639` asks for `amb-march` at 4 marching Romans and
//! `amb-march-crowd` at 11; `bed` (`:8661-8676`) approaches each name's volume
//! with `setTargetAtTime(..., 0.6)`.

use super::presets::{MARCH_CROWD_LOOP, MARCH_LOOP};
use super::*;
use crate::sim::defs::index_of;
use crate::sim::voices::March;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// `n` Romans in one marching, non-charging cohort.
fn marching_world(n: usize) -> World {
    let mut w = World::new(400.0, 400.0, 5);
    w.cohorts.resize(1, Default::default());
    w.cohorts[0].marching = true;
    for i in 0..n {
        let mut u = mk_unit(
            i as u32,
            0,
            index_of("Roman"),
            Vec2 {
                x: 20.0 + 10.0 * i as f32,
                y: 100.0,
            },
        );
        u.cohort = 0;
        w.units.push(u);
    }
    w
}

#[test]
fn the_bed_targets_follow_the_four_and_eleven_thresholds() {
    let e = Engine::new_muted(false, false);
    for (n, march, crowd) in [
        (3, 0.0, 0.0),
        (4, MARCH_LOOP.volume, 0.0),
        (10, MARCH_LOOP.volume, 0.0),
        (11, MARCH_LOOP.volume, MARCH_CROWD_LOOP.volume),
    ] {
        let w = marching_world(n);
        let (m, c) = March::read(&w).beds();
        e.set_march_beds(m, c);
        let (target, _) = e.march_gains();
        assert_eq!(target, (march, crowd), "{n} Romans");
    }
}

#[test]
fn a_lit_bed_fades_in_and_out_exponentially() {
    let mut m = Mixer::new();
    m.set_march_beds(true, false);
    m.advance(1.0);
    let early = m.amb_gain(0);
    assert!(
        early > 0.0 && early < MARCH_LOOP.volume,
        "not a fade: {early}"
    );
    m.advance(5.0);
    assert!((m.amb_gain(0) - MARCH_LOOP.volume).abs() < 1e-3);
    assert_eq!(m.amb_gain(1), 0.0, "the crowd bed sounded below 11");
    m.set_march_beds(false, false);
    m.advance(6.0);
    assert!(m.amb_gain(0) < 1e-3, "the bed never released");
}

#[test]
fn a_lit_bed_renders_and_a_dark_one_falls_silent() {
    let mut m = Mixer::new();
    m.set_march_beds(true, true);
    let mut buf = vec![0.0f32; 2048];
    for _ in 0..20 {
        m.mix_into(&mut buf);
    }
    let lit: f32 = buf.iter().map(|s| s * s).sum();
    assert!(lit > 0.0, "a lit bed rendered silence");
    m.set_march_beds(false, false);
    for _ in 0..200 {
        m.mix_into(&mut buf);
    }
    let dark: f32 = buf.iter().map(|s| s * s).sum();
    assert!(dark < 1e-3, "a released bed still rings: {dark}");
}
