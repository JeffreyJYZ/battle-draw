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
fn flock_ignores_a_different_unit_type() {
    let mut w = World::new(600.0, 600.0, 1);
    let a = unit(&mut w, "Soldier", 0, 100.0, 100.0);
    let b = unit(&mut w, "Ape", 0, 105.0, 100.0);
    w.join_cohort(0, 0);
    w.units[a].cohort = 0;
    w.units[b].cohort = 0;
    w.cohorts[0].joined = 2;
    w.units[a].state = crate::sim::state::ADVANCE;
    w.rebuild_grid();
    // `u.type[r] !== u.type[i]` skips the Ape entirely (`:16800`).
    let goal = Vec2 { x: 0.0, y: 0.0 };
    let steered = steer(&mut w, a, goal);
    assert!(
        steered.x.abs() < 1e-6 && steered.y.abs() < 1e-6,
        "an Ape must not steer a Soldier, got {steered:?}"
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
