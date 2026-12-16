//! Production-path proofs for the ant `onDamaged` hook (`module527.txt:356-371`).
//!
//! A hit on a colony ant inside `M + L = 170` px of the colony centre, or on an
//! ant already defending, arms the 5 s alarm and records the attacker. The hill
//! need not be hit, and the extracted retreat trigger still fires.

use super::super::{colony, damage, hill};
use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;
use crate::types::Vec2;

fn settled_colony() -> (World, Colony) {
    let mut w = World::new(800.0, 800.0, 5);
    w.time = 10.0;
    let hill = hill::spawn_hill(&mut w, Vec2 { x: 400.0, y: 400.0 }, 0, 1);
    let mut c = Colony::new(0, Vec2 { x: 400.0, y: 400.0 });
    c.hill_unit = Some(hill);
    c.cohort = 0;
    (w, c)
}

#[test]
fn an_ant_hit_near_the_hill_records_its_foe_and_arms_the_alarm() {
    let (mut w, mut c) = settled_colony();
    let a = ant::spawn_ant(&mut w, &mut c, false, state::CARRY_HOLD).expect("ant");
    w.units[a].pos = Vec2 { x: 450.0, y: 400.0 };
    let attacker = w.units.len();
    w.units.push(mk_unit(
        attacker as u32,
        1,
        index_of("Soldier"),
        Vec2 { x: 470.0, y: 400.0 },
    ));

    let hp0 = w.units[a].hp;
    damage::apply(&mut w, a, 10.0, attacker as i32);
    assert!(hp0 - w.units[a].hp > 0.0, "the ant was not hit");
    assert_eq!(
        w.units[a].sub_state,
        state::ANT_HOME,
        "the extracted retreat-on-damage no longer runs"
    );

    colony::tick(&mut w, &mut c);
    assert_eq!(
        c.foe,
        Some(attacker),
        "a hill-sparing ant hit did not record the attacker"
    );
    assert!(
        (c.alarm_until - w.time - hill::ALARM_ON_DAMAGE).abs() < 1e-6,
        "the ant hit did not arm the 5 s alarm, got {}",
        c.alarm_until
    );
}

#[test]
fn an_ant_hit_far_from_the_hill_does_not_record_a_foe() {
    let (mut w, mut c) = settled_colony();
    let a = ant::spawn_ant(&mut w, &mut c, false, state::ANT_HOME).expect("ant");
    w.units[a].pos = Vec2 { x: 700.0, y: 400.0 };
    let attacker = w.units.len();
    w.units.push(mk_unit(
        attacker as u32,
        1,
        index_of("Soldier"),
        Vec2 { x: 710.0, y: 400.0 },
    ));
    damage::apply(&mut w, a, 5.0, attacker as i32);
    colony::tick(&mut w, &mut c);
    assert_eq!(c.foe, None, "an out-of-ring ant hit armed the colony");
}
