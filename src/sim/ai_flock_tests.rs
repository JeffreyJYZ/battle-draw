//! Flock steer: separation, type/cohort filters and determinism.
//!
//! Split from `ai_tests.rs` to keep each test file inside the line cap.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn unit(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

#[test]
fn flock_separation_pushes_two_neighbours_apart() {
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    w.join_cohort(0, 0);
    w.units[a].cohort = 0;
    w.cohorts[0].joined = 2;
    let b = unit(&mut w, "Soldier", 0, 110.0, 100.0);
    w.units[b].cohort = 0;
    w.units[a].state = crate::sim::state::ADVANCE;
    w.units[b].state = crate::sim::state::ADVANCE;
    w.rebuild_grid();
    // A goal directly at the neighbour: separation must bend it away on y.
    let goal = Vec2 { x: 0.0, y: 0.0 };
    let steered = steer(&mut w, a, goal);
    assert!(
        steered.y.abs() > 1e-3 || steered.x < 0.0,
        "separation did not push, got {steered:?}"
    );
}

#[test]
fn flock_feels_a_different_unit_type_for_separation() {
    // `c3:16836-16842` gates only alignment/cohesion on the cohort; an Ape
    // 5 px away still reaches the Soldier's separation (`c3:16863-16865`).
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    let b = unit(&mut w, "Ape", 0, 105.0, 100.0);
    w.join_cohort(0, 0);
    w.units[a].cohort = 0;
    w.units[b].cohort = 0;
    w.cohorts[0].joined = 2;
    w.units[a].state = crate::sim::state::ADVANCE;
    w.rebuild_grid();
    let goal = Vec2 { x: 0.0, y: 0.0 };
    let steered = steer(&mut w, a, goal);
    assert!(
        steered.x < -1.0,
        "an Ape 5 px away must bend a Soldier's steer, got {steered:?}"
    );
}

#[test]
fn separation_reaches_a_neighbour_in_another_cohort() {
    // The cohort gate at `c3:16836-16842` only gathers alignment and cohesion;
    // separation still feels a different-cohort body subject to the shared
    // filters (`:16855-16865`).
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    let b = unit(&mut w, "Soldier", 0, 105.0, 100.0);
    w.join_cohort(0, 0);
    w.join_cohort(1, 0);
    w.units[a].cohort = 0;
    w.units[b].cohort = 1;
    w.units[a].state = crate::sim::state::ADVANCE;
    w.rebuild_grid();
    let steered = steer(&mut w, a, Vec2 { x: 0.0, y: 0.0 });
    assert!(
        steered.x < -1.0,
        "a neighbour in another cohort must still push, got {steered:?}"
    );
}

#[test]
fn separation_reach_is_personal_space_times_both_radii() {
    // Soldier radius 8.63, personalSpace 1.25: the bundle's reach is
    // 21.575 px (`c3:16863-16865`), so a neighbour at 30 px is out of reach.
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    let b = unit(&mut w, "Soldier", 0, 130.0, 100.0);
    w.join_cohort(0, 0);
    w.units[a].cohort = 0;
    w.units[b].cohort = 0;
    w.cohorts[0].joined = 2;
    w.units[a].state = crate::sim::state::ADVANCE;
    w.units[b].state = crate::sim::state::ADVANCE;
    w.rebuild_grid();
    let goal = Vec2 { x: 0.0, y: 0.0 };
    let steered = steer(&mut w, a, goal);
    assert!(
        (steered.x).abs() < 1e-6 && (steered.y).abs() < 1e-6,
        "a neighbour at 30 px is outside the 21.575 px reach, got {steered:?}"
    );
}

#[test]
fn alignment_subtracts_the_post_separation_goal() {
    // `c3:16931` accumulates separation into `qt` before `:16939` reads it as
    // the alignment baseline. With one neighbour at 5 px moving at 100 px/s,
    // the old entry-goal baseline was 30 px/s behind.
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    let b = unit(&mut w, "Soldier", 0, 105.0, 100.0);
    w.join_cohort(0, 0);
    w.units[a].cohort = 0;
    w.units[b].cohort = 0;
    w.cohorts[0].joined = 2;
    w.units[a].state = crate::sim::state::ADVANCE;
    w.units[b].state = crate::sim::state::ADVANCE;
    w.units[b].vel = Vec2 { x: 100.0, y: 0.0 };
    w.rebuild_grid();
    let f = UNIT_DEFS[index_of("Soldier")].flock();
    let r = UNIT_DEFS[index_of("Soldier")].radius;
    let sep = -(1.0 - 5.0 / (2.0 * r * f.personal_space)) * f.separation;
    let expected = sep + (100.0 - sep) * f.alignment * f.weight(crate::sim::state::ADVANCE);
    let steered = steer(&mut w, a, Vec2 { x: 0.0, y: 0.0 });
    assert!(
        (steered.x - expected).abs() < 1e-3,
        "alignment baseline {:.3}, expected {expected:.3}",
        steered.x
    );
}

#[test]
fn idle_spread_squares_into_alignment_and_cohesion() {
    // Rat `idleSpread = 1.8` (`c3:13873`): `c3:16935-16941` divides both terms
    // by `1.8²`, where the old port hardcoded 1.0. A neighbour 20 px away is
    // outside separation reach but still inside the 44 px cohort query.
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Rat", 0, 100.0, 100.0);
    let b = unit(&mut w, "Rat", 0, 120.0, 100.0);
    w.join_cohort(0, 0);
    w.units[a].cohort = 0;
    w.units[b].cohort = 0;
    w.units[a].state = crate::sim::state::IDLE;
    w.units[b].state = crate::sim::state::IDLE;
    w.units[b].vel = Vec2 { x: 90.0, y: 0.0 };
    w.rebuild_grid();
    let f = UNIT_DEFS[index_of("Rat")].flock();
    let spread = f.idle_spread.expect("Rat declares idleSpread");
    let weight = f.weight(crate::sim::state::IDLE);
    // `Ct/Gt` is the mean of neighbour positions only, so the gap is 20 px,
    // not the 10 px midpoint between self and neighbour.
    let expected = 90.0 * f.alignment * weight / (spread * spread)
        + 20.0 * f.cohesion * weight / (spread * spread);
    let steered = steer(&mut w, a, Vec2 { x: 0.0, y: 0.0 });
    assert!(
        (steered.x - expected).abs() < 1e-3,
        "idle Rat steered {:.3}, expected {expected:.3}",
        steered.x
    );
}

#[test]
fn the_flock_steer_is_deterministic() {
    let run = || {
        let mut w = World::new(600.0, 600.0, 5);
        for k in 0..12 {
            let i = unit(&mut w, "Soldier", 0, 100.0 + (k % 4) as f32 * 8.0, 100.0);
            w.units[i].cohort = 0;
            w.units[i].state = crate::sim::state::ADVANCE;
        }
        w.join_cohort(0, 0);
        w.cohorts[0].joined = 12;
        w.rebuild_grid();
        let g = Vec2 { x: 10.0, y: 2.0 };
        (0..12).map(|i| steer(&mut w, i, g)).collect::<Vec<Vec2>>()
    };
    let a = run();
    let b = run();
    for (x, y) in a.iter().zip(b.iter()) {
        assert!((x.x - y.x).abs() < 1e-6 && (x.y - y.y).abs() < 1e-6);
    }
}
