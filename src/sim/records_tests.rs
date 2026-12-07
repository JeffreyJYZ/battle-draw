//! The kill ring's packed killer identity: two units of one brush stay distinct.

use super::*;
use crate::sim::kill_log::{CAUSE_BLOW, KillLog};

#[test]
fn two_units_of_one_brush_produce_distinguishable_records() {
    let mut log = KillLog::new();
    log.enabled = true;
    let brush = 0u16;
    log.record_full(
        1.0,
        Some((brush, 0, pack_killer(7, 0))),
        brush,
        1,
        CAUSE_BLOW,
        1.0,
    );
    log.record_full(
        2.0,
        Some((brush, 0, pack_killer(8, 0))),
        brush,
        1,
        CAUSE_BLOW,
        1.0,
    );
    let mut it = log.iter_records();
    let a = it.next().expect("first kill");
    let b = it.next().expect("second kill");
    assert_eq!(a.kill.attacker, b.kill.attacker, "the test needs one brush");
    assert_ne!(
        a.attacker_unit(),
        b.attacker_unit(),
        "two units of one brush merged"
    );
    assert_eq!(a.attacker_unit(), Some(7));
    assert_eq!(b.attacker_unit(), Some(8));
}

#[test]
fn a_reused_slot_is_a_new_killer_by_its_generation() {
    let mut log = KillLog::new();
    log.enabled = true;
    log.record_full(1.0, Some((0, 0, pack_killer(5, 1))), 0, 1, CAUSE_BLOW, 1.0);
    log.record_full(2.0, Some((0, 0, pack_killer(5, 2))), 0, 1, CAUSE_BLOW, 1.0);
    let mut it = log.iter_records();
    let a = it.next().expect("first kill");
    let b = it.next().expect("second kill");
    assert_eq!(a.attacker_unit(), b.attacker_unit(), "same slot");
    assert_eq!(a.attacker_gen(), 1);
    assert_eq!(b.attacker_gen(), 2);
    assert_ne!(a.killer_gen, b.killer_gen);
}

#[test]
fn a_hazard_has_no_attacker() {
    let mut log = KillLog::new();
    log.enabled = true;
    log.record_full(1.0, None, 0, 1, CAUSE_BLOW, 1.0);
    let k = log.iter_records().next().expect("a kill");
    assert_eq!(k.attacker_unit(), None);
    assert_eq!(k.attacker_gen(), 0);
}
