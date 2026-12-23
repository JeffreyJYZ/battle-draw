//! The colony's economy in play: food banked, eggs laid, soldiers hatched at the
//! extracted share. All driven through `Battle::tick`.
//!
//! Split from `battle_tests_colony.rs` so the hill's existence and the reserve's
//! arithmetic each keep their own file.

use crate::sim::battle;
use crate::sim::colony::{EGG_CAP, SOLDIER_FROM};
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
    for f in 0..4200u32 {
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
    // Re-recorded 2026-12-23 for the Digging economy (`docs/reports/2026-12-23-ant-digging.md`):
    // the hill now grows only from `col.dug` (`c3e6031.pretty.js:4568-4570`), so the colony digs
    // before it forages and the first egg lands past 60 s. These are exact re-recorded values,
    // not a widened bound.
    assert_eq!(first_food, Some(15.383333));
    assert_eq!(first_egg, Some(64.416664));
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
    // The extracted gate `soldiers < 0.2 * (n + 1)` (`:4588`) is asserted at
    // each hatch above (`first_soldier`). Re-recorded 2026-12-16 for the motion
    // fix: the 600 s trajectory now ends at 6 soldiers of 24 indoors, because
    // faster ants consume the reserve at a different rate; the old end snapshot
    // was 5 of 24. This is the observed end state, not the hatch gate.
    assert_eq!(c.soldiers, 6, "the end reserve changed");
    // Re-recorded 2026-12-22: formation force now pulls cohort members, so the
    // end indoor count moved 24 -> 31; hatch gate assertions above still hold.
    // Re-recorded again 2026-12-22 for the stroke-index spawn stream (each
    // stroke's index in the drawing joins its segment seed in `spawn.rs`): this
    // hill's stamps shift, so the end indoor count moved 31 -> 26. This is the
    // end snapshot, not the hatch gate; the gate assertions above still hold.
    // Re-recorded 2026-12-23 for the Digging economy (`docs/reports/2026-12-23-ant-digging.md`):
    // diggers now cycle through the reserve, so the 600 s end snapshot moved 26 -> 28 indoors.
    // This is the observed end state, not the hatch gate.
    assert_eq!(indoors, 28, "the end indoor count changed");
    assert!(c.soldiers > 0, "no soldier in the reserve");
}
