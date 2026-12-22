//! Pins for the bundle's contact rule: `reportContact` runs for every alive
//! member holding a live target, at any range (`c3e6031.pretty.js:6085-6088`),
//! so a distant held target keeps `contact_age` fresh and a lost one ages out.

use crate::sim::defs::index_of;
use crate::sim::formation::formation_sync::sync_cohort_formations;
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;

fn charging_world() -> (World, usize) {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        charging: true,
        front: 0.0,
        files: 1,
        laid_out: 1,
        contact_age: f32::INFINITY,
        ..Cohort::default()
    });
    let foe = w.units.len();
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 400.0, y: 100.0 },
    ));
    w.units[0].target = Some(foe);
    (w, foe)
}

#[test]
fn distant_held_target_keeps_contact_fresh_and_charge() {
    let (mut w, _foe) = charging_world();
    for _ in 0..10 {
        sync_cohort_formations(&mut w, 1.0);
    }
    assert!(!w.cohorts[0].in_contact, "300 px is outside the ring");
    assert!(
        w.cohorts[0].contact_age < 0.5,
        "a held target let contact age: {}",
        w.cohorts[0].contact_age
    );
    assert!(w.cohorts[0].charging, "a held distant target released");
}

#[test]
fn contact_ring_is_the_two_radii_plus_24() {
    let (mut w, foe) = charging_world();
    let r = w.units[0].radius + w.units[foe].radius + 24.0;
    assert!((r - 41.26).abs() < 0.01, "two 8.63 radii, got {r}");
    w.units[foe].pos = Vec2 {
        x: 100.0 + r - 0.5,
        y: 100.0,
    };
    sync_cohort_formations(&mut w, 0.0);
    assert!(w.cohorts[0].in_contact, "just inside {r} px");
    w.units[foe].pos = Vec2 {
        x: 100.0 + r + 0.5,
        y: 100.0,
    };
    sync_cohort_formations(&mut w, 0.0);
    assert!(!w.cohorts[0].in_contact, "just outside {r} px");
}

#[test]
fn losing_the_target_ages_contact_and_releases() {
    let (mut w, _foe) = charging_world();
    sync_cohort_formations(&mut w, 1.0);
    w.units[0].target = None;
    for _ in 0..4 {
        sync_cohort_formations(&mut w, 1.0);
    }
    assert!(w.cohorts[0].contact_age > 3.0);
    assert!(!w.cohorts[0].charging);
}

#[test]
fn contact_since_stamps_only_after_two_seconds() {
    let (mut w, _foe) = charging_world();
    w.time = 7.0;
    sync_cohort_formations(&mut w, 0.0);
    assert_eq!(w.cohorts[0].contact_since, 7.0, "first contact stamped");
    // A live contact keeps the age at 0, so a later tick never re-stamps.
    w.time = 9.0;
    sync_cohort_formations(&mut w, 0.0);
    assert_eq!(w.cohorts[0].contact_since, 7.0, "fresh contact re-stamped");
    // Aged past 2 s, the next report restarts the streak clock.
    w.cohorts[0].contact_age = 2.5;
    w.time = 20.0;
    sync_cohort_formations(&mut w, 0.0);
    assert_eq!(
        w.cohorts[0].contact_since, 20.0,
        "aged contact not re-stamped"
    );
}

#[test]
fn contact_since_holds_between_half_and_two_seconds() {
    let (mut w, _foe) = charging_world();
    w.time = 5.0;
    w.cohorts[0].contact_age = 1.0;
    w.cohorts[0].contact_since = 3.0;
    sync_cohort_formations(&mut w, 0.0);
    assert_eq!(
        w.cohorts[0].contact_since, 3.0,
        "1 s is inside the hold band"
    );
}

#[test]
fn target_death_ages_contact_and_releases() {
    let (mut w, foe) = charging_world();
    sync_cohort_formations(&mut w, 1.0);
    w.units[foe].alive = false;
    for _ in 0..4 {
        sync_cohort_formations(&mut w, 1.0);
    }
    assert!(w.cohorts[0].contact_age > 3.0);
    assert!(!w.cohorts[0].charging);
}
