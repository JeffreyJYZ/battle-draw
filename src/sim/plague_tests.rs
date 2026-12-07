//! Plague: the extracted `d = n(489)` module and the damage branch it gates.
//!
//! Every assertion names the bundle line it pins, so a later change that
//! "simplifies" one of these numbers fails here rather than in the harness.

use super::*;
use crate::types::Vec2;

fn world() -> World {
    World::new(1280.0, 720.0, 11)
}

fn add(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let def = super::super::defs::index_of(name);
    let u = super::super::world::mk_unit(w.units.len() as u32, team, def, Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

#[test]
fn the_damage_multiplier_is_seven_tenths_not_a_buff() {
    // `d.c` = `y = 0.7` (`c3e6031.pretty.js:12452`).
    assert_eq!(DAMAGE_MULT, 0.7);
    // The invented `ATTACKER_BUFF = 1.2` must not exist anywhere in the sim.
    let src = include_str!("damage.rs");
    assert!(
        !src.contains("ATTACKER_BUFF"),
        "the invented attacker buff came back"
    );
}

#[test]
fn the_extracted_constants_match_their_bundle_lines() {
    // `d = 4` onset, `f = 24` duration, `m = 0.3` jitter (`:12456-12458`).
    assert_eq!(ONSET, 4.0);
    assert_eq!(DURATION, 24.0);
    assert_eq!(DURATION_JITTER, 0.3);
    // `w = 2` hp/s, `x = 0.05` morale/s (`:12449-12450`).
    assert_eq!(HP_DRAIN, 2.0);
    assert_eq!(MORALE_DRAIN, 0.05);
    // `k = 0.25` past onset, `k * A` with `A = 0.5` before it (`:12444`).
    assert_eq!(SPREAD_PAST_ONSET, 0.25);
    assert_eq!(SPREAD_BEFORE, 0.125);
    assert_eq!(SPREAD_RADIUS, 3.0);
}

#[test]
fn onset_needs_both_a_live_timer_and_four_seconds() {
    let mut w = world();
    let i = add(&mut w, "Soldier", 0, 100.0, 100.0);
    assert!(!past_onset(&w, i), "healthy is not a carrier");
    assert!(infect(&mut w, i));
    assert!(w.units[i].plague > 0.0);
    // Before 4 s the carrier is not yet bitten.
    w.time = 3.9;
    assert!(!past_onset(&w, i));
    w.time = ONSET;
    assert!(past_onset(&w, i), "onset is inclusive at 4 s (`:12501`)");
}

#[test]
fn infection_length_lands_inside_the_extracted_band() {
    // `4 + 24 * rng.range(0.7, 1.3)` bounds the length to [20.8, 35.2].
    let mut w = world();
    let i = add(&mut w, "Soldier", 0, 100.0, 100.0);
    assert!(infect(&mut w, i));
    let len = w.units[i].plague;
    assert!((20.8..=35.2).contains(&len), "length {len}");
}

#[test]
fn a_carrier_past_onset_takes_thirty_percent_less_damage_output() {
    use super::super::damage;
    let mut w = world();
    let atk = add(&mut w, "Soldier", 0, 100.0, 100.0);
    let tgt = add(&mut w, "Giant", 1, 500.0, 500.0);

    // Clean attacker: full damage.
    let full = w.units[tgt].hp;
    damage::apply(&mut w, tgt, 10.0, atk as i32);
    let clean = full - w.units[tgt].hp;

    // Plague the attacker and let the onset pass.
    assert!(infect(&mut w, atk));
    w.time = ONSET + 0.1;
    let before = w.units[tgt].hp;
    damage::apply(&mut w, tgt, 10.0, atk as i32);
    let plagued = before - w.units[tgt].hp;

    assert!(
        (plagued - clean * DAMAGE_MULT).abs() < 0.01,
        "plagued {plagued} vs clean {clean} x {DAMAGE_MULT}"
    );
}

#[test]
fn a_health_attacker_gets_no_multiplier_at_all() {
    use super::super::damage;
    let mut w = world();
    let atk = add(&mut w, "Soldier", 0, 100.0, 100.0);
    let tgt = add(&mut w, "Giant", 1, 500.0, 500.0);
    let before = w.units[tgt].hp;
    damage::apply(&mut w, tgt, 10.0, atk as i32);
    let dealt = before - w.units[tgt].hp;
    assert!(
        (dealt - 10.0).abs() < 0.01,
        "a healthy attacker deals base damage, got {dealt}"
    );
}

#[test]
fn the_undead_carrier_and_the_recovered_never_catch_it() {
    let mut w = world();
    let z = add(&mut w, "Zombie", 0, 100.0, 100.0);
    assert!(!infectable(&w, z), "the undead are immune (`:12471`)");
    assert!(!infect(&mut w, z));

    let rat = add(&mut w, "Rat", 0, 200.0, 100.0);
    assert!(
        !infectable(&w, rat),
        "the Rat is a declared `plagueCarrier` (`:13861`)"
    );

    let s = add(&mut w, "Soldier", 0, 300.0, 100.0);
    assert!(infect(&mut w, s));
    w.units[s].plague = 0.0;
    w.units[s].plague_free = true;
    assert!(!infectable(&w, s), "recovery is permanent (`:12500`)");
}

#[test]
fn burning_a_carrier_clears_its_plague() {
    let mut w = world();
    let i = add(&mut w, "Soldier", 0, 100.0, 100.0);
    assert!(infect(&mut w, i));
    w.units[i].burning = 1.0;
    tick(&mut w, 1.0 / 60.0);
    assert_eq!(w.units[i].plague, 0.0, "fire suppresses plague (`:12495`)");
}

#[test]
fn past_onset_drains_hp_and_morale_at_the_extracted_rates() {
    let mut w = world();
    let i = add(&mut w, "Giant", 0, 100.0, 100.0);
    assert!(infect(&mut w, i));
    w.time = ONSET;
    w.units[i].morale = 1.0;
    let hp = w.units[i].hp;
    // One second of plague, drained in 60 ticks.
    for _ in 0..60 {
        w.time += 1.0 / 60.0;
        tick(&mut w, 1.0 / 60.0);
    }
    let lost = hp - w.units[i].hp;
    assert!((lost - HP_DRAIN).abs() < 0.1, "lost {lost} hp in 1 s");
    assert!((w.units[i].morale - (1.0 - MORALE_DRAIN)).abs() < 0.01);
}

#[test]
fn a_carrier_infects_a_neighbour() {
    let mut w = world();
    let a = add(&mut w, "Soldier", 0, 100.0, 100.0);
    let b = add(&mut w, "Soldier", 0, 108.0, 100.0);
    assert!(infect(&mut w, a));
    // Keep the carrier infected well past the contact window: the spread only
    // runs while a carrier is still sick (`c3e6031:12488`), so a carrier whose
    // onset has not come yet spreads at the slower pre-onset rate.
    w.units[a].plague = ONSET + 60.0;
    w.time = ONSET;
    for _ in 0..600 {
        tick(&mut w, 1.0 / 60.0);
    }
    assert!(w.units[b].plague > 0.0, "the neighbour caught it");
}

#[test]
fn the_plague_pass_is_deterministic() {
    let run = || {
        let mut w = World::new(1280.0, 720.0, 77);
        for k in 0..8 {
            add(&mut w, "Soldier", 0, 100.0 + k as f32 * 6.0, 100.0);
        }
        infect(&mut w, 0);
        for _ in 0..600 {
            w.time += 1.0 / 60.0;
            tick(&mut w, 1.0 / 60.0);
        }
        w.units.iter().map(|u| u.plague).collect::<Vec<f32>>()
    };
    assert_eq!(run(), run());
}
