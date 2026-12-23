//! Aim helper `O` (`c3e6031.pretty.js:22418-22427`) and the 0.3 s smoothing
//! (`:22348-22352`), driven through the production step.

use super::test_util::{ticks, world};
use crate::sim::state;
use crate::types::Vec2;

fn at(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

#[test]
fn the_lead_point_is_clamped_to_391_from_the_shooter() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(200.0, 100.0));
    // A very fast target leads far past the clamp.
    w.units[1].vel = at(1000.0, 0.0);
    ticks(&mut w, i, Some(1), 1);
    let aim = w.units[0].archer.aim;
    assert!((aim.x - 491.0).abs() < 1e-3, "aim x {}", aim.x);
    assert!((aim.y - 100.0).abs() < 1e-3, "aim y {}", aim.y);
}

#[test]
fn entering_engage_assigns_the_lead_directly() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    ticks(&mut w, i, Some(1), 1);
    let aim = w.units[0].archer.aim;
    assert!((aim.x - 300.0).abs() < 1e-4, "aim x {}", aim.x);
    assert!((aim.y - 100.0).abs() < 1e-4, "aim y {}", aim.y);
}

#[test]
fn a_second_engage_tick_smooths_by_dt_over_0_3() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    ticks(&mut w, i, Some(1), 1);
    w.units[1].pos.x = 320.0;
    ticks(&mut w, i, Some(1), 1);
    let want = 300.0 + (320.0 - 300.0) * (1.0 / 60.0 / 0.3);
    let aim = w.units[0].archer.aim;
    assert!((aim.x - want).abs() < 1e-4, "aim x {} want {want}", aim.x);
    assert!((aim.y - 100.0).abs() < 1e-4);
}

#[test]
fn a_non_engage_tick_assigns_the_lead_without_smoothing() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    ticks(&mut w, i, Some(1), 1);
    w.units[0].archer.aim = at(0.0, 0.0);
    w.units[0].state = state::ADVANCE;
    ticks(&mut w, i, Some(1), 1);
    let aim = w.units[0].archer.aim;
    assert!((aim.x - 300.0).abs() < 1e-4, "aim x {}", aim.x);
}
