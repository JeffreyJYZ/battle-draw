//! Per-gun empty-magazine reload (`c3e6031.pretty.js`): the Flamethrower's
//! fixed 2.2 with no RNG draw (`:4847`), the Grenadier's `4*rng.range(0.9,1.15)`
//! (`:5032`) and the shared ranged `reloadTime*rng.range(0.9,1.15)` (`:12948`).

use super::fire;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn block(name: &str) -> &'static crate::sim::projectile_def::ProjectileDef {
    UNIT_DEFS[index_of(name)]
        .projectile
        .as_ref()
        .expect("projectile block")
}

/// A shooter at 100 and a Giant target, empty magazine, no cooldown.
fn world_with(name: &str, seed: u64) -> World {
    let mut w = World::new(800.0, 800.0, seed);
    w.units
        .push(mk_unit(0, 0, index_of(name), Vec2 { x: 100.0, y: 100.0 }));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Giant"),
        Vec2 { x: 260.0, y: 100.0 },
    ));
    w.units[0].ammo = 0.0;
    w.units[0].reload = 0.0;
    w.units[0].cooldown = 0.0;
    w
}

#[test]
fn flamethrower_empty_shot_reloads_exactly_two_point_two_without_a_draw() {
    let mut w = world_with("Flamethrower", 15);
    let mut control = World::new(800.0, 800.0, 15);
    let expected_next = control.rng.next_f32();
    fire(&mut w, 0, 1, block("Flamethrower"), 0.033);
    assert_eq!(w.units[0].reload, 2.2, "c3:4847 is the fixed literal");
    assert_eq!(
        w.rng.next_f32(),
        expected_next,
        "the fixed reload draws no RNG"
    );
}

#[test]
fn grenadier_empty_shot_reloads_four_times_range_with_one_draw() {
    let mut w = world_with("Grenadier", 16);
    let mut control = World::new(800.0, 800.0, 16);
    let expected = 4.0 * control.rng.range(0.9, 1.15);
    crate::sim::attack::attack(&mut w, 0, Some(1));
    assert_eq!(w.units[0].reload, expected, "c3:5032 4*rng.range(0.9,1.15)");
    assert_eq!(w.rng.next_f32(), control.rng.next_f32(), "exactly one draw");
}

#[test]
fn soldier_empty_shot_reloads_its_block_reload_jittered_once() {
    let mut w = world_with("Soldier", 17);
    let mut control = World::new(800.0, 800.0, 17);
    let expected = 2.4 * control.rng.range(0.9, 1.15);
    fire(&mut w, 0, 1, block("Soldier"), 1.4);
    assert_eq!(w.units[0].reload, expected, "c3:12948 reloadTime*range");
    assert_eq!(w.rng.next_f32(), control.rng.next_f32(), "exactly one draw");
}
