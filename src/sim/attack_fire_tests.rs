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
