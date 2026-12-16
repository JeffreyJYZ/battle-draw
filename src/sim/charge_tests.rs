//! The Charge emitters: the drilled cohort's group size and the Alligator's
//! damage hook. These drive the sim path, not the route table, so a regression
//! that drops an event is visible.

use crate::sim::charge;
use crate::sim::damage;
use crate::sim::defs::index_of;
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;

#[test]
fn a_drilled_cohort_charges_once_at_its_own_size() {
    let mut w = World::new(800.0, 600.0, 1);
    for x in [100.0, 120.0, 140.0] {
        w.units
            .push(mk_unit(0, 0, index_of("Roman"), Vec2 { x, y: 300.0 }));
    }
    w.cohorts.push(Cohort {
        joined: 3,
        size: 3,
        faction: 0,
        charging: false,
        ..Cohort::default()
    });
    for u in &mut w.units {
        u.cohort = 0;
    }
    let before = w.sounds.written();
    charge::drilled(&mut w, 0, Some(50.0));
    assert_eq!(w.sounds.written(), before + 1, "no Charge emitted");
    assert_eq!(w.sounds.peak_size_since(before), 3.0, "wrong group size");
    assert!(w.cohorts[0].charging);
    // The cohort's flag holds the next member back: one charge per approach.
    charge::drilled(&mut w, 1, Some(50.0));
    assert_eq!(w.sounds.written(), before + 1);
}

#[test]
fn an_alligator_that_takes_damage_charges_at_size_one() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Alligator"),
        Vec2 { x: 100.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 140.0, y: 300.0 },
    ));
    let before = w.sounds.written();
    damage::apply(&mut w, 0, 20.0, 1);
    // Hurt is queued for every hit; the gator adds its own Charge at size 1.
    assert_eq!(w.sounds.written(), before + 2, "expected Hurt then Charge");
    assert_eq!(w.sounds.peak_size_since(before), 1.0);
}

#[test]
fn a_non_alligator_victim_raises_no_charge() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 140.0, y: 300.0 },
    ));
    let before = w.sounds.written();
    damage::apply(&mut w, 0, 20.0, 1);
    assert_eq!(w.sounds.written(), before + 1, "only the Hurt belongs here");
}
