//! Boar brain arms through the production `step` dispatch
//! (`c3e6031.pretty.js:22548-22716`): burn flee with trample, Charge gore and
//! toss numbers, the contact gate, Alert flank pivot and Advance without a
//! cohort.

use super::ROLE_FLANK;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

const DT: f32 = 1.0 / 60.0;

#[test]
fn a_burning_boar_flees_and_tramples() {
    let mut w = World::new(1280.0, 720.0, 5);
    let i = spawn(&mut w, "Boar", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Soldier", 1, 320.0, 300.0);
    w.units[i].burning = 1.0;
    w.units[i].vel = Vec2 { x: 150.0, y: 0.0 };
    let hp = w.units[e].hp;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].state, state::FLEE, "burn forces Flee");
    assert!(
        w.units[e].hp < hp,
        "the burning Boar trampled the body in front"
    );
}

#[test]
fn charge_gore_hits_a_contact_body_for_14_and_sets_cooldown() {
    let mut w = World::new(1280.0, 720.0, 7);
    let i = spawn(&mut w, "Boar", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 315.0, 300.0);
    w.units[i].state = state::CHARGE;
    w.units[i].cooldown = 0.0;
    let hp = w.units[e].hp;
    step(&mut w, i, Some(e), None, DT);
    assert!(
        (hp - w.units[e].hp - super::charge::GORE_DAMAGE).abs() < 1e-4,
        "gore deals exactly 14 unblocked, got {}",
        hp - w.units[e].hp
    );
    // Gore sets 0.75, then this tick's integrate counts one dt off it.
    assert!((w.units[i].cooldown - (0.75 - DT)).abs() < 1e-5);
}

#[test]
fn charge_gore_does_not_reach_past_the_contact_pad() {
    let mut w = World::new(1280.0, 720.0, 7);
    let i = spawn(&mut w, "Boar", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 500.0, 300.0);
    w.units[i].state = state::CHARGE;
    w.units[i].cooldown = 0.0;
    let hp = w.units[e].hp;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[e].hp, hp);
    assert_eq!(w.units[i].cooldown, 0.0, "no gore, no cooldown");
}

#[test]
fn the_gore_toss_is_380_up_and_110_speed() {
    // The toss roll is 30%, so search seeds for the toss arm, then read its
    // exact vz (380 * d * light) and horizontal speed (110 * d * light).
    for seed in 0..200u64 {
        let mut w = World::new(1280.0, 720.0, seed);
        let i = spawn(&mut w, "Boar", 0, 300.0, 300.0);
        let e = spawn(&mut w, "Rat", 1, 315.0, 300.0);
        w.units[i].state = state::CHARGE;
        w.units[i].cooldown = 0.0;
        step(&mut w, i, Some(e), None, DT);
        if w.units[e].vz > 0.0 {
            // The bundle numbers, written as literals: 380 up, 110 speed
            // (`c3e6031.pretty.js:22695`), so a wrong constant fails too.
            assert!((w.units[e].vz - 380.0).abs() < 1e-3, "vz {}", w.units[e].vz);
            let h = w.units[e].vel.x.hypot(w.units[e].vel.y);
            assert!((h - 110.0).abs() < 1e-3, "h = {h}");
            return;
        }
    }
    panic!("no seed tossed in 200 tries");
}

#[test]
fn a_flanking_boar_pivots_to_advance_in_alert() {
    let mut w = World::new(1280.0, 720.0, 9);
    w.join_cohort(0, 0);
    w.join_cohort(1, 1);
    let mut i = 0;
    for k in 0..3 {
        let b = spawn(&mut w, "Boar", 0, 100.0 + k as f32 * 10.0, 100.0);
        w.units[b].cohort = 0;
        if k == 0 {
            i = b;
        }
    }
    let e = spawn(&mut w, "Soldier", 1, 300.0, 100.0);
    w.units[e].cohort = 1;
    // A flank pivot needs the target's cohort to hold at least 3 members.
    w.join_cohort(1, 1);
    w.join_cohort(1, 1);
    w.units[i].boar.role = ROLE_FLANK;
    w.units[i].state = state::ALERT;
    w.units[i].state_time = 10.0;
    w.units[i].timer = 0.5;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].state, state::ADVANCE, "flank role pivots");
}

#[test]
fn advance_without_a_target_cohort_charges() {
    let mut w = World::new(1280.0, 720.0, 11);
    let i = spawn(&mut w, "Boar", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Soldier", 1, 400.0, 300.0);
    w.units[i].state = state::ADVANCE;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].state, state::CHARGE);
}

#[test]
fn a_main_role_boar_charges_in_alert() {
    let mut w = World::new(1280.0, 720.0, 9);
    let i = spawn(&mut w, "Boar", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Soldier", 1, 400.0, 300.0);
    w.units[i].boar.role = super::ROLE_MAIN;
    w.units[i].state = state::ALERT;
    w.units[i].state_time = 10.0;
    w.units[i].timer = 0.5;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].state, state::CHARGE);
}
