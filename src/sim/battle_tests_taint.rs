//! The water taint producer in play (`c3e6031.pretty.js:819`, `:907-911`):
//! a plague body stamps the pond it stands in, the field spreads on its
//! cadence, the shader's blue channel lights, and tainted water infects.

use super::*;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{mk_terrain, mk_unit};

fn pond(seed: u64) -> (battle::Battle, Vec2) {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), seed);
    b.started = true;
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world.rebuild_water();
    (b, at)
}

fn ticks(b: &mut battle::Battle, n: usize) {
    for _ in 0..n {
        b.tick(1.0 / 60.0);
    }
}

fn cell_of(b: &battle::Battle, at: Vec2) -> usize {
    b.world
        .water
        .grid()
        .index(at)
        .expect("the pond's middle is on the grid")
}

#[test]
fn a_plague_body_taints_the_pond_and_the_channel_lights() {
    let (mut b, at) = pond(5);
    let mut u = mk_unit(0, 0, defs::index_of("Boar"), at);
    u.plague = 10.0;
    // Stunned: it stays in the pond instead of walking out of it.
    u.stun = 1e3;
    b.world.units.push(u);
    ticks(&mut b, 31);
    let cell = cell_of(&b, at);
    assert!(
        b.world.water.taint_at_index(cell) > 0.0,
        "the plague body stamped no taint"
    );
    // The shader fades a fresh cell in over half a second.
    ticks(&mut b, 30);
    let blue = b.world.water.taint_channel(b.world.time);
    assert!(blue[cell] > 0.0, "the tainted cell drew no blue");
}

#[test]
fn a_plague_corpse_taints_the_pond() {
    let (mut b, at) = pond(6);
    let mut body = mk_unit(0, 0, defs::index_of("Boar"), at);
    body.alive = false;
    body.hp = 0.0;
    body.plague = 10.0;
    b.world.units.push(body);
    ticks(&mut b, 31);
    let cell = cell_of(&b, at);
    assert!(
        b.world.water.taint_at_index(cell) > 0.0,
        "the plague corpse stamped no taint"
    );
}

#[test]
fn tainted_water_eventually_infects_a_body_standing_in_it() {
    let (mut b, at) = pond(7);
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.stun = 1e3;
    b.world.units.push(u);
    // A long-lived source, so the window outlasts the roll.
    b.world.water.taint_at(at, 1e4, 0.0);
    let mut caught = false;
    for _ in 0..4000 {
        b.tick(1.0 / 60.0);
        if b.world.units[0].plague > 0.0 {
            caught = true;
            break;
        }
    }
    assert!(caught, "tainted water never infected the body in it");
}
