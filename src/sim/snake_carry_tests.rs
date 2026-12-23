//! The Snake carry hook (`c3e6031.pretty.js:20982-21036`) through
//! `snake::carry`: trail tracking, pull-in timing, swallow and releases.

use super::SUB_CONSTRICT;
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn armed(seed: u64) -> (World, usize, usize) {
    let mut w = World::new(2000.0, 2000.0, seed);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Snake"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 130.0, y: 100.0 },
    ));
    w.time = 10.0;
    w.units[0].sub_state = SUB_CONSTRICT;
    w.units[0].snake.link = 1;
    w.units[0].snake.link_gen = w.units[1].generation;
    w.units[0].snake.link_at = 10.0;
    w.units[0].snake.aim_y = 6.0;
    w.snakes
        .of(0, 0)
        .lay_out(100.0, 100.0, 0.0, 70.0, 7.0, 20.0);
    (w, 0, 1)
}

#[test]
fn carry_tracks_the_trail_every_tick() {
    let (mut w, i, _) = armed(1);
    w.units[i].sub_state = 0;
    let before = w.snakes.peek(0, i).unwrap().count;
    w.units[i].pos.x = 106.0;
    super::carry(&mut w, i);
    assert!(w.snakes.peek(0, i).unwrap().count > before, "6 px pushed");
}

#[test]
fn carry_pulls_the_victim_in_and_stuns_it() {
    let (mut w, i, e) = armed(1);
    w.time = 10.4; // n = 0.5
    super::carry(&mut w, i);
    assert!(
        (w.units[e].radius - 6.0 * 0.7).abs() < 1e-5,
        "aimY * (1 - 0.6n)"
    );
    assert!((w.units[e].pos.x - (100.0 + (5.5 + w.units[e].radius) * 0.7)).abs() < 1e-4);
    assert!(
        (w.units[e].pos.y - 101.0).abs() < 1e-5,
        "1 px below the head"
    );
    assert_eq!(w.units[e].z, 7.0);
    assert_eq!(w.units[e].vel, Vec2 { x: 0.0, y: 0.0 });
    assert!((w.units[e].stun - 0.3).abs() < 1e-6);
    assert_eq!(w.units[i].sub_state, SUB_CONSTRICT, "not done yet");
}

#[test]
fn carry_swallows_at_the_end() {
    let (mut w, i, e) = armed(1);
    w.time = 11.0; // n = 1
    w.units[e].max_hp = 30.0;
    w.units[e].hp = 5.0;
    let max_hp = w.units[i].max_hp;
    let hp = w.units[i].hp;
    let length = w.snakes.peek(0, i).unwrap().length;
    super::carry(&mut w, i);
    assert_eq!(w.units[i].sub_state, 0);
    assert!((w.units[i].max_hp - (max_hp + 15.0)).abs() < 1e-4);
    assert!((w.units[i].hp - (hp + 15.0)).abs() < 1e-4);
    assert!((w.snakes.peek(0, i).unwrap().length - (length + 12.0 + 0.15 * 30.0)).abs() < 1e-4);
    assert!(
        w.snakes
            .peek(0, i)
            .unwrap()
            .meal_at
            .iter()
            .any(|t| *t > 0.0)
    );
    assert!(w.units[e].corpse.eaten);
    assert!(w.units[e].hp <= 0.0);
    assert!(!w.units[e].hurled);
}

#[test]
fn carry_leaves_a_dead_link_unreleased() {
    let (mut w, i, e) = armed(1);
    w.units[e].alive = false;
    w.units[e].hurled = true;
    w.units[e].radius = 2.0;
    super::carry(&mut w, i);
    assert_eq!(w.units[i].sub_state, 0);
    assert!(w.units[e].hurled, "a dead link is never released");
    assert_eq!(w.units[e].radius, 2.0);
}

#[test]
fn carry_releases_when_the_attacker_is_hurled() {
    let (mut w, i, e) = armed(1);
    w.units[i].hurled = true;
    w.units[e].hurled = true;
    super::carry(&mut w, i);
    assert_eq!(w.units[i].sub_state, 0);
    assert!(!w.units[e].hurled);
}

#[test]
fn carry_with_no_constrict_only_tracks() {
    let (mut w, i, e) = armed(1);
    w.units[i].sub_state = 0;
    w.units[e].radius = 3.0;
    super::carry(&mut w, i);
    assert_eq!(w.units[e].radius, 3.0);
    assert_eq!(w.units[i].sub_state, 0);
}

#[test]
fn carry_ignores_another_brush() {
    let mut w = World::new(500.0, 500.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Rat"), Vec2 { x: 100.0, y: 100.0 }));
    super::carry(&mut w, 0);
    assert!(w.snakes.peek(0, 0).is_none());
}
