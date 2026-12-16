//! The alarm window through `Battle::tick`: `col.alarmUntil` gives a 5 s window
//! with a `0.08 s` pour cadence (`c3e6031.pretty.js:4639-4659`).

use crate::sim::battle;
use crate::sim::colony_consts::{ALARM_HOLD, ALARM_POUR};
use crate::sim::defs;
use crate::sim::state;
use crate::types::{Drawing, Stroke, Vec2};

fn ants(x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 14.0,
            brush: defs::index_of("Ant") as u32,
        }],
    }
}

/// A colony with a big reserve and a live hill, so a pour can fire on demand.
fn spare(seed: u64) -> battle::Battle {
    let mut b = battle::Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), seed);
    b.started = true;
    b.colonies[0].workers = 40;
    b.colonies[0].soldiers = 40;
    b
}

#[test]
fn the_extracted_window_and_cadence_are_the_constants() {
    // `N = 5` (`module527.txt:375`), used as `alarmUntil = time + N` (`:369`,
    // `:449`) and as the HP-watch hold (`c3e6031.pretty.js:4641`).
    assert_eq!(ALARM_HOLD, 5.0);
    // `col.nextPour[e] = v + 0.08` (`:4657`).
    assert_eq!(ALARM_POUR, 0.08);
}

#[test]
fn an_alarm_window_pours_at_its_cadence_and_expires() {
    let mut b = spare(43);
    let hill = b.colonies[0].hill_unit.expect("hill body");
    // Shoot the hill: damage re-arms the window (`:4639-4641`).
    crate::sim::damage::apply(&mut b.world, hill, 30.0, -1);
    b.tick(1.0 / 60.0);
    let armed = b.colonies[0].alarm_until;
    assert!(armed > b.world.time, "no alarm window after a hit");
    assert!(
        (armed - b.world.time - ALARM_HOLD).abs() < 0.05,
        "the window is not the extracted 5 s"
    );

    let alive0 = b.world.alive_of(0);
    let width = b.world.units[hill].aim.y.max(1.0) as u32;
    // Re-recorded 2026-12-16 for the alarm-cap fix: the old 5..13 range was
    // bounded by `LIVE_CAP 15`, which the bundle applies only to forage and
    // corpse pours. The alarm arm now spends reserve for the whole window, so
    // one second is `1/ALARM_POUR` bursts at the hill's full entrance width.
    // The assertion is exact, not a widened range.
    let bursts = (1.0 / ALARM_POUR) as u32;
    for _ in 0..60 {
        b.tick(1.0 / 60.0);
    }
    let poured = b.world.alive_of(0) - alive0;
    assert_eq!(
        poured,
        bursts * width,
        "the alarm poured {poured} ants in 1 s, not {bursts} bursts of width {width}"
    );
    // Everything it poured is a defender, the extracted `Defending` sub-state.
    let defenders = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.sub_state == state::ANT_DEFENDING)
        .count();
    assert!(defenders >= 5, "the alarm poured non-defenders");

    // Run past the window with no further damage: the pour stops.
    for _ in 0..400 {
        b.tick(1.0 / 60.0);
    }
    assert!(
        b.world.time > b.colonies[0].alarm_until,
        "the window never expired"
    );
    let settled = b.world.alive_of(0);
    let quiet = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.sub_state == state::ANT_DEFENDING)
        .count();
    // After the window the colony returns to foraging: no more defenders appear.
    for _ in 0..120 {
        b.tick(1.0 / 60.0);
    }
    let quiet_after = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.sub_state == state::ANT_DEFENDING)
        .count();
    assert!(
        quiet_after <= quiet + 1,
        "the alarm kept pouring after it expired ({quiet} -> {quiet_after})"
    );
    let _ = settled;
}

#[test]
fn a_second_hit_re_arms_a_running_window() {
    let mut b = spare(47);
    let hill = b.colonies[0].hill_unit.expect("hill body");
    crate::sim::damage::apply(&mut b.world, hill, 20.0, -1);
    b.tick(1.0 / 60.0);
    let first = b.colonies[0].alarm_until;
    for _ in 0..120 {
        b.tick(1.0 / 60.0);
    }
    crate::sim::damage::apply(&mut b.world, hill, 20.0, -1);
    b.tick(1.0 / 60.0);
    assert!(
        b.colonies[0].alarm_until > first,
        "a fresh hit did not extend the window"
    );
}

#[test]
fn a_tiny_scrape_does_not_arm_the_window() {
    // The extracted guard is `y > 0.5` HP lost since last tick (`:4641`).
    let mut b = spare(53);
    let hill = b.colonies[0].hill_unit.expect("hill body");
    crate::sim::damage::apply(&mut b.world, hill, 0.4, -1);
    let before = b.colonies[0].alarm_until;
    b.tick(1.0 / 60.0);
    assert_eq!(
        b.colonies[0].alarm_until, before,
        "a sub-threshold scratch armed the alarm"
    );
}

#[test]
fn the_alarm_returns_before_the_forage_arm() {
    // The extracted window returns early (`:4659`), so nothing forages while the
    // colony is alarmed.
    let mut b = spare(59);
    let hill = b.colonies[0].hill_unit.expect("hill body");
    crate::sim::damage::apply(&mut b.world, hill, 30.0, -1);
    for _ in 0..120 {
        b.tick(1.0 / 60.0);
    }
    let foraging = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.sub_state == state::ANT_FORAGING)
        .count();
    assert_eq!(foraging, 0, "the colony foraged under alarm");
}

#[test]
fn the_alarm_is_deterministic() {
    let run = || {
        let mut b = spare(61);
        let hill = b.colonies[0].hill_unit.expect("hill body");
        crate::sim::damage::apply(&mut b.world, hill, 30.0, -1);
        for _ in 0..600 {
            b.tick(1.0 / 60.0);
        }
        (
            b.colonies[0].alarm_until,
            b.colonies[0].food,
            b.colonies[0].workers,
            b.world.units.len(),
        )
    };
    assert_eq!(run(), run());
}
