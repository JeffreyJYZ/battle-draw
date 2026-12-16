//! Production-path proofs for the 2026-12-16 AI fix: sight, jittered reaction,
//! reach/disengage, the `F()` stop and the reaction pause ordering. Each
//! assertion names the bundle value the old behaviour missed.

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
fn advance_takes_the_alert_sight_radius() {
    // `j = state != Idle || alert[g] > 0` (`c3e6031:6055`). `Advance` is not
    // Idle, so a Boar sees 680 px there, not the old 260 px.
    let mut w = World::new(600.0, 600.0, 1);
    let i = unit(&mut w, "Boar", 0, 100.0, 100.0);
    w.units[i].state = crate::sim::state::ADVANCE;
    assert_eq!(sight_for(&w, i), 680.0);
}

#[test]
fn a_cohort_alarm_widens_an_idle_members_sight() {
    let mut w = World::new(600.0, 600.0, 1);
    w.join_cohort(0, 0);
    let i = unit(&mut w, "Boar", 0, 100.0, 100.0);
    w.units[i].cohort = 0;
    w.units[i].state = crate::sim::state::IDLE;
    assert_eq!(sight_for(&w, i), 260.0);
    w.cohorts[0].alert = crate::sim::state::BOAR_COHORT_ALERT;
    assert_eq!(sight_for(&w, i), 680.0);
}

#[test]
fn a_perched_sniper_sees_one_point_two_times_as_far() {
    let mut w = World::new(600.0, 600.0, 1);
    let i = unit(&mut w, "Sniper", 0, 100.0, 100.0);
    assert_eq!(sight_for(&w, i), 500.0);
    w.units[i].stance.climb = 1.0;
    assert_eq!(sight_for(&w, i), 600.0);
}

#[test]
fn reaction_delay_is_jittered_once_per_unit_at_spawn() {
    use crate::sim::battle::Battle;
    use crate::types::{Drawing, Stroke, Vec2 as DrawVec};
    let line = Drawing {
        strokes: vec![Stroke {
            points: vec![
                DrawVec { x: 100.0, y: 300.0 },
                DrawVec { x: 300.0, y: 300.0 },
            ],
            width: 14.0,
            brush: index_of("Soldier") as u32,
        }],
    };
    let b = Battle::new_normal(&line, &Drawing::default(), 11);
    let times: Vec<f32> = b
        .world
        .units
        .iter()
        .filter(|u| UNIT_DEFS[u.def].name == "Soldier")
        .map(|u| u.react_time)
        .collect();
    assert!(!times.is_empty());
    for t in &times {
        assert!(
            (0.14..=0.70).contains(t),
            "Soldier reactTime {t} out of range"
        );
        assert!(
            (*t - 0.35).abs() > 1e-6,
            "a jittered delay must not be the bare def"
        );
    }
}

#[test]
fn ranged_engage_range_is_the_def_range_without_radii() {
    use crate::sim::step::engage_range;
    for (name, want) in [
        ("Soldier", 230.0),
        ("Archer", 340.0),
        ("Sniper", 450.0),
        ("Flamethrower", 80.0),
        ("Mage", 200.0),
    ] {
        let mut w = World::new(600.0, 600.0, 1);
        let i = unit(&mut w, name, 0, 100.0, 100.0);
        assert!(
            (engage_range(&w.units[i]) - want).abs() < 1e-6,
            "{name}: got {} want {want}",
            engage_range(&w.units[i])
        );
    }
}

#[test]
fn melee_engage_range_is_radii_plus_the_brain_constant() {
    use crate::sim::step::engage_range;
    for (name, want) in [("Ape", 34.0), ("Roman", 27.26), ("Zombie", 20.26)] {
        let mut w = World::new(600.0, 600.0, 1);
        let i = unit(&mut w, name, 0, 100.0, 100.0);
        assert!(
            (engage_range(&w.units[i]) - want).abs() < 1e-4,
            "{name}: got {} want {want}",
            engage_range(&w.units[i])
        );
    }
}

#[test]
fn disengage_exits_past_one_point_one_range_plus_six() {
    let ctx = crate::sim::state::Ctx {
        hp_ratio: 1.0,
        dist: Some(259.0),
        engage_range: 230.0,
        alert_range: 330.0,
    };
    assert_eq!(
        crate::sim::state::decide(crate::sim::state::ENGAGE, &ctx, 0.0, 0.0),
        crate::sim::state::ENGAGE,
        "259 is still inside 1.1*230+6"
    );
    let ctx_far = crate::sim::state::Ctx {
        dist: Some(260.0),
        ..ctx
    };
    assert_eq!(
        crate::sim::state::decide(crate::sim::state::ENGAGE, &ctx_far, 0.0, 0.0),
        crate::sim::state::ADVANCE,
        "260 is past 259"
    );
}

#[test]
fn reaction_pause_precedes_the_state_write() {
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 200.0, 100.0);
    let b = unit(&mut w, "Soldier", 1, 350.0, 100.0);
    // A target inside the 230 px engage, with a reaction already armed.
    w.units[a].react = 1.0;
    w.units[a].react_target = Some(b);
    crate::sim::step::step(&mut w, a, Some(b), None, 1.0 / 60.0);
    assert_eq!(
        w.units[a].state,
        crate::sim::state::IDLE,
        "the pause skips the brain's state write; old code wrote ENGAGE first"
    );
}
