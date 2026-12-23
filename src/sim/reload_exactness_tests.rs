//! Reload exactness: the brain-phase reload tick and the Grenadier target
//! re-entry cancel (`c3e6031.pretty.js`). The per-gun empty shot lives in
//! `empty_shot_tests`.
//!
//! Every case drives production code: `step::step` for the brain phase and the
//! cancel.

use crate::sim::defs::index_of;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

/// One `name` body plus a Giant target, so `step` sees a real `Some(target)`.
fn world_with(name: &str, seed: u64) -> (World, usize, usize) {
    let mut w = World::new(800.0, 800.0, seed);
    w.units
        .push(mk_unit(0, 0, index_of(name), Vec2 { x: 100.0, y: 100.0 }));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Giant"),
        Vec2 { x: 260.0, y: 100.0 },
    ));
    (w, 0, 1)
}

/// Let the reaction pause for this target expire, so the target branch runs.
fn settle_target(w: &mut World, a: usize, b: usize) {
    w.units[a].react_target = Some(b);
    w.units[a].react = 0.0;
}

// ---- item 1: the reload tick sits behind the reaction-pause gate ----------

#[test]
fn a_reaction_pause_does_not_tick_the_reload() {
    let (mut w, a, b) = world_with("Soldier", 7);
    w.units[a].reload = 1.0;
    w.units[a].react = 0.5;
    w.units[a].react_target = Some(b);
    step::step(&mut w, a, Some(b), None, DT);
    assert_eq!(
        w.units[a].reload, 1.0,
        "c3:6178-6181 continue skips the brain"
    );
}

#[test]
fn the_tick_that_expires_the_pause_is_still_a_pause() {
    let (mut w, a, b) = world_with("Soldier", 8);
    w.units[a].reload = 1.0;
    w.units[a].react = DT * 0.5;
    w.units[a].react_target = Some(b);
    step::step(&mut w, a, Some(b), None, DT);
    assert_eq!(
        w.units[a].reload, 1.0,
        "react is decremented then continued, so this tick is skipped too"
    );
}

#[test]
fn an_armed_gun_ticks_the_reload_once_the_pause_is_over() {
    let (mut w, a, b) = world_with("Soldier", 9);
    settle_target(&mut w, a, b);
    w.units[a].reload = 1.0;
    step::step(&mut w, a, Some(b), None, DT);
    assert!(
        close(w.units[a].reload, 1.0 - DT),
        "brain ran, reload ticked"
    );
}

#[test]
fn a_stunned_gun_keeps_reloading_as_the_bundle_brain_does() {
    let (mut w, a, _) = world_with("Soldier", 10);
    w.units[a].reload = 1.0;
    w.units[a].stun = 1.0;
    w.units[a].react = 0.0;
    step::step(&mut w, a, None, None, DT);
    assert!(
        close(w.units[a].reload, 1.0 - DT),
        "c3:12876-12882 ticks reload before the brain's own stun return"
    );
}

// ---- item 2: Grenadier target re-entry cancels a partial reload -----------

#[test]
fn a_target_cancels_a_grenadier_partial_reload() {
    let (mut w, a, b) = world_with("Grenadier", 11);
    settle_target(&mut w, a, b);
    w.units[a].ammo = 3.0;
    w.units[a].reload = 2.0;
    w.units[a].cooldown = 5.0;
    step::step(&mut w, a, Some(b), None, DT);
    assert_eq!(w.units[a].reload, 0.0, "c3:4960 cancels while ammo > 0");
}

#[test]
fn a_target_does_not_cancel_a_grenadier_empty_reload() {
    let (mut w, a, b) = world_with("Grenadier", 12);
    settle_target(&mut w, a, b);
    w.units[a].ammo = 0.0;
    w.units[a].reload = 2.0;
    w.units[a].cooldown = 5.0;
    step::step(&mut w, a, Some(b), None, DT);
    assert!(
        close(w.units[a].reload, 2.0 - DT),
        "an empty magazine keeps reloading, c3:4960 needs ammo > 0"
    );
}

#[test]
fn a_target_does_not_cancel_a_shared_ranged_reload() {
    let (mut w, a, b) = world_with("Soldier", 13);
    settle_target(&mut w, a, b);
    w.units[a].ammo = 3.0;
    w.units[a].reload = 2.0;
    w.units[a].cooldown = 5.0;
    step::step(&mut w, a, Some(b), None, DT);
    assert!(
        close(w.units[a].reload, 2.0 - DT),
        "the shared ranged brain has no cancel line"
    );
}

#[test]
fn no_target_leaves_a_grenadier_partial_reload_running() {
    let (mut w, a, _) = world_with("Grenadier", 14);
    w.units[a].ammo = 3.0;
    w.units[a].reload = 2.0;
    step::step(&mut w, a, None, None, DT);
    assert!(close(w.units[a].reload, 2.0 - DT), "the false gate waits");
}
