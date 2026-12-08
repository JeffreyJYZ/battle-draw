//! The Dragon's leap trigger and its clocks through a real `Battle::tick`:
//! the trigger, the 45 px arc, determinism, and the brushes that never enter
//! the state (`c3e6031.pretty.js:1793-1815`, `:2012-1697`).

use super::*;
use crate::sim::dragon::{self, PHASE_AIR, PHASE_NONE, PHASE_WINDUP};

#[test]
fn a_dragon_leaps_after_its_trigger() {
    let mut b = dragon_fight("Dragon", "Rat", 400.0, 7);
    assert_eq!(b.world.units[0].dragon.phase, PHASE_NONE);
    b.tick(DRAGON_DT);
    assert_eq!(
        b.world.units[0].dragon.phase, PHASE_WINDUP,
        "a 400 px chase did not leap"
    );
    assert!(
        b.world.units[0].dragon.leaping,
        "the leap marker is not set"
    );
    // The wind-up lifts the body off the ground on `D * e²` (`:1574`).
    for _ in 0..20 {
        b.tick(DRAGON_DT);
    }
    assert!(
        b.world.units[0].z > 0.0,
        "the wind-up never left the ground"
    );
}

#[test]
fn the_leap_flies_the_extracted_arc() {
    let mut b = dragon_fight("Dragon", "Rat", 400.0, 7);
    b.tick(DRAGON_DT);
    // The wind-up is 0.6 s (`it`, `:2019`).
    let t0 = b.world.time;
    while b.world.units[0].dragon.phase == PHASE_WINDUP {
        b.tick(DRAGON_DT);
    }
    let up = b.world.time - t0;
    assert!((0.55..0.65).contains(&up), "wind-up took {up} s");
    assert_eq!(b.world.units[0].dragon.phase, PHASE_AIR);
    // Pin a straight drop at the body so the air leg ends at once, then time
    // the descent: `z = 0.5 s` (`:1431`, `:1651`).
    b.world.units[0].dragon.role = 0;
    b.world.units[0].aim = b.world.units[0].pos;
    let t1 = b.world.time;
    let mut peak = 0.0f32;
    while b.world.units[0].dragon.phase != PHASE_NONE {
        b.tick(DRAGON_DT);
        peak = peak.max(b.world.units[0].z);
    }
    let down = b.world.time - t1;
    // Tick-quantised: the 0.5 s deadline is compared against an accumulated
    // f32 clock, so the landing can need one tick more than 30.
    assert!(
        (0.5..0.55).contains(&down),
        "descent took {down} s, not the extracted 0.5"
    );
    assert!(
        (peak - dragon::LEAP_HEIGHT).abs() < 1e-4,
        "peak {peak} is not the extracted 45 px"
    );
    assert_eq!(b.world.units[0].z, 0.0, "landed above the ground");
}

#[test]
fn a_circling_leap_hangs_for_its_extracted_hold() {
    let mut b = dragon_fight("Dragon", "Rat", 400.0, 7);
    b.tick(DRAGON_DT);
    // A circling leap (role 2/3) holds aloft for `3.2 * range(0.85, 1.15)`
    // (`:1583`) instead of descending at the aim.
    b.world.units[0].dragon.role = 2;
    while b.world.units[0].dragon.phase == PHASE_WINDUP {
        b.tick(DRAGON_DT);
    }
    let left = b.world.units[0].dragon.timer - b.world.time;
    assert!(
        (3.2 * 0.85..=3.2 * 1.15).contains(&left),
        "hang {left} s is outside the extracted hold"
    );
}

#[test]
fn a_non_dragon_never_enters_the_leap() {
    let mut b = dragon_fight("Soldier", "Rat", 400.0, 7);
    for _ in 0..120 {
        b.tick(DRAGON_DT);
    }
    assert_eq!(b.world.units[0].dragon.phase, PHASE_NONE, "a soldier leapt");
    assert!(!b.world.units[0].dragon.leaping);
}

#[test]
fn the_leap_is_deterministic() {
    let mut a = dragon_fight("Dragon", "Rat", 400.0, 7);
    let mut c = dragon_fight("Dragon", "Rat", 400.0, 7);
    for _ in 0..240 {
        a.tick(DRAGON_DT);
        c.tick(DRAGON_DT);
    }
    assert_eq!(a.world.units[0].pos.x, c.world.units[0].pos.x);
    assert_eq!(a.world.units[0].pos.y, c.world.units[0].pos.y);
    assert_eq!(a.world.units[0].dragon.timer, c.world.units[0].dragon.timer);
    assert_eq!(a.world.sounds.written(), c.world.sounds.written());
}
