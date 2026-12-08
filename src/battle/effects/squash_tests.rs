//! The Slime's hop squash: in the air it narrows and stretches, on landing it pulses flat and
//! settles back to rest.

use super::*;
use crate::sim::slime::HOP_TIME;
use crate::sim::world::World;

const START: f32 = 9.68;
const REST_AFTER: f32 = 0.4;

#[test]
fn a_slime_squashes_on_landing_and_pulses_back_to_rest() {
    // Mid-air: `1 - 0.12 sin(pi/2)`, narrower and taller.
    let air = hop_squash(START + HOP_TIME * 0.5, START, START);
    assert!((air - 0.88).abs() < 1e-3, "mid-air squash is {air}");
    // The frame it lands: the 0.22 pulse at full.
    let landed = hop_squash(START + HOP_TIME, START, START + HOP_TIME + REST_AFTER);
    assert!((landed - 1.22).abs() < 1e-3, "landing squash is {landed}");
    // Halfway through the pulse's window, half of it.
    let half = hop_squash(
        START + HOP_TIME + POST * 0.5,
        START,
        START + HOP_TIME + REST_AFTER,
    );
    assert!((half - 1.11).abs() < 1e-3, "halfway squash is {half}");
    // And gone: back to rest (the clamp leaves a float hair, not a visible squash).
    let rest = hop_squash(
        START + HOP_TIME + POST,
        START,
        START + HOP_TIME + REST_AFTER,
    );
    assert!(
        (rest - 1.0).abs() < 1e-5,
        "the pulse outlived its 0.16 s: {rest}"
    );
}

#[test]
fn a_grounded_slime_stretches_just_before_it_leaps() {
    // `1 + 0.12 V(1 - (timer - time) / 0.14)`: at the deadline, full; 0.07 before it, half.
    // The last hop is seconds behind, so its landing pulse is long gone.
    assert!((hop_squash(10.0, START - 2.0, 10.0) - 1.12).abs() < 1e-3);
    let half = hop_squash(10.0 - PRE * 0.5, START - 2.0, 10.0);
    assert!((half - 1.06).abs() < 1e-3, "anticipation is {half}");
    // A slime that never hopped has no landing term, and long before its leap it is at rest.
    assert_eq!(hop_squash(10.0 - PRE, -1.0, 10.0), 1.0);
}

#[test]
fn a_slime_coils_linear_into_takeoff_and_is_rest_before_the_window() {
    // The named pre-leap term at `c3:24107`: flat at rest, full `AIR` at the deadline.
    assert_eq!(coil(10.0 - PRE, 10.0), 1.0);
    assert!((coil(10.0 - PRE * 0.5, 10.0) - 1.06).abs() < 1e-3);
    assert!((coil(10.0, 10.0) - 1.12).abs() < 1e-3);
    // The bundle's clamp holds it at full once the deadline passes; the leap's air branch
    // takes over from there (`:24102-24103`).
    assert!((coil(11.0, 10.0) - 1.12).abs() < 1e-3);
}

#[test]
fn an_unhopped_unit_stays_at_rest_through_the_update() {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 1);
    w.units.push(crate::sim::world::mk_unit(
        0,
        0,
        0,
        crate::types::Vec2 { x: 100.0, y: 100.0 },
    ));
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds);
    assert_eq!(e.squash_of(0), 1.0, "a non-hopper was squashed");
}

#[test]
fn the_update_carries_the_hop_pulse_to_the_field_state() {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 2);
    w.units.push(crate::sim::world::mk_unit(
        0,
        0,
        17,
        crate::types::Vec2 { x: 100.0, y: 100.0 },
    ));
    let sounds = crate::audio::Events::new();
    w.time = 10.0;
    w.units[0].slime.hop_start = START;
    // Past the anticipation window, so only the landing pulse is live.
    w.units[0].slime.next_hop = w.time + REST_AFTER;
    e.update(&w, &sounds);
    assert!(
        (e.squash_of(0) - 1.22).abs() < 1e-3,
        "the landing pulse is {}",
        e.squash_of(0)
    );
}
