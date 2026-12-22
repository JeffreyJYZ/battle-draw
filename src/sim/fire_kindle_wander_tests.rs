//! Kindle re-aims burn wander on first ignition (`c3:11080`) and the
//! `flee_goal` consumer (`step_move.rs:252-277`) reads it while alight.

use super::*;
use crate::sim::defs;
use crate::sim::step_move::flee_goal;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world() -> World {
    World::new(640.0, 480.0, 3)
}

fn add(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let i = w.units.len();
    let mut u = mk_unit(i as u32, team, defs::index_of(name), Vec2 { x, y });
    u.id = i as u32;
    w.units.push(u);
    i
}

#[test]
fn first_ignition_reaims_wander_to_facing_for_a_non_prop() {
    let mut w = world();
    // Ant: flammable (`defs_table.rs:41`) and not a prop (`unit_kind.rs:30`).
    let i = add(&mut w, "Ant", 0, 300.0, 200.0);
    // `mk_unit` seeds wander 0 and facing 0; turning after spawn defeats the
    // spawn-equality trap that would pass on the old kindle path.
    w.units[i].facing = 1.4;
    assert_eq!(w.units[i].wander, 0.0);
    assert!(kindle(&mut w, i, IGNITE_SECONDS));
    assert!(
        (w.units[i].wander - 1.4).abs() < 1e-6,
        "wander {}",
        w.units[i].wander
    );
    // The jitter draw is untouched: timer is still seconds * range(0.5, 1).
    let b = w.units[i].burning;
    assert!(
        (IGNITE_SECONDS * KINDLE_MIN - 1e-4..=IGNITE_SECONDS + 1e-4).contains(&b),
        "burning {b}"
    );
}

#[test]
fn already_burning_body_keeps_its_wander() {
    let mut w = world();
    let i = add(&mut w, "Ant", 0, 300.0, 200.0);
    w.units[i].facing = 1.4;
    assert!(kindle(&mut w, i, IGNITE_SECONDS));
    // The body turns again while alight; a later kindle must not re-aim it.
    w.units[i].wander = 2.7;
    w.units[i].facing = 3.0;
    w.units[i].burning = 8.0;
    assert!(kindle(&mut w, i, IGNITE_SECONDS));
    assert!(
        (w.units[i].wander - 2.7).abs() < 1e-6,
        "wander {}",
        w.units[i].wander
    );
    assert_eq!(w.stats.ignitions, 1);
}

#[test]
fn prop_first_ignition_leaves_wander_untouched() {
    let mut w = world();
    let i = crate::sim::hill::spawn_hill(&mut w, Vec2 { x: 300.0, y: 200.0 }, 0, 1);
    assert!(w.units[i].kind.is_prop());
    w.units[i].facing = 1.4;
    w.units[i].wander = 0.9;
    assert!(kindle(&mut w, i, IGNITE_SECONDS));
    assert!(
        (w.units[i].wander - 0.9).abs() < 1e-6,
        "prop wander {}",
        w.units[i].wander
    );
    assert!(w.units[i].burning > 0.0);
}

#[test]
fn reaim_adds_no_rng_draw() {
    let mut a = world();
    let ia = add(&mut a, "Ant", 0, 300.0, 200.0);
    let mut b = world();
    let ib = add(&mut b, "Ant", 0, 300.0, 200.0);
    b.units[ib].facing = 1.4;
    assert!(kindle(&mut a, ia, IGNITE_SECONDS));
    assert!(kindle(&mut b, ib, IGNITE_SECONDS));
    assert_eq!(a.units[ia].burning, b.units[ib].burning);
}

#[test]
fn kindle_reaims_burn_wander_in_flee_goal() {
    let mut w = world();
    // Control: a burning body whose wander stayed at spawn while its facing
    // turned, i.e. the old kindle behaviour, with no threat, target or water.
    let control = add(&mut w, "Ant", 0, 300.0, 200.0);
    w.units[control].facing = 1.4;
    w.units[control].wander = 0.0;
    w.units[control].burning = 5.0;
    let g = flee_goal(&mut w, control, None, 100.0, 0.0);
    assert!(g.x > g.y, "control ({}, {})", g.x, g.y);
    // Subject: same turn, but first ignition re-aims wander at the new facing.
    let subject = add(&mut w, "Ant", 0, 340.0, 200.0);
    w.units[subject].facing = 1.4;
    assert!(kindle(&mut w, subject, IGNITE_SECONDS));
    assert!((w.units[subject].wander - 1.4).abs() < 1e-6);
    let g = flee_goal(&mut w, subject, None, 100.0, 0.0);
    // On old production the subject's wander stays 0 and this goal matches the
    // control, so the assertion isolates the landed re-aim.
    assert!(g.y > g.x, "subject ({}, {})", g.x, g.y);
}
