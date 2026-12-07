//! Wiring tests: the sim's puff requests become puff-pool entries, bounded and
//! without a backlog burst on the first frame.

use super::*;
use crate::sim::dust::DustKind;
use crate::sim::world::World;

fn primed() -> (Effects, World, crate::audio::Events) {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 1);
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime
    w.time += 1.0 / 60.0;
    (e, w, sounds)
}

/// A landing and a trample request each draw one entry of their own kind, with
/// the anchor, angle and size the sim recorded unchanged.
#[test]
fn sim_dust_reaches_the_puff_pool() {
    let (mut e, mut w, sounds) = primed();
    w.dust.add(100.0, 200.0, 0.0, 2.0, DustKind::Dust);
    w.dust.add(110.0, 210.0, -1.5, 1.0, DustKind::Splash);
    e.update(&w, &sounds);
    assert_eq!(e.particles.len(), 2, "a request was dropped");
    let dust = e
        .particles
        .iter()
        .find(|p| p.kind == Puff::Dust)
        .expect("no dust entry");
    assert_eq!(
        (dust.x, dust.y, dust.angle, dust.size),
        (100.0, 200.0, 0.0, 2.0)
    );
    assert!(e.particles.iter().any(|p| p.kind == Puff::Splash));
}

/// The frame that primes the effects window consumes the backlog without
/// drawing it: a battle already in progress must not splash all its old
/// landings at once.
#[test]
fn a_priming_frame_discards_the_backlog() {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 1);
    let sounds = crate::audio::Events::new();
    w.dust.add(10.0, 10.0, 0.0, 2.0, DustKind::Dust);
    e.update(&w, &sounds);
    assert_eq!(
        e.particles.len(),
        0,
        "the backlog was drawn on the first frame"
    );
    assert_eq!(e.seen_dust, 1, "the backlog was not consumed");
    w.time += 1.0 / 60.0;
    w.dust.add(20.0, 20.0, 0.0, 2.0, DustKind::Dust);
    e.update(&w, &sounds);
    assert_eq!(e.particles.len(), 1, "a fresh request was dropped");
}

/// One frame never draws more than the existing per-frame budget, however many
/// requests queued; the rest are discarded rather than drawn late.
#[test]
fn one_frame_is_bounded_by_the_budget() {
    let (mut e, mut w, sounds) = primed();
    for i in 0..100 {
        w.dust.add(i as f32, 0.0, 0.0, 2.0, DustKind::Dust);
    }
    e.update(&w, &sounds);
    assert_eq!(e.particles.len(), super::spawn::BUDGET);
    assert_eq!(e.seen_dust, 100);
}
