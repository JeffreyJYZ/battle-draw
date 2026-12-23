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

fn sizes_named(w: &World, name: &str) -> Vec<f32> {
    (0..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some(name))
        .filter_map(|s| w.sounds.size(s))
        .collect()
}

/// `c3:5080`: the Grenadier's grenade launch emits `Throw` at magnitude 1,
/// not the generic rifle `Launch` every other gun uses (`c3:11496`).
#[test]
fn a_grenadier_launch_queues_throw_at_size_one() {
    let (mut w, i, t) = world_with("Grenadier");
    w.units[i].cooldown = 0.0;
    w.units[t].pos.x = 260.0;
    crate::sim::attack::attack(&mut w, i, Some(t));
    let thrown = sizes_named(&w, "Throw");
    assert_eq!(thrown.len(), 1, "expected one Throw, got {thrown:?}");
    assert!((thrown[0] - 1.0).abs() < 1e-6, "Throw size {}", thrown[0]);
    assert!(
        sizes_named(&w, "Launch").is_empty(),
        "the Grenadier still queued Launch"
    );
}

/// The control: a gun that is not a Grenadier keeps its one `Shot` at size 1.
#[test]
fn a_soldier_launch_stays_shot_not_throw() {
    let (mut w, i, t) = world_with("Soldier");
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().expect("block");
    fire(&mut w, i, t, &p, 1.0);
    let shot = sizes_named(&w, "Shot");
    assert_eq!(shot.len(), 1, "expected one Shot, got {shot:?}");
    assert!((shot[0] - 1.0).abs() < 1e-6, "Shot size {}", shot[0]);
    assert!(sizes_named(&w, "Throw").is_empty(), "Soldier queued Throw");
}

/// `c3:22396`: the Archer's arrow carries `0.35 * w` of arc; a flat shot carries
/// none.
#[test]
fn an_arrow_carries_its_arc_and_a_rifle_round_none() {
    let (mut w, i, t) = world_with("Archer");
    let d = (w.units[t].pos.x - w.units[i].pos.x).hypot(w.units[t].pos.y - w.units[i].pos.y);
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().expect("block");
    fire(&mut w, i, t, &p, 1.0);
    let arrow = *w.projectiles.last().expect("no arrow");
    assert!(
        (arrow.apex - 0.35 * d).abs() < 1e-5,
        "apex {} want {}",
        arrow.apex,
        0.35 * d
    );

    let (mut w, i, t) = world_with("Soldier");
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().expect("block");
    fire(&mut w, i, t, &p, 1.0);
    assert_eq!(w.projectiles.last().unwrap().apex, 0.0, "a bullet arced");
}
