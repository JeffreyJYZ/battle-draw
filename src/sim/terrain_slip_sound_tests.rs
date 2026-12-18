//! The dry-peel pass at `c3e6031.pretty.js:88-95`: a body moving at the
//! bundle's `v = 20` (`:38`) starts `slip` once at magnitude 1 with its own
//! type, while a slower body is left alone. No added symbol is named here, so
//! these tests compile against `a99ec69` and go red on the old ungated,
//! silent kick.

use super::super::defs::index_of;
use super::super::terrain::TerrainKind;
use super::super::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

fn peel_world(speed_x: f32) -> World {
    let mut w = World::new(400.0, 400.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Banana,
        Vec2 { x: 100.0, y: 100.0 },
        20.0,
    ));
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 100.0, y: 100.0 });
    u.vel = Vec2 { x: speed_x, y: 0.0 };
    w.units.push(u);
    w
}

fn slips(w: &World) -> Vec<u64> {
    (0..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some("Slip"))
        .collect()
}

/// `c3:88-95`: 25 px/s clears the gate, so the peel kicks and the slip sound
/// is queued at magnitude 1. The sound sits at the peel, not the body, and
/// the kick's 0.9 stun and reversal stay exactly as they were.
#[test]
fn a_fast_body_on_a_dry_peel_queues_one_slip_at_magnitude_one() {
    let mut w = peel_world(25.0);
    super::apply_fluids(&mut w);
    let heard = slips(&w);
    assert_eq!(
        heard.len(),
        1,
        "fast peel queued {} Slip events",
        heard.len()
    );
    assert_eq!(w.sounds.size(heard[0]), Some(1.0), "Slip magnitude moved");
    let at = w
        .sounds
        .position(heard[0])
        .expect("the Slip slot is still in the ring");
    assert_eq!(at.0, 100.0, "Slip must sit at the peel");
    assert!(w.units[0].stun >= 0.9, "the kick no longer stuns");
    assert!(w.units[0].vel.x < 0.0, "the kick no longer reverses");
}

/// `c3:88-89` uses `< v`, so exactly 20 px/s slips. An inclusive boundary
/// pins the comparison: a 20 px/s body is audible, 19.999 is not.
#[test]
fn the_slip_gate_is_inclusive_at_twenty() {
    let mut at = peel_world(super::PEEL_SLIP_SPEED);
    super::apply_fluids(&mut at);
    assert_eq!(slips(&at).len(), 1, "20 px/s missed the inclusive gate");
    assert!(at.units[0].stun >= 0.9, "20 px/s was not kicked");

    let mut under = peel_world(19.999);
    super::apply_fluids(&mut under);
    assert!(slips(&under).is_empty(), "19.999 px/s slipped");
    assert_eq!(under.units[0].stun, 0.0, "19.999 px/s was stunned");
}

/// A body below the gate neither sounds nor moves: the old code fired a 0.9
/// stun and a reversed velocity every tick, which this control refuses.
#[test]
fn a_slow_body_on_a_dry_peel_is_silent_and_unmoved() {
    let mut w = peel_world(0.0);
    super::apply_fluids(&mut w);
    assert_eq!(w.sounds.written(), 0, "a still body queued a sound");
    assert_eq!(w.units[0].stun, 0.0, "a still body was stunned");
    assert_eq!(w.units[0].vel.x, 0.0, "a still body's velocity moved");
}

/// `c3:66` skips a peel with a positive `cool`; the port models the floating
/// half of that guard through `afloat` (`sim/terrain.rs:44-47`). A floating
/// peel must not slip a fast body either.
#[test]
fn a_floating_peel_does_not_slip() {
    let mut w = peel_world(25.0);
    w.terrains[0].afloat = true;
    super::apply_fluids(&mut w);
    assert!(slips(&w).is_empty(), "a floating peel slipped a body");
    assert_eq!(w.units[0].stun, 0.0, "a floating peel stunned a body");
}
