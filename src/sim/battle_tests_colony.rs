//! The colony loop in play, driven through `Battle::tick`: a drawn ant hill
//! feeds itself, lays an egg, hatches it, and a battle with no ant drawn has no
//! colony at all.
//!
//! Every test here runs the real per-tick loop rather than poking the colony's
//! fields, because the audit's finding was that the loop was inert *in play*:
//! unit-level hatch tests all passed while `food` stayed 0 for the whole battle.

use crate::sim::{battle, defs};
use crate::types::{Drawing, Stroke, Vec2};

/// A drawing with ants along a short stroke, the way a player draws a hill.
fn ants(x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 14.0,
            brush: defs::index_of("Ant") as u32,
        }],
    }
}

/// A drawing with no ant in it, so no colony may exist.
fn soldiers(x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 10.0,
            brush: defs::index_of("Soldier") as u32,
        }],
    }
}

/// Run the real loop, ticking `battle` the way the app does.
fn run(b: &mut battle::Battle, frames: u32) {
    for _ in 0..frames {
        b.tick(1.0 / 60.0);
    }
}

#[test]
fn the_colony_loop_stays_deterministic_in_play() {
    let left = ants(200.0, 260.0, 360.0);
    let right = ants(1000.0, 1060.0, 360.0);
    let run_once = || {
        let mut b = battle::Battle::new_normal(&left, &right, 21);
        b.started = true;
        let mut food = Vec::new();
        for _ in 0..900 {
            b.tick(1.0 / 60.0);
            food.push(
                b.colonies
                    .iter()
                    .map(|c| (c.food, c.eggs, c.workers))
                    .collect::<Vec<_>>(),
            );
        }
        (food, b.result_metric(), b.world.units.len())
    };
    assert_eq!(run_once(), run_once());
}

#[test]
fn the_gettysburg_of_ants_is_stable() {
    // Both sides draw a hill and an army; the loop must not diverge or panic.
    let left = Drawing {
        strokes: vec![
            ants(200.0, 260.0, 300.0).strokes[0].clone(),
            soldiers(200.0, 320.0, 400.0).strokes[0].clone(),
        ],
    };
    let right = Drawing {
        strokes: vec![
            ants(1000.0, 1060.0, 300.0).strokes[0].clone(),
            soldiers(960.0, 1080.0, 400.0).strokes[0].clone(),
        ],
    };
    let mut b = battle::Battle::new_normal(&left, &right, 13);
    b.started = true;
    assert_eq!(b.colonies.len(), 2, "a hill per side");
    let units_at_start = b.world.units.len();
    run(&mut b, 1800);
    // The extracted loop never leaks: an absorb frees one and the pour spends the
    // worker it added, so the count stays put — plus, at most, the bodies the
    // dead still hold. A body is only recyclable once it has been eaten or
    // absorbed (`u.free`, `module527.txt:351`), because until then it is food
    // (`c3e6031.pretty.js:4419-4428`) and recycling it would destroy the haul.
    let held = b
        .world
        .units
        .iter()
        .filter(|u| !u.alive && !u.corpse.gone && !u.corpse.eaten)
        .count();
    assert!(
        b.world.units.len() <= units_at_start + held,
        "the colony loop churned its own ant list: {} units from {units_at_start} \
         with {held} un-eaten bodies",
        b.world.units.len()
    );
    assert!(b.colonies.iter().any(|c| c.food > 0.0 || c.eggs > 0));
}
