//! Follow-up tests for the wet Engage: its cooldown gate and the trample hold
//! that outranks its walk.

use super::tests::no_pause;
use super::*;
use crate::sim::state;
use crate::sim::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{mk_terrain, mk_unit};
use crate::types::Vec2;

fn wet_world(me: &str, foe_at: Vec2) -> World {
    let mut w = World::new(1280.0, 720.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        crate::sim::defs::index_of(me),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let mut v = mk_unit(1, 1, crate::sim::defs::index_of("Rat"), foe_at);
    v.hp = 1e6;
    v.max_hp = 1e6;
    w.units.push(v);
    w.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        200.0,
    ));
    w.rebuild_water();
    no_pause(&mut w);
    w
}

#[test]
fn wet_engage_melee_respects_the_cooldown() {
    let mut w = wet_world("Cavalry", Vec2 { x: 112.0, y: 100.0 });
    w.units[0].state = state::ENGAGE;
    w.units[0].facing = 0.0;
    let mut last = w.units[1].hp;
    let mut blows = 0;
    for _ in 0..30 {
        // Keep the victim in reach so the count measures the cooldown alone.
        w.units[1].pos = Vec2 {
            x: w.units[0].pos.x + 12.0,
            y: w.units[0].pos.y,
        };
        step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
        if w.units[1].hp < last {
            blows += 1;
            last = w.units[1].hp;
        }
    }
    assert_eq!(blows, 1, "wet Engage landed {blows} blows in half a second");
}

#[test]
fn engage_movement_honours_a_live_trample_hold() {
    let mut w = wet_world("Cavalry", Vec2 { x: 100.0, y: 400.0 });
    w.units[0].state = state::ENGAGE;
    w.units[0].sub_state = 1;
    w.units[0].timer = 10.0;
    w.units[0].vel = Vec2 { x: 75.0, y: 0.0 };
    w.units[0].facing = 0.0;
    for _ in 0..20 {
        step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
    }
    let held = w.units[0].vel.x.det_hypot(w.units[0].vel.y);
    assert!(
        held > 150.0,
        "a live hold moved at {held}, not full speed N"
    );
    w.units[0].timer = w.time;
    // Park the victim straight ahead so the walk arm, not a slow vehicle turn,
    // is what the settled speed measures.
    w.units[1].pos = Vec2 {
        x: w.units[0].pos.x + 300.0,
        y: w.units[0].pos.y,
    };
    for _ in 0..60 {
        step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
    }
    let speed = w.units[0].vel.x.det_hypot(w.units[0].vel.y);
    assert!(
        (50.0..100.0).contains(&speed),
        "after the hold the Engage speed is {speed}, not the 75 walkSpeed"
    );
}
