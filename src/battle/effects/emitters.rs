//! What the sim's own state drives: death bodies, hit flashes from the event ring, blasts and
//! terrain puffs. The pool, kind-set and curve tests live in `tests`.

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

/// A killing blow leaves one body, and the sim's unit list is untouched: this module never
/// removes a unit, and the body lives only in its own pool.
#[test]
fn a_death_leaves_one_body_without_touching_the_sim() {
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
    assert_eq!(e.pops.len(), 1, "a death drew no body");
    assert_eq!(w.units.len(), units_before, "the sim lost a unit");

    // A second frame with the same dead unit adds no second body.
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert_eq!(e.pops.len(), 1, "a dead unit drew twice");

    // The corpse lives for the ghost's whole window (`0.35 + 1.2 = 1.55 s`, `:27220-27222`), not
    // the body's `1.1 s`, so it needs 94 frames at 60 Hz, not 70.
    for _ in 0..100 {
        w.time += 1.0 / 60.0;
        e.update(&w, &sounds);
    }
    assert_eq!(e.pops.len(), 0, "the body never expired");
}

/// The event ring is the damage stream: a health drop with nothing queued raises no flash,
/// and one with a queued hit does.
#[test]
fn a_flash_needs_the_rings_permission() {
    let mut e = Effects::new();
    let mut w = duel();
    let quiet = crate::audio::Events::new();
    e.update(&w, &quiet);

    w.units[0].hp = 80.0;
    w.units[0].flash = 1.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &quiet);
    assert_eq!(e.flash_of(0), 0.0, "a flash with no damage event");

    let mut loud = crate::audio::Events::new();
    loud.emit(crate::audio::Sfx::MeleeHit, 1.0);
    w.units[0].hp = 60.0;
    w.units[0].flash = 1.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &loud);
    assert!(e.flash_of(0) > 0.0, "no flash on a hit with an event");
}

/// A blocked hit flashes at the bundle's `0.4` and a clean one at `1.0`, read from the sim's
/// own `u.flash` (`c3e6031.pretty.js:11004`, `src/sim/damage.rs:125`).
#[test]
fn a_blocked_hit_flashes_weaker_than_a_clean_one() {
    let mut e = Effects::new();
    let mut w = duel();
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds);

    let mut loud = crate::audio::Events::new();
    loud.emit(crate::audio::Sfx::MeleeHit, 1.0);
    w.units[0].hp = 90.0;
    w.units[0].flash = 0.4;
    w.time += 1.0 / 60.0;
    e.update(&w, &loud);
    assert_eq!(e.flash_of(0), 0.4, "a blocked hit did not flash 0.4");
}

/// A barrel leaving the terrain is a blast: it throws splash puffs, never dust or smoke, and
/// nothing shakes, because the reference has no camera shake.
#[test]
fn a_vanished_barrel_throws_splash_puffs_and_no_shake() {
    let mut e = Effects::new();
    let mut w = scratch_world();
    w.terrains.push(crate::sim::terrain::Terrain {
        kind: crate::sim::terrain::TerrainKind::Barrel,
        pos: Vec2 { x: 400.0, y: 300.0 },
        radius: 20.0,
        hp: 1.0,
        shape: crate::sim::terrain::Shape::Circle,

        afloat: false,
    });
    w.rebuild_water();
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime: the barrel is the previous frame's spot

    w.terrains.clear();
    w.rebuild_water();
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert!(e.particles.len() > 0, "a blast threw nothing");
    assert!(
        e.particles.iter().all(|p| p.kind == Puff::Splash),
        "a blast threw a kind the reference does not"
    );
}

/// Water splashes and ice steams; neither returns frost, and a unit on no terrain gets none.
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
    // On no terrain, a cadence frame emits nothing.
    w.tick = 12;
    e.update(&w, &sounds);
    assert_eq!(e.particles.len(), 0, "a puff with no terrain");

    w.terrains.push(Terrain {
        kind: TerrainKind::Water,
        pos: Vec2 { x: 300.0, y: 300.0 },
        radius: 40.0,
        hp: 1.0,
        shape: crate::sim::terrain::Shape::Circle,

        afloat: false,
    });
    w.rebuild_water();
    w.tick = 12;
    e.update(&w, &sounds);
    assert!(
        e.particles.iter().any(|p| p.kind == Puff::Splash),
        "no splash in water"
    );

    // Ice steams, never frosts.
    e.particles.step(1.0);
    w.terrains[0].kind = TerrainKind::Ice;
    w.rebuild_water();
    w.tick = 12;
    e.update(&w, &sounds);
    assert!(
        e.particles.iter().all(|p| p.kind == Puff::Steam),
        "ice produced a kind other than steam"
    );
}
