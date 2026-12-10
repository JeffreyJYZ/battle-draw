//! The Necromancer raises real corpses, once each, and owns what rises.

use super::*;
use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

pub fn battle() -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 5);
    b.started = true;
    b
}

pub fn add(b: &mut Battle, team: u8, brush: &str, x: f32, y: f32) -> usize {
    let i = b.world.units.len();
    b.world
        .units
        .push(mk_unit(i as u32, team, index_of(brush), Vec2 { x, y }));
    i
}

pub fn kill(b: &mut Battle, i: usize) {
    crate::sim::damage::apply(&mut b.world, i, 10_000.0, -1);
    assert!(!b.world.units[i].alive, "unit {i} survived the kill");
}

/// The setup kills count as blows; tests not about the gate drop them so the
/// role gate is open from the first tick.
pub fn quiet(b: &mut Battle) {
    b.world.records.last_blow = f32::NEG_INFINITY;
}

pub fn risen(b: &Battle) -> usize {
    let z = index_of("Zombie");
    b.world
        .units
        .iter()
        .filter(|u| u.alive && u.def == z)
        .count()
}

pub fn run(b: &mut Battle, ticks: usize) {
    for _ in 0..ticks {
        b.tick_force(1.0 / 60.0);
    }
}

/// A kill near a Necromancer: every corpse within the raise radius of the
/// nearest one rises, exactly once, and none outside it.
#[test]
fn a_kill_near_a_necromancer_raises_the_reference_number() {
    let mut b = battle();
    add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let target = add(&mut b, 0, "Soldier", 210.0, 300.0);
    let near_a = add(&mut b, 0, "Soldier", 240.0, 300.0);
    let near_b = add(&mut b, 0, "Soldier", 170.0, 300.0);
    let outside = add(&mut b, 0, "Soldier", 330.0, 300.0);
    for i in [target, near_a, near_b, outside] {
        kill(&mut b, i);
    }
    quiet(&mut b);
    // Past the 1.2 s wind-up.
    run(&mut b, 90);
    assert_eq!(risen(&b), 3, "the three bodies within 90 px should rise");
    // The one 120 px from the target is not raised by that wind-up.
    assert!(!b.world.units[outside].corpse.raised);
    // It then goes to the last corpse, which rises once.
    run(&mut b, 300);
    assert_eq!(risen(&b), 4, "the far corpse was never raised");
    run(&mut b, 300);
    assert_eq!(risen(&b), 4, "a corpse rose twice");
    assert!(b.world.units[target].corpse.raised);
}

/// Walk the Necromancer to the last corpse: it rises too, one more body.
#[test]
fn the_next_corpse_rises_when_the_necromancer_reaches_it() {
    let mut b = battle();
    let necro = add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let first = add(&mut b, 0, "Soldier", 210.0, 300.0);
    let last = add(&mut b, 0, "Soldier", 330.0, 300.0);
    kill(&mut b, first);
    kill(&mut b, last);
    quiet(&mut b);
    run(&mut b, 90);
    assert_eq!(risen(&b), 1);
    // The last corpse is 130 px away, so it hops to it and raises it.
    run(&mut b, 180);
    assert_eq!(risen(&b), 2);
    assert!(b.world.units[necro].pos.x > 300.0);
}

/// What rises belongs to the Necromancer's team and carries the corpse's
/// size, never the full brush size.
#[test]
fn the_risen_body_is_owned_by_the_necromancer() {
    let mut b = battle();
    add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let victim = add(&mut b, 1, "Giant", 210.0, 300.0);
    b.world.units[victim].radius = 20.0;
    kill(&mut b, victim);
    quiet(&mut b);
    run(&mut b, 90);
    let z = index_of("Zombie");
    let body = b
        .world
        .units
        .iter()
        .find(|u| u.alive && u.def == z)
        .expect("nothing rose");
    assert_eq!(body.team, 0, "risen body took the corpse's team");
    assert_eq!(body.radius, 20.0);
    let area = (20.0 / crate::sim::defs::UNIT_DEFS[z].radius).det_powi(2);
    assert!((body.max_hp - crate::sim::defs::UNIT_DEFS[z].hp * area).abs() < 1e-3);
}

/// A corpse another Necromancer is winding up over is skipped, the extracted
/// `H(..., 2k)` reservation.
#[test]
fn a_corpse_reserved_by_another_necromancer_is_skipped() {
    let mut w = crate::sim::world::World::new(1280.0, 720.0, 3);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Necromancer"),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        0,
        index_of("Necromancer"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let c = index_of("Soldier");
    w.units.push(mk_unit(2, 0, c, Vec2 { x: 240.0, y: 300.0 }));
    w.units[2].alive = false;
    w.units[2].hp = 0.0;
    // The first Necromancer claims it.
    w.units[0].sub_state = RAISING;
    w.units[0].aim = Vec2 {
        x: 2.0,
        y: w.units[2].hit_at,
    };
    assert!(reserved_by_other(&w, 1, 2));
    assert!(!reserved_by_other(&w, 0, 2));
}

/// The raise shocks the morale of nearby non-undead bodies.
#[test]
fn the_raise_shocks_morale() {
    let mut b = battle();
    add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let near = add(&mut b, 0, "Cheetah", 250.0, 300.0);
    let victim = add(&mut b, 0, "Soldier", 210.0, 300.0);
    kill(&mut b, victim);
    quiet(&mut b);
    let before = b.world.units[near].morale;
    run(&mut b, 90);
    assert!(risen(&b) >= 1);
    assert!(b.world.units[near].morale < before, "no morale shock");
}

/// A raised body publishes the extracted skeleton bit (`c3e6031.pretty.js:18439`)
/// on the snapshot's motion row, so the renderer can draw a rib cage.
#[test]
fn a_raised_unit_reports_the_skeleton_flag() {
    let mut b = battle();
    add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let victim = add(&mut b, 0, "Soldier", 210.0, 300.0);
    kill(&mut b, victim);
    quiet(&mut b);
    run(&mut b, 90);
    let z = index_of("Zombie");
    let body = b
        .world
        .units
        .iter()
        .find(|u| u.alive && u.def == z)
        .expect("nothing rose");
    assert!(body.skeleton, "a raised body carries no skeleton flag");
    let mut s = crate::sim::snapshot::Snapshot::default();
    s.rebuild(&b.world);
    assert!(
        s.motion.iter().any(|m| m.skeleton),
        "the flag never reached the motion row"
    );
}
