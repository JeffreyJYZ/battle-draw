//! Effects behaviour: pool caps, lifetimes, shake decay, and what the sim's own state
//! drives. The no-allocation test lives in `alloc.rs` beside the counting allocator.

use super::draw::{flash_allows, flash_mix, flashed_tint, pop_shape};
use super::pool::{PARTICLES, POPS, TRAILS};
use super::*;
use crate::sim::world::World;
use crate::types::Vec2;

#[test]
fn the_particle_pool_holds_its_cap_under_a_burst() {
    let mut e = Effects::new();
    for i in 0..(PARTICLES * 4) {
        e.particles
            .spawn(i as f32, 0.0, 0.0, 0.0, 2.0, 0.4, Puff::Dust);
    }
    assert_eq!(e.particles.len(), PARTICLES, "a burst exceeded the cap");
    // A step at the cap still cannot grow it, and expiry only shrinks it.
    e.particles.step(0.5);
    assert!(e.particles.len() <= PARTICLES);
}

#[test]
fn every_pool_refuses_past_its_cap() {
    let mut e = Effects::new();
    for i in 0..(TRAILS * 3) {
        e.trails.spawn(i as f32, 0.0, 0.2, 0);
        e.marks.spawn(i as f32, 0.0, 0.2, 1);
        e.pops.spawn(i as f32, 0.0, 0.0, 4.0, 0, 0, 0.2);
    }
    assert_eq!(e.trails.len(), TRAILS);
    assert_eq!(e.marks.len(), 64);
    assert_eq!(e.pops.len(), POPS);
}

#[test]
fn effects_expire_after_their_lifetime() {
    let mut e = Effects::new();
    e.particles.spawn(0.0, 0.0, 0.0, 0.0, 2.0, 0.25, Puff::Dust);
    e.particles.step(0.1);
    assert_eq!(e.particles.len(), 1, "gone before its ttl");
    e.particles.step(0.2);
    assert_eq!(e.particles.len(), 0, "outlived its ttl");

    e.pops.spawn(0.0, 0.0, 0.0, 4.0, 0, 0, POP_TTL);
    e.pops.step(POP_TTL - 0.01);
    assert_eq!(e.pops.len(), 1);
    e.pops.step(0.02);
    assert_eq!(e.pops.len(), 0);

    e.trails.spawn(0.0, 0.0, TRAIL_TTL, 0);
    e.trails.step(TRAIL_TTL / 2.0);
    assert_eq!(e.trails.len(), 1);
    e.trails.step(TRAIL_TTL / 2.0);
    assert_eq!(e.trails.len(), 0);

    e.marks.spawn(0.0, 0.0, MARK_TTL, 0);
    e.marks.step(MARK_TTL);
    assert_eq!(e.marks.len(), 0);
}

#[test]
fn the_flash_decays_and_triggers_only_above_the_extracted_luminance() {
    let mut e = Effects::new();
    e.flash[0] = 1.0;
    for _ in 0..20 {
        e.flash[0] = (e.flash[0] - (1.0 / 20.0)).max(0.0);
    }
    assert_eq!(e.flash[0], 0.0);
    assert_eq!(flash_mix(0.0), 0.0);
    assert_eq!(flash_mix(1.0), 1.0);
    // A dark outline never flashes, a bright fill does.
    assert!(!flash_allows(0.1));
    assert!(flash_allows(0.5));
    assert_eq!(flashed_tint((0.2, 0.2, 0.2), 1.0), (0.2, 0.2, 0.2));
}

#[test]
fn the_shake_decays_to_exactly_zero() {
    let mut e = Effects::new();
    e.shake = SHAKE_BLAST;
    assert!(e.shake_offset() != (0.0, 0.0));
    for _ in 0..60 {
        e.shake *= (-SHAKE_DECAY * (1.0 / 60.0)).exp();
        if e.shake <= SHAKE_EPSILON {
            e.shake = 0.0;
        }
    }
    assert_eq!(e.shake, 0.0);
    assert_eq!(e.shake_offset(), (0.0, 0.0));
}

#[test]
fn a_pop_starts_bigger_then_shrinks_and_fades() {
    let (s0, a0) = pop_shape(0.0, POP_TTL);
    let (s1, _) = pop_shape(0.1, POP_TTL);
    let (s2, a2) = pop_shape(POP_TTL, POP_TTL);
    assert!(s1 > s0, "no overshoot");
    assert!(s2 < s0, "does not shrink on the way out");
    assert!(a0 > a2, "does not fade");
    assert!((0.0..=1.0).contains(&a2));
}
