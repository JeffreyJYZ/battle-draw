//! Production-path tests for the Cheetah hooks: carry landing and whiff,
//! `onDamaged`, dynamic `holdsNerve` and the undead bite
//! (`c3e6031.pretty.js:23334-23356`, `:23438-23440`).

use super::*;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world() -> World {
    World::new(800.0, 800.0, 3)
}

fn push(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let i = w.units.len();
    w.units
        .push(mk_unit(i as u32, team, index_of(name), Vec2 { x, y }));
    i
}

fn leap_at(w: &mut World, c: usize, t: Option<usize>) {
    w.units[c].cheetah.sub_state = SUB_LEAP;
    w.units[c].cheetah.leaping = true;
    w.units[c].cheetah.timer = w.time;
    match t {
        Some(t) => {
            w.units[c].cheetah.last_victim = t as i32;
            w.units[c].cheetah.aim_x = w.units[t].generation;
        }
        None => w.units[c].cheetah.last_victim = -1,
    }
}

#[test]
fn a_landing_leap_mauls_a_victim_in_reach() {
    let mut w = world();
    let c = push(&mut w, "Cheetah", 0, 100.0, 100.0);
    let t = push(&mut w, "Zombie", 1, 120.0, 100.0);
    leap_at(&mut w, c, Some(t));
    let hp = w.units[t].hp;
    carry(&mut w, c);
    assert!(!w.units[c].cheetah.leaping);
    assert!((hp - w.units[t].hp - 25.0).abs() < 1e-4, "leap maul is 25");
    assert_eq!(w.units[c].cheetah.sub_state, SUB_BITE);
    assert_eq!(w.units[c].state, state::ENGAGE);
}

#[test]
fn a_landing_leap_that_misses_keeps_thirty_percent_and_cools_down() {
    let mut w = world();
    let c = push(&mut w, "Cheetah", 0, 100.0, 100.0);
    w.units[c].vel = Vec2 { x: 100.0, y: 0.0 };
    leap_at(&mut w, c, None);
    carry(&mut w, c);
    assert!((w.units[c].vel.x - 30.0).abs() < 1e-5);
    assert_eq!(w.units[c].cheetah.sub_state, SUB_COOLDOWN);
    assert!((w.units[c].cheetah.timer - (w.time + 2.5)).abs() < 1e-5);
    assert_eq!(w.units[c].cheetah.last_victim, -1);
    assert_eq!(w.units[c].state, state::IDLE);
}

#[test]
fn on_damaged_aborts_only_a_heavy_blow_on_the_bite() {
    let mut w = world();
    let c = push(&mut w, "Cheetah", 0, 100.0, 100.0);
    let max = w.units[c].max_hp;
    w.units[c].cheetah.sub_state = SUB_BITE;
    on_damaged(&mut w, c, max * 0.29);
    assert_eq!(
        w.units[c].cheetah.sub_state, SUB_BITE,
        "a light blow aborted"
    );
    on_damaged(&mut w, c, max * 0.3);
    assert_eq!(w.units[c].cheetah.sub_state, SUB_COOLDOWN);
    assert!((w.units[c].cheetah.timer - (w.time + 2.5)).abs() < 1e-5);
    assert_eq!(w.units[c].state, state::IDLE);
    // Out of the bite, even a lethal blow does not run the hook.
    w.units[c].cheetah.sub_state = SUB_CHARGE;
    on_damaged(&mut w, c, max);
    assert_eq!(w.units[c].cheetah.sub_state, SUB_CHARGE);
}

#[test]
fn holds_nerve_only_in_the_pounce_bite_and_leap() {
    let mut w = world();
    let c = push(&mut w, "Cheetah", 0, 100.0, 100.0);
    for s in [SUB_CHARGE, SUB_BITE, SUB_LEAP] {
        w.units[c].cheetah.sub_state = s;
        assert!(holds_nerve(&w.units[c]), "sub-state {s} lost its nerve");
    }
    for s in [SUB_NONE, SUB_COOLDOWN] {
        w.units[c].cheetah.sub_state = s;
        assert!(!holds_nerve(&w.units[c]), "sub-state {s} held its nerve");
    }
}

#[test]
fn the_undead_bite_spreads_infection_but_the_cheetah_does_not() {
    let mut w = world();
    let z = push(&mut w, "Zombie", 1, 100.0, 100.0);
    let s = push(&mut w, "Soldier", 0, 110.0, 100.0);
    undead_drain(&mut w, z, s, 2.0);
    assert!(w.units[s].infection > 0.0, "an undead bite did not infect");

    let c = push(&mut w, "Cheetah", 1, 120.0, 100.0);
    let other = push(&mut w, "Soldier", 0, 130.0, 100.0);
    undead_drain(&mut w, c, other, 2.0);
    assert_eq!(w.units[other].infection, 0.0, "a Cheetah is not undead");
}
