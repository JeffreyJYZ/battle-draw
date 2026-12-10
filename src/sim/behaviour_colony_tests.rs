//! The colony loop in play, through `Battle::tick`: a forager leaves the hill,
//! comes home with food, and the stock hatches an egg; a foe at the hill turns
//! the colony to defence and no forager leaves while it stands there.
//!
//! Extracted at `module527.txt:262-355` and `c3e6031.pretty.js:4579-4742`: the
//! 60-300 px forage point, the 0.3 food per round trip, the 1.5 food egg and
//! the 3 s hatch.

use crate::sim::ant;
use crate::sim::battle::Battle;
use crate::sim::colony::DEFENDING;
use crate::sim::defs;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Stroke, Vec2};

const DT: f32 = 1.0 / 60.0;
/// Enough play for several round trips and a hatch.
const PLAY_TICKS: u32 = 90 * 60;

fn ants_drawing(x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 14.0,
            brush: defs::index_of("Ant") as u32,
        }],
    }
}

#[test]
fn a_forager_leaves_the_hill_and_comes_home_with_food() {
    let mut b = Battle::new_normal(&ants_drawing(180.0, 300.0, 360.0), &Drawing::default(), 3);
    b.started = true;
    let hill = b.colonies[0].hill;
    let (mut left_at, mut food_at, mut egg_at) = (None, None, None);
    let mut hatched = false;
    let mut previous = (b.colonies[0].workers, b.colonies[0].eggs);
    for tick in 0..PLAY_TICKS {
        b.tick(DT);
        let c = &b.colonies[0];
        if left_at.is_none() {
            let away = b.world.units.iter().any(|u| {
                u.alive
                    && ant::owns(u, c)
                    && u.sub_state == state::ANT_FORAGING
                    && (u.pos.x - hill.x).det_hypot(u.pos.y - hill.y) > 60.0
            });
            if away {
                left_at = Some(tick);
            }
        }
        if food_at.is_none() && c.food > 0.0 {
            food_at = Some(tick);
        }
        if egg_at.is_none() && c.eggs > 0 {
            egg_at = Some(tick);
        }
        // A hatch is the one thing that takes an egg off the pile, and it adds
        // the worker to the reserve (`c3e6031.pretty.js:4579-4589`).
        if c.eggs < previous.1 && c.workers >= previous.0 {
            hatched = true;
        }
        previous = (c.workers, c.eggs);
        if left_at.is_some() && food_at.is_some() && egg_at.is_some() && hatched {
            break;
        }
    }
    let left_at = left_at.expect("no forager ever left the hill");
    let food_at = food_at.expect("no forager ever banked food");
    assert!(
        food_at >= left_at,
        "food was banked at tick {food_at}, before a forager left at {left_at}"
    );
    // The banked food is spent on an egg, and an egg hatches into the reserve.
    assert!(egg_at.is_some(), "no food was ever turned into an egg");
    assert!(hatched, "no egg ever hatched into the reserve");
    let out = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.colony == b.colonies[0].spawning)
        .count();
    assert!(out > 0, "the colony has no live ant in the field");
}

#[test]
fn a_hill_under_attack_stops_pouring_foragers() {
    let mut b = Battle::new_normal(&ants_drawing(200.0, 260.0, 360.0), &Drawing::default(), 9);
    b.started = true;
    let hill = b.colonies[0].hill;
    let foe = b.world.units.len();
    let mut enemy = mk_unit(
        foe as u32,
        1,
        defs::index_of("Soldier"),
        Vec2 {
            x: hill.x + 60.0,
            y: hill.y,
        },
    );
    enemy.hp = 1e6;
    enemy.max_hp = 1e6;
    // Stunned: it stands at the hill as a threat without moving or killing it,
    // so the only behaviour under test is the colony's.
    enemy.stun = 1e9;
    enemy.next_think = u64::MAX;
    b.world.units.push(enemy);

    for _ in 0..600 {
        b.tick(DT);
        let c = &b.colonies[0];
        assert_eq!(
            c.state, DEFENDING,
            "a foe at the hill did not put the colony on defence"
        );
        let foraging = b
            .world
            .units
            .iter()
            .any(|u| u.alive && ant::owns(u, c) && u.sub_state == state::ANT_FORAGING);
        assert!(!foraging, "a forager left the hill while a foe stood at it");
    }
    assert!(
        b.world
            .units
            .iter()
            .any(|u| u.alive && u.colony == b.colonies[0].spawning),
        "the colony poured no defender at all"
    );
}
