//! The colony's economy in play: food banked, eggs laid, soldiers hatched at the
//! extracted share. All driven through `Battle::tick`.
//!
//! Split from `battle_tests_colony.rs` so the hill's existence and the reserve's
//! arithmetic each keep their own file.

use crate::sim::battle;
use crate::sim::colony::{EGG_CAP, SOLDIER_FROM, SOLDIER_SHARE};
use crate::sim::defs;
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

#[test]
fn a_drawn_hill_lays_an_egg_and_hatches_it() {
    let left = ants(180.0, 300.0, 360.0);
    let mut b = battle::Battle::new_normal(&left, &Drawing::default(), 3);
    b.started = true;
    let mut saw_egg = false;
    let mut hatched = false;
    let mut peak_workers = 0;
    let (mut first_food, mut first_egg) = (None, None);
    for f in 0..3600u32 {
        let before = b.colonies[0].workers;
        b.tick(1.0 / 60.0);
        let c = &b.colonies[0];
        saw_egg |= c.eggs > 0 || c.food > 0.0;
        peak_workers = peak_workers.max(c.workers);
        // A hatch adds a worker to the reserve, the extracted
        // `col.workers[e]++` (`c3e6031.pretty.js:4588`).
        if c.workers > before {
            hatched = true;
        }
        if first_food.is_none() && c.food > 0.0 {
            first_food = Some(f as f32 / 60.0);
        }
        if first_egg.is_none() && c.eggs > 0 {
            first_egg = Some(f as f32 / 60.0);
        }
    }
    let c = &b.colonies[0];
    assert!(saw_egg, "the colony never accumulated food or an egg");
    assert!(hatched, "no egg ever hatched into the reserve");
    assert!(peak_workers > 0, "the reserve never filled");
    assert!(
        first_egg.is_some_and(|t| t < 60.0),
        "no egg in 60 s of play"
    );
    assert!(
        first_food.is_some_and(|t| t < 30.0),
        "no food banked inside 30 s of play"
    );
    assert!(c.eggs <= EGG_CAP, "the egg backlog broke its cap");
}

#[test]
fn a_hill_past_sixteen_indoors_hatches_soldiers_at_the_twenty_percent_share() {
    // A wide hill, run long enough for the reserve to pass the extracted
    // `SOLDIER_FROM` 16 (`c3e6031.pretty.js:4588`).
    let left = ants(150.0, 420.0, 360.0);
    let mut b = battle::Battle::new_normal(&left, &Drawing::default(), 5);
    b.started = true;
    let mut first_sixteen = None;
    let mut first_soldier = None;
    let mut prev_soldiers = b.colonies[0].soldiers;
    for f in 0..36000u32 {
        b.tick(1.0 / 60.0);
        let c = &b.colonies[0];
        if first_sixteen.is_none() && c.workers + c.soldiers >= SOLDIER_FROM {
            first_sixteen = Some(f as f32 / 60.0);
        }
        if first_soldier.is_none() && c.soldiers > prev_soldiers {
            first_soldier = Some((f as f32 / 60.0, c.workers + c.soldiers));
        }
        prev_soldiers = c.soldiers;
    }
    let c = &b.colonies[0];
    let indoors = c.workers + c.soldiers;
    assert!(
        first_sixteen.is_some(),
        "the reserve never passed {SOLDIER_FROM} indoors"
    );
    let (at, indoors_then) = first_soldier.expect("no soldier ever hatched");
    assert!(
        indoors_then > SOLDIER_FROM,
        "the first soldier hatched at {indoors_then} indoors, under the {SOLDIER_FROM} gate"
    );
    assert!(
        at > first_sixteen.unwrap(),
        "a soldier hatched before the sixteen-indoor gate"
    );
    // The extracted gate is `soldiers < 0.2 * (n + 1)` (`c3e6031.pretty.js:4588`),
    // evaluated **before** the hatch. A hatch therefore leaves the reserve at
    // `ceil(0.2 * (n + 1))` soldiers, not at `0.2 * (n + 1)`: with 42 indoors and
    // 8 soldiers the gate is 8 < 8.6 and the colony then holds 9. So the share
    // bound is the ceiling of the gate, which is what the reserve can reach.
    let bound = (SOLDIER_SHARE * (indoors as f32 + 1.0)).ceil();
    assert!(
        (c.soldiers as f32) <= bound,
        "{} soldiers of {indoors} indoors is over the {} share (bound {bound})",
        c.soldiers,
        SOLDIER_SHARE
    );
    assert!(c.soldiers > 0, "no soldier in the reserve");
}
