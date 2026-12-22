use crate::sim::defs::index_of;
use crate::sim::roman_march;
use crate::sim::state;
use crate::sim::sway;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{Cohort, World, mk_terrain, mk_unit};
use crate::types::Vec2;
use std::f32::consts::{FRAC_PI_2, TAU};

/// One Roman at `(100, 300)` in cohort 0, whose centroid is its own position so
/// the formation force is neutral and only the drilled branch moves it.
fn roman(w: &mut World, marching: bool, front: f32) -> usize {
    let id = w.units.len() as u32;
    w.units.push(mk_unit(
        id,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 300.0 },
    ));
    let i = w.units.len() - 1;
    w.units[i].cohort = 0;
    w.cohorts.push(Cohort {
        front,
        marching,
        cx: 100.0,
        cy: 300.0,
        obj_x: 500.0,
        obj_y: 300.0,
        ..Cohort::default()
    });
    i
}

#[test]
fn marching_roman_advances_faces_front_and_goals_along_it() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, true, FRAC_PI_2);
    assert!(roman_march::drilled(&mut w, i, state::ADVANCE, 1.0 / 60.0));
    assert_eq!(w.units[i].state, state::ADVANCE);
    assert_eq!(w.units[i].facing, FRAC_PI_2);
    assert!(
        w.units[i].vel.y > 0.0,
        "not marching up: {:?}",
        w.units[i].vel
    );
    assert!(w.units[i].vel.x.abs() < 1e-4, "drifted sideways");
}

#[test]
fn non_marching_roman_idles_or_advances_without_a_goal() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, false, 0.0);
    assert!(roman_march::drilled(&mut w, i, state::ADVANCE, 1.0 / 60.0));
    assert_eq!(w.units[i].state, state::IDLE);
    assert_eq!(w.units[i].vel, Vec2 { x: 0.0, y: 0.0 });
    w.cohorts[0].in_contact = true;
    assert!(roman_march::drilled(&mut w, i, state::ADVANCE, 1.0 / 60.0));
    assert_eq!(w.units[i].state, state::ADVANCE);
    assert_eq!(w.units[i].vel, Vec2 { x: 0.0, y: 0.0 }, "got a goal");
}

#[test]
fn charging_engaging_or_fleeing_roman_keeps_its_branch() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, true, 0.0);
    w.cohorts[0].charging = true;
    assert!(!roman_march::drilled(&mut w, i, state::ADVANCE, 0.01));
    w.cohorts[0].charging = false;
    assert!(!roman_march::drilled(&mut w, i, state::ENGAGE, 0.01));
    assert!(!roman_march::drilled(&mut w, i, state::CHARGE, 0.01));
    assert!(!roman_march::drilled(&mut w, i, state::FLEE, 0.01));
    w.units[i].state = state::FLEE;
    assert!(!roman_march::drilled(&mut w, i, state::ADVANCE, 0.01));
}

#[test]
fn a_non_drilled_body_never_enters_the_branch() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 300.0 },
    ));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        marching: true,
        cx: 100.0,
        cy: 300.0,
        ..Cohort::default()
    });
    assert!(!roman_march::drilled(&mut w, 0, state::ADVANCE, 0.01));
}

#[test]
fn a_wall_between_cohort_and_object_walks_toward_the_object() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, true, FRAC_PI_2);
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 300.0, y: 300.0 },
        20.0,
    ));
    assert!(roman_march::drilled(&mut w, i, state::ADVANCE, 1.0 / 60.0));
    assert!(w.units[i].vel.x > 0.0, "did not turn to the object");
    assert!(w.units[i].vel.y.abs() < 1e-4, "kept marching up");
}

#[test]
fn a_mine_on_the_path_walks_toward_the_object() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, true, FRAC_PI_2);
    w.terrains.push(mk_terrain(
        TerrainKind::Mines,
        Vec2 { x: 300.0, y: 300.0 },
        9.45,
    ));
    assert!(roman_march::drilled(&mut w, i, state::ADVANCE, 1.0 / 60.0));
    assert!(w.units[i].vel.x > 0.0, "did not turn from the mine");
}

#[test]
fn the_stride_clock_is_only_a_marching_drilled_cohorts() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, true, 0.0);
    w.time = 2.0;
    assert_eq!(roman_march::stride_clock(&w, i), Some(2.0));
    w.cohorts[0].marching = false;
    assert_eq!(roman_march::stride_clock(&w, i), None);
    w.cohorts[0].marching = true;
    w.units[i].def = index_of("Soldier");
    assert_eq!(roman_march::stride_clock(&w, i), None);
}

#[test]
fn the_marching_stride_phase_is_the_bundles_clock_law() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, true, 0.0);
    let walk = crate::sim::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0);
    let radius = w.units[i].radius;
    sway::step_march(&mut w.units[i], 1.0 / 60.0, Some(2.0));
    let want = (2.0 * walk / (3.0 * radius) * TAU) % TAU;
    let got = w.units[i].anim.walk_phase;
    assert!((got - want).abs() < 1e-5, "{got} is not {want}");
}

#[test]
fn step_wires_the_marching_branch_and_its_stride_clock() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w, true, FRAC_PI_2);
    w.time = 2.0;
    crate::sim::step::step(&mut w, i, None, None, 1.0 / 60.0);
    assert_eq!(w.units[i].facing, FRAC_PI_2, "front facing not wired");
    assert_eq!(w.units[i].state, state::ADVANCE);
    assert!(w.units[i].vel.y > 0.0, "front goal not wired");
    let walk = crate::sim::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0);
    let want = (2.0 * walk / (3.0 * w.units[i].radius) * TAU) % TAU;
    assert!(
        (w.units[i].anim.walk_phase - want).abs() < 1e-5,
        "stride clock not wired"
    );
}
