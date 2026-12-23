//! The Alligator's brain arms and bite through the production `step` dispatch
//! (`c3e6031.pretty.js:2219-2359`): herd Charge, the jaw grab, the victim lock
//! and a non-Alligator control.

use super::{JAWS_LOCK, SUB_CHARGE};
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

/// Drive one brain tick with the reaction pause out of the way.
fn tick(w: &mut World, i: usize, e: usize) {
    w.units[i].react = 0.0;
    w.units[i].react_time = 0.0;
    w.units[i].react_target = Some(e);
    w.units[i].target = Some(e);
    w.units[i].conceal.target_gen = w.units[e].generation;
    step(w, i, Some(e), None, DT);
}

#[test]
fn a_close_target_charges_and_recruits_its_herd() {
    let mut w = World::new(1280.0, 720.0, 7);
    let g = spawn(&mut w, "Alligator", 0, 300.0, 300.0);
    let ally = spawn(&mut w, "Alligator", 0, 320.0, 300.0);
    let s = spawn(&mut w, "Soldier", 1, 450.0, 300.0);
    let before = w.sounds.written();
    tick(&mut w, g, s);
    assert_eq!(w.units[g].state, state::CHARGE);
    assert_eq!(w.units[g].sub_state, SUB_CHARGE);
    assert_eq!(w.units[g].timer, w.time + 6.0);
    assert_eq!(w.sounds.written(), before + 1, "one Charge at entry");
    assert_eq!(
        w.units[ally].sub_state, JAWS_LOCK,
        "herd follows the charge"
    );
    assert_eq!(w.units[ally].timer, w.time + 6.0);
}

#[test]
fn a_contact_bite_grabs_a_light_body_on_the_thirty_percent_roll() {
    for seed in 0..200u64 {
        let mut w = World::new(1280.0, 720.0, seed);
        let g = spawn(&mut w, "Alligator", 0, 300.0, 300.0);
        let z = spawn(&mut w, "Zombie", 1, 315.0, 300.0);
        let hp = w.units[z].hp;
        tick(&mut w, g, z);
        if w.units[g].alligator.jaws == 0 {
            continue;
        }
        assert_eq!(w.units[g].alligator.jaws, z as i32 + 1);
        assert_eq!(w.units[g].alligator.jaws_gen, w.units[z].generation);
        assert_eq!(w.units[g].alligator.jaws_until, w.time + 2.2);
        assert!(w.units[z].hurled, "the grabbed body is marked hurled");
        assert!((w.units[g].cooldown - (2.2 - DT)).abs() < 1e-5);
        let lost = hp - w.units[z].hp;
        assert!((66.0..=78.0).contains(&lost), "bite {lost} outside 72+-6");
        return;
    }
    panic!("no seed grabbed a light body in 200 tries");
}

#[test]
fn the_lock_rechecks_the_victim_generation() {
    let mut w = World::new(1280.0, 720.0, 9);
    let g = spawn(&mut w, "Alligator", 0, 300.0, 300.0);
    let v = spawn(&mut w, "Zombie", 1, 330.0, 300.0);
    let other = spawn(&mut w, "Soldier", 1, 360.0, 300.0);
    w.units[g].alligator.last_victim = v as i32;
    w.units[g].alligator.aim_gen = w.units[v].generation;
    w.units[g].sub_state = JAWS_LOCK;
    w.units[g].target = Some(other);
    w.units[g].conceal.target_gen = w.units[other].generation;
    w.units[g].react = 0.0;
    w.units[g].react_time = 0.0;
    step(&mut w, g, Some(other), None, DT);
    assert_eq!(
        w.units[g].target,
        Some(v),
        "the lock re-points at its victim"
    );
    w.units[v].alive = false;
    w.units[g].sub_state = JAWS_LOCK;
    w.units[g].target = Some(other);
    w.units[g].conceal.target_gen = w.units[other].generation;
    step(&mut w, g, Some(other), None, DT);
    assert_ne!(
        w.units[g].sub_state, JAWS_LOCK,
        "a lost victim drops the lock"
    );
}

#[test]
fn a_non_alligator_keeps_the_generic_machine() {
    let mut w = World::new(1280.0, 720.0, 11);
    let s = spawn(&mut w, "Soldier", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Alligator", 1, 345.0, 300.0);
    tick(&mut w, s, e);
    assert_eq!(w.units[s].sub_state, 0, "the Soldier never locks a jaw");
    assert_eq!(w.units[s].alligator.jaws, 0);
    assert_eq!(w.units[s].state, state::ENGAGE);
}
