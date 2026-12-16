//! The shot's own sound: every projectile emits `Shot`, and a flame weapon
//! emits its `Flame` breath beside it (`c3e6031.pretty.js:11496`, `:4868`).

use super::fire;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// A world with `shooter` facing a target 60 px to its right.
fn world_with(shooter: &str) -> (World, usize, usize) {
    let mut w = World::new(500.0, 500.0, 1);
    let a = mk_unit(0, 0, index_of(shooter), Vec2 { x: 100.0, y: 100.0 });
    let b = mk_unit(1, 1, index_of("Soldier"), Vec2 { x: 160.0, y: 100.0 });
    w.units.push(a);
    w.units.push(b);
    (w, 0, 1)
}

fn fired_names(w: &World, start: u64) -> Vec<String> {
    (start..w.sounds.written())
        .filter_map(|s| w.sounds.kind_name(s))
        .collect()
}

#[test]
fn a_flame_shot_queues_shot_and_flame() {
    let (mut w, i, t) = world_with("Flamethrower");
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().expect("block");
    let start = w.sounds.written();
    fire(&mut w, i, t, &p, 1.0);
    let names = fired_names(&w, start);
    assert!(names.iter().any(|n| n == "Shot"), "{names:?}");
    assert!(names.iter().any(|n| n == "Flame"), "{names:?}");
}

/// The Sniper's extracted `aimTolerance 0.08` (`c3:20455`) holds fire until
/// the body points within about 4.6 degrees of the aim. The old block had no
/// key, so `aim_tolerance()` was infinity and this shot fired immediately.
#[test]
fn a_sniper_outside_its_aim_tolerance_holds_fire() {
    let (mut w, i, t) = world_with("Sniper");
    w.units[t].pos.y = 130.0; // aim is pi/2, the body still faces 0
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().expect("block");
    let before = w.stats.shots;
    fire(&mut w, i, t, &p, 3.0);
    assert_eq!(w.stats.shots, before, "a Sniper fired while facing away");
    assert!(w.projectiles.is_empty(), "a held shot still spawned");
}

#[test]
fn an_ordinary_shot_never_queues_flame() {
    let (mut w, i, t) = world_with("Sniper");
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().expect("block");
    let start = w.sounds.written();
    fire(&mut w, i, t, &p, 1.0);
    let names = fired_names(&w, start);
    assert!(names.iter().any(|n| n == "Shot"), "{names:?}");
    assert!(names.iter().all(|n| n != "Flame"), "{names:?}");
}
