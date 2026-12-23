//! Unit-level checks on the hill body itself, beside the play-through tests in
//! `battle_tests_hill.rs`.

use super::*;
use crate::sim::defs::{HILL_BURN_TIME, HILL_FLAMMABILITY, HILL_HP, HILL_RADIUS, UNIT_DEFS};
use crate::sim::world::World;
use crate::types::Vec2;

fn world() -> World {
    World::new(1280.0, 720.0, 3)
}

#[test]
fn the_hill_definition_is_the_extracted_block() {
    // `module527.txt:399-424`: radius `G = 7`, `maxHp z = 150`, `mass 1e3`,
    // `flammability 0.35`, `burnTime 8`, `prop: true`, `unpaintable`.
    let d = &UNIT_DEFS[hill_def()];
    assert_eq!(d.name, "AntHill");
    assert!((d.radius - HILL_RADIUS).abs() < 1e-5);
    assert!((d.hp - HILL_HP).abs() < 1e-5);
    assert!((d.flammability - HILL_FLAMMABILITY).abs() < 1e-5);
    assert!((d.burn_time - HILL_BURN_TIME).abs() < 1e-5);
    assert_eq!(d.mass, Some(1000.0));
    // A prop carries no weapon, no sight and no flock block.
    assert!(d.damage_per_hit.is_none());
    assert!(d.attack_range.is_none());
    assert_eq!(d.sight_range, 0.0);
    assert!(d.flock.is_none());
    assert_eq!(d.brush_spacing, 40.0);
}

#[test]
fn the_hill_body_is_a_prop_of_its_own_kind() {
    let mut w = world();
    let i = spawn_hill(&mut w, Vec2 { x: 100.0, y: 100.0 }, 0, 1);
    let u = &w.units[i];
    assert!(is_hill(u));
    assert!(u.is_prop());
    assert_eq!(u.colony, 1, "the extracted `u.colony[r] = e + 1`");
    // `init` (`module527.txt:433-437`): `aimX = 0`, `aimY = 1`.
    assert_eq!(u.aim.x, 0.0);
    assert_eq!(u.aim.y, 1.0);
    // A prop never scans for a target, so the perception pass skips it.
    assert_eq!(u.next_think, u64::MAX);
}

#[test]
fn a_hill_is_not_an_ant() {
    assert!(!super::super::colony_hill::is_ant(hill_def()));
    let mut w = world();
    let i = spawn_hill(&mut w, Vec2 { x: 0.0, y: 0.0 }, 0, 1);
    let c = super::super::colony::Colony::new(0, Vec2 { x: 0.0, y: 0.0 });
    assert!(
        !super::super::colony::owns(&w.units[i], &c),
        "a hill body must never be counted as one of its own ants (`c3e6031:6740`)"
    );
}

#[test]
fn death_releases_the_reserve_and_the_ants() {
    let mut w = world();
    let i = spawn_hill(&mut w, Vec2 { x: 200.0, y: 200.0 }, 0, 1);
    let mut c = super::super::colony::Colony::new(0, Vec2 { x: 200.0, y: 200.0 });
    c.hill_unit = Some(i);
    c.workers = 5;
    c.soldiers = 2;
    c.food = 9.0;
    c.eggs = 4;
    // One ant of the colony in the field, one claimed corpse.
    let mut ant =
        crate::sim::world::mk_unit(9, 0, crate::sim::defs::index_of("Ant"), Vec2::default());
    ant.colony = 1;
    let ai = w.units.len();
    w.units.push(ant);
    let mut body = crate::sim::world::mk_unit(
        10,
        1,
        crate::sim::defs::index_of("Soldier"),
        Vec2::default(),
    );
    body.alive = false;
    body.corpse.claimed_by = 1;
    let bi = w.units.len();
    w.units.push(body);

    die(&mut w, &mut c);
    // `:4561`: the reserve empties and the colony is marked dead.
    assert!(!c.alive);
    assert_eq!((c.workers, c.soldiers, c.eggs), (0, 0, 0));
    assert_eq!(c.food, 0.0);
    // `:4552-4553`: ants lose their owner. `:4554-4560`: claims are dropped.
    assert_eq!(w.units[ai].colony, 0);
    assert_eq!(w.units[bi].corpse.claimed_by, 0);
    // A second call is a no-op, not a second wipe.
    c.food = 4.0;
    die(&mut w, &mut c);
    assert_eq!(c.food, 4.0);
}

#[test]
fn the_hill_grows_only_from_dug_and_never_shrinks() {
    let mut w = world();
    let i = spawn_hill(&mut w, Vec2 { x: 100.0, y: 100.0 }, 0, 1);
    let mut c = super::super::colony::Colony::new(0, Vec2 { x: 100.0, y: 100.0 });
    c.hill_unit = Some(i);
    c.workers = 40;
    // `d = sqrt(0 / 16) = 0`, so `min(h, d) = 0`: ants alone never grow it
    // (`c3e6031.pretty.js:4568-4570`).
    grow(&mut w, i, &c);
    assert_eq!(w.units[i].aim.x, 0.0, "grew with no excavation");
    // `h = min(3, 40 / 8) = 3`, `dug 64 -> d = 2`: size 2, entrances 3.
    c.dug = 64.0;
    grow(&mut w, i, &c);
    assert_eq!((w.units[i].aim.x, w.units[i].aim.y), (2.0, 3.0));
    // `dug 256 -> d = 4`, capped by `h = 3`: the full mound.
    c.dug = 256.0;
    grow(&mut w, i, &c);
    assert_eq!(
        (w.units[i].aim.x, w.units[i].aim.y),
        (MAX_SIZE, MAX_ENTRANCES)
    );
    // Fewer ants lower `h` but never the stored size.
    c.workers = 0;
    c.dug = 0.0;
    grow(&mut w, i, &c);
    assert_eq!(w.units[i].aim.x, MAX_SIZE, "the mound shrank");
}

#[test]
fn the_hp_watch_arms_the_alarm_only_past_half_a_point() {
    let mut c = super::super::colony::Colony::new(0, Vec2 { x: 0.0, y: 0.0 });
    c.watch_hill_hp(HILL_HP, 10.0);
    assert_eq!(c.alarm_until, 0.0, "no damage, no alarm");
    c.watch_hill_hp(HILL_HP - 0.4, 10.0);
    assert_eq!(c.alarm_until, 0.0, "a scratch under 0.5 must not arm it");
    c.watch_hill_hp(HILL_HP - 1.0, 10.0);
    assert_eq!(c.alarm_until, 10.0 + ALARM_ON_DAMAGE);
}
