//! The Alligator's jaw hold and release through the production carry hook
//! (`c3e6031.pretty.js:2186-2217`).

use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn pair(seed: u64) -> (World, usize, usize) {
    let mut w = World::new(1280.0, 720.0, seed);
    let g = mk_unit(0, 0, index_of("Alligator"), Vec2 { x: 300.0, y: 300.0 });
    let r = mk_unit(1, 1, index_of("Rat"), Vec2 { x: 320.0, y: 300.0 });
    w.units.push(g);
    w.units.push(r);
    (w, 0, 1)
}

#[test]
fn a_held_victim_sits_at_the_snout_with_inherited_motion() {
    let (mut w, g, r) = pair(1);
    w.units[g].vel = Vec2 { x: 12.0, y: -3.0 };
    w.units[r].anim.fx.spin = 5.0;
    let hp = w.units[r].hp;
    let generation = w.units[r].generation;
    let a = &mut w.units[g].alligator;
    a.jaws = r as i32 + 1;
    a.jaws_gen = generation;
    a.jaws_until = 100.0;
    super::carry(&mut w, g);
    let v = &w.units[r];
    assert!(
        (v.pos.x - (300.0 + 15.0 * 1.15)).abs() < 1e-4,
        "x {}",
        v.pos.x
    );
    assert!((v.pos.y - 301.0).abs() < 1e-4);
    assert_eq!(v.vel.x, 12.0);
    assert_eq!(v.vel.y, -3.0);
    assert!((v.z - 4.5).abs() < 1e-4, "z is 0.3 * radius");
    assert_eq!(v.vz, 0.0);
    assert_eq!(v.anim.fx.spin, 0.0);
    assert!(v.stun >= 0.3);
    assert!((hp - v.hp - 40.0 / 60.0).abs() < 1e-5, "maul {}", hp - v.hp);
}

#[test]
fn an_expired_hold_tosses_sideways_from_the_heading() {
    let (mut w, g, r) = pair(2);
    let mut probe = w.rng.clone();
    let n = if probe.next_f32() < 0.5 { 1.0 } else { -1.0 };
    w.units[r].z = 0.0;
    w.units[r].hurled = true;
    let generation = w.units[r].generation;
    let a = &mut w.units[g].alligator;
    a.jaws = r as i32 + 1;
    a.jaws_gen = generation;
    a.jaws_until = 0.0;
    w.time = 1.0;
    super::carry(&mut w, g);
    let v = &w.units[r];
    assert_eq!(w.units[g].alligator.jaws, 0);
    assert!(!v.hurled);
    assert_eq!(v.vel.x, 0.0, "facing 0 has no x toss");
    assert!((v.vel.y - 70.0 * n).abs() < 1e-4, "vy {}", v.vel.y);
    assert!(v.z >= 1.0, "toss lifts to at least 1");
}

#[test]
fn a_dead_victim_releases_without_a_toss() {
    let (mut w, g, r) = pair(3);
    w.units[r].alive = false;
    w.units[r].hurled = true;
    w.units[r].vel = Vec2 { x: 4.0, y: 5.0 };
    let generation = w.units[r].generation;
    let a = &mut w.units[g].alligator;
    a.jaws = r as i32 + 1;
    a.jaws_gen = generation;
    a.jaws_until = 100.0;
    super::carry(&mut w, g);
    assert_eq!(w.units[g].alligator.jaws, 0);
    assert!(w.units[r].hurled, "an unresolved body keeps its flag");
    assert_eq!(w.units[r].vel.x, 4.0);
    assert_eq!(w.units[r].vel.y, 5.0);
}

#[test]
fn a_zero_hp_but_still_alive_victim_is_released_and_tossed() {
    let (mut w, g, r) = pair(4);
    w.units[r].hp = 0.0;
    w.units[r].hurled = true;
    let generation = w.units[r].generation;
    let a = &mut w.units[g].alligator;
    a.jaws = r as i32 + 1;
    a.jaws_gen = generation;
    a.jaws_until = 100.0;
    super::carry(&mut w, g);
    assert_eq!(w.units[g].alligator.jaws, 0);
    assert!(!w.units[r].hurled);
    assert!(w.units[r].vel.y.abs() > 0.0, "tossed");
}

#[test]
fn a_mismatched_generation_clears_the_jaws_only() {
    let (mut w, g, r) = pair(5);
    w.units[r].hurled = true;
    let a = &mut w.units[g].alligator;
    a.jaws = r as i32 + 1;
    a.jaws_gen = 99;
    a.jaws_until = 100.0;
    super::carry(&mut w, g);
    assert_eq!(w.units[g].alligator.jaws, 0);
    assert!(w.units[r].hurled, "no resolved victim, no toss");
}
