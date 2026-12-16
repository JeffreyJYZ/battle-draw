//! Per-unit AI fields: sight, reaction delay, standoff, hunt range and flock.
//!
//! Each assertion names the bundle line it pins.

use super::*;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn unit(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

#[test]
fn every_unit_carries_the_extracted_ai_fields() {
    // `module466.txt:45-56` names these on the Soldier and the bundle repeats
    // the block per unit; none of them may be absent.
    for d in UNIT_DEFS.iter() {
        assert!(
            d.sight_range > 0.0 || matches!(d.name.as_str(), "Frog" | "AntHill"),
            "{} has no sightRange",
            d.name
        );
        assert!(d.reaction_time >= 0.0, "{} has no reactionTime", d.name);
        assert!(d.hunt_range >= 0.0, "{} has no huntRange", d.name);
        assert!(
            d.flock.is_some() || d.name == "AntHill",
            "{} carries no flock block (`c3e6031:12376`)",
            d.name
        );
    }
}

#[test]
fn the_soldier_holds_the_extracted_standoff() {
    // Soldier `minDistance: 120`, `sightRange: 330`, `reactionTime: 0.35`
    // (`module466.txt:46-51`).
    let d = &UNIT_DEFS[index_of("Soldier")];
    assert_eq!(d.sight_range, 330.0);
    assert_eq!(d.alert_sight_range, 330.0);
    assert!((d.reaction_time - 0.35).abs() < 1e-6);
    assert_eq!(d.min_distance, 120.0);
    assert!(!d.drilled);
}

#[test]
fn the_sniper_and_mage_stand_further_off_than_the_soldier() {
    // Sniper `minDistance: 250` (`:20468`), Archer 200 (`:22266`), Mage 180
    // (`:19143`), Soldier 120.
    assert_eq!(UNIT_DEFS[index_of("Sniper")].min_distance, 250.0);
    assert_eq!(UNIT_DEFS[index_of("Archer")].min_distance, 200.0);
    assert_eq!(UNIT_DEFS[index_of("Mage")].min_distance, 180.0);
    assert_eq!(UNIT_DEFS[index_of("Soldier")].min_distance, 120.0);
    // A melee unit declares none, so it closes all the way in.
    assert_eq!(UNIT_DEFS[index_of("Ape")].min_distance, 0.0);
}

#[test]
fn roman_is_the_drilled_unit() {
    // `drilled: !0` on the Roman (`c3e6031.pretty.js:5547`).
    assert!(UNIT_DEFS[index_of("Roman")].drilled);
    assert!(!UNIT_DEFS[index_of("Soldier")].drilled);
}

#[test]
fn sight_widens_once_a_unit_is_alert() {
    // `R = alert ? alertSightRange : sightRange` (`c3e6031:6044`).
    let mut w = World::new(600.0, 600.0, 1);
    let i = unit(&mut w, "Boar", 0, 100.0, 100.0);
    // Boar: sight 260, alertSight 680.
    w.units[i].state = crate::sim::state::IDLE;
    assert_eq!(sight_for(&w, i), 260.0);
    w.units[i].state = crate::sim::state::ENGAGE;
    assert_eq!(sight_for(&w, i), 680.0);
}

#[test]
fn an_unlimited_hunt_range_never_lets_go() {
    // The bundle spells `huntRange: 1 / 0`; JSON holds it as a large finite
    // number and `UNLIMITED` is the cut.
    let mut w = World::new(600.0, 600.0, 1);
    let i = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    assert!(hunt_radius(&w, i).is_infinite());
    // A finite hunt range (the Snake's 600) is used as a real bound.
    let s = unit(&mut w, "Snake", 0, 100.0, 100.0);
    assert!(hunt_radius(&w, s).is_finite());
}

#[test]
fn the_reaction_pause_arms_once_and_then_expires() {
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    let b = unit(&mut w, "Soldier", 1, 300.0, 100.0);
    // First sighting arms the full reaction time.
    assert!(tick_reaction(&mut w, a, Some(b), 0.0));
    assert!((w.units[a].react - 0.35).abs() < 1e-6);
    // The same target does not re-arm it; the countdown just runs.
    let before = w.units[a].react;
    tick_reaction(&mut w, a, Some(b), 0.1);
    assert!(w.units[a].react < before);
    assert!(w.units[a].react > 0.0);
    // A *changed* target re-arms it (`c3e6031:6155-6174`), even mid-pause.
    let c = unit(&mut w, "Soldier", 1, 200.0, 100.0);
    tick_reaction(&mut w, a, Some(c), 0.0);
    assert!(
        (w.units[a].react - 0.35).abs() < 1e-6,
        "re-armed on a new target"
    );
    // And once the full delay elapses the unit acts again.
    for _ in 0..8 {
        if !tick_reaction(&mut w, a, Some(c), 0.05) {
            break;
        }
    }
    assert!(!tick_reaction(&mut w, a, Some(c), 0.0), "pause expired");
}

#[test]
fn only_a_holds_ground_unit_gets_a_min_distance_backoff() {
    let mut w = World::new(600.0, 600.0, 1);
    // The bundle's `z()` is the Sniper's alone (`c3e6031:20460`, `:12992-12994`).
    let s = unit(&mut w, "Sniper", 0, 100.0, 100.0);
    let t = unit(&mut w, "Soldier", 1, 130.0, 100.0);
    let want = Vec2 { x: 100.0, y: 0.0 };
    // Centre distance 30 px, inside the Sniper's 250 px hold: step away.
    let got = standoff_goal(&w, s, t, want);
    assert!(got.x < 0.0, "should back off, got {got:?}");
    // At 300 px a Soldier's goal is unchanged: it holds inside `range` and
    // fires, it does not back out of a 247 px radii-inflated threshold.
    let soldier = unit(&mut w, "Soldier", 0, 500.0, 500.0);
    let foe = unit(&mut w, "Soldier", 1, 800.0, 500.0);
    let got = standoff_goal(&w, soldier, foe, want);
    assert!((got.x - want.x).abs() < 1e-6 && (got.y - want.y).abs() < 1e-6);
    // Inside 230 px `F()` writes no goal (`:12964-12967`): the unit stops and
    // fires, it does not walk into contact where a muzzle shot overshoots.
    w.units[foe].pos = Vec2 { x: 600.0, y: 500.0 };
    let got = standoff_goal(&w, soldier, foe, want);
    assert!(
        got.x.abs() < 1e-6 && got.y.abs() < 1e-6,
        "F() stop: {got:?}"
    );
    // Outside the Sniper's hold the goal is likewise untouched.
    w.units[t].pos = Vec2 { x: 400.0, y: 100.0 };
    let got = standoff_goal(&w, s, t, want);
    assert!((got.x - want.x).abs() < 1e-6 && (got.y - want.y).abs() < 1e-6);
}

#[test]
fn a_melee_unit_has_no_standoff_and_walks_all_the_way_in() {
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Ape", 0, 100.0, 100.0);
    let t = unit(&mut w, "Soldier", 1, 110.0, 100.0);
    let want = Vec2 { x: 50.0, y: 0.0 };
    let got = standoff_goal(&w, a, t, want);
    assert!((got.x - want.x).abs() < 1e-6);
}
