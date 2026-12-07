//! What the sim's own state drives: death pops, hit flashes from the event ring, blasts and
//! terrain puffs. The pool and curve tests live in `tests`.

use super::*;
use crate::sim::world::World;
use crate::types::Vec2;

fn scratch_world() -> World {
    World::new(1280.0, 720.0, 1)
}

/// Two units, one per side, facing off; the setup every emitter test starts from.
fn duel() -> World {
    let mut w = scratch_world();
    let mut a = crate::sim::world::mk_unit(0, 0, 0, Vec2 { x: 300.0, y: 300.0 });
    a.max_hp = 100.0;
    a.hp = 100.0;
    let mut b = crate::sim::world::mk_unit(1, 1, 0, Vec2 { x: 340.0, y: 300.0 });
    b.max_hp = 100.0;
    b.hp = 100.0;
    w.units.push(a);
    w.units.push(b);
    w
}

/// A killing blow pops once, and the sim's unit list is untouched: this module never
/// removes a unit, and the pop lives only in its own pool.
#[test]
fn a_death_pops_once_without_touching_the_sim() {
    let mut e = Effects::new();
    let mut w = duel();
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime
    assert_eq!(e.pops.len(), 0);
    let units_before = w.units.len();

    w.units[1].alive = false;
    w.units[1].hp = 0.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert_eq!(e.pops.len(), 1, "a death drew no pop");
    assert_eq!(w.units.len(), units_before, "the sim lost a unit");

    // A second frame with the same dead unit adds no second pop.
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert_eq!(e.pops.len(), 1, "a dead unit popped twice");

    for _ in 0..30 {
        w.time += 1.0 / 60.0;
        e.update(&w, &sounds);
    }
    assert_eq!(e.pops.len(), 0, "the pop never expired");
}

/// The event ring is the damage stream: a health drop with nothing queued raises no flash,
/// and one with a queued hit does. The sim's own sounds decide, never a guess.
#[test]
fn a_flash_needs_the_rings_permission() {
    let mut e = Effects::new();
    let mut w = duel();
    let quiet = crate::audio::Events::new();
    e.update(&w, &quiet);

    w.units[0].hp = 80.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &quiet);
    assert_eq!(e.flash_of(0), 0.0, "a flash with no damage event");

    let mut loud = crate::audio::Events::new();
    loud.emit(crate::audio::Sfx::MeleeHit, 1.0);
    w.units[0].hp = 60.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &loud);
    assert!(e.flash_of(0) > 0.0, "no flash on a hit with an event");
}

/// A barrel leaving the terrain reads as a blast: shake jumps, and it decays to zero.
#[test]
fn a_vanished_barrel_shakes_the_screen() {
    let mut e = Effects::new();
    let mut w = scratch_world();
    w.terrains.push(crate::sim::terrain::Terrain {
        kind: crate::sim::terrain::TerrainKind::Barrel,
        pos: Vec2 { x: 400.0, y: 300.0 },
        radius: 20.0,
        hp: 1.0,
    });
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime: the barrel is the previous frame's spot

    w.terrains.clear();
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert!(e.shake > 0.0, "a blast did not shake");
    assert!(e.particles.len() > 0, "a blast threw no smoke");

    for _ in 0..120 {
        w.time += 1.0 / 60.0;
        e.update(&w, &sounds);
    }
    assert_eq!(e.shake, 0.0, "shake never settled");
    assert_eq!(e.shake_offset(), (0.0, 0.0));
}

/// Water and ice puffs track only terrains the sim models: a unit on none gets neither,
/// one on water splashes.
#[test]
fn terrain_puffs_follow_the_sims_own_terrains() {
    use crate::sim::terrain::{Terrain, TerrainKind};
    let mut w = scratch_world();
    w.units.push(crate::sim::world::mk_unit(
        0,
        0,
        0,
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let sounds = crate::audio::Events::new();
    let mut e = Effects::new();
    e.update(&w, &sounds);
    e.particles.step(0.6); // let any spawn dust expire
    // On no terrain, a cadence frame emits nothing.
    w.tick = 12;
    e.update(&w, &sounds);
    assert_eq!(e.particles.len(), 0, "a puff with no terrain");

    w.terrains.push(Terrain {
        kind: TerrainKind::Water,
        pos: Vec2 { x: 300.0, y: 300.0 },
        radius: 40.0,
        hp: 1.0,
    });
    w.tick = 12;
    e.update(&w, &sounds);
    assert!(e.particles.len() > 0, "no splash in water");
}
