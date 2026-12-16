//! Production-path proofs for the alarm pour (`c3e6031.pretty.js:4649-4659`).
//!
//! The live cap `Qt < 15` belongs to the forage and corpse arms (`:4665`,
//! `:4670`). The alarm arm tests only `indoors > 0`, and its pour helper `le`
//! has no cap (`:4710-4733`), so a colony with reserve left keeps pouring.

use super::*;
use crate::types::Vec2;

fn alarm_colony(live: u32, reserve: u32) -> (World, Colony) {
    let mut w = World::new(600.0, 600.0, 3);
    w.time = 1.0;
    let mut c = Colony::new(0, Vec2 { x: 300.0, y: 300.0 });
    c.workers = reserve;
    for _ in 0..live {
        ant::spawn_ant(&mut w, &mut c, false, state::ANT_DEFENDING);
    }
    c.next_pour = w.time - 0.01;
    (w, c)
}

#[test]
fn alarm_pour_keeps_going_past_the_forage_live_cap() {
    let (mut w, mut c) = alarm_colony(LIVE_CAP, 20);
    assert_eq!(ant::live_ants(&w, &c), LIVE_CAP);
    let reserve = c.workers + c.soldiers;
    super::pour_alarm(&mut w, &mut c);
    assert_eq!(
        ant::live_ants(&w, &c),
        LIVE_CAP + 1,
        "the alarm arm stopped at the forage cap with reserve left"
    );
    assert_eq!(
        c.workers + c.soldiers,
        reserve - 1,
        "the pour must spend one reserve ant"
    );
    assert!(
        (c.next_pour - w.time - super::ALARM_POUR).abs() < 1e-6,
        "the pour did not re-arm at the extracted 0.08 s cadence"
    );
}

#[test]
fn alarm_pour_stops_when_the_reserve_is_spent() {
    let (mut w, mut c) = alarm_colony(LIVE_CAP, 1);
    super::pour_alarm(&mut w, &mut c);
    assert_eq!(ant::live_ants(&w, &c), LIVE_CAP + 1);
    super::pour_alarm(&mut w, &mut c);
    assert_eq!(
        ant::live_ants(&w, &c),
        LIVE_CAP + 1,
        "the alarm poured with no reserve left"
    );
}
