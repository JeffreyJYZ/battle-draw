//! Corpse feeding through `Battle::tick`: a Carrying ant claims a body, hauls it
//! and banks `Yt.g * mass` — the extracted `se` (`c3e6031.pretty.js:4419-4428`).

use crate::sim::battle;
use crate::sim::colony::Colony;
use crate::sim::colony_carry;
use crate::sim::colony_consts::{CORPSE_FOOD, CORPSE_RADIUS};
use crate::sim::defs;
use crate::sim::state;
use crate::sim::world::mk_unit;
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

/// A battle with one colony, plus a corpse of `name` `dx` px from its hill.
fn with_corpse(name: &str, dx: f32, seed: u64) -> (battle::Battle, usize) {
    let mut b = battle::Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), seed);
    b.started = true;
    let hill = b.colonies[0].hill;
    let mut body = mk_unit(
        b.world.units.len() as u32,
        1,
        defs::index_of(name),
        Vec2 {
            x: hill.x + dx,
            y: hill.y,
        },
    );
    body.alive = false;
    body.hp = 0.0;
    let i = b.world.units.len();
    b.world.units.push(body);
    (b, i)
}

#[test]
fn the_bank_is_the_extracted_yield_per_mass() {
    // `Yt.g` is module 527's export `g` (`module527.txt:12-13`), which resolves to
    // `j = 3` (`:74`): `col.food += Yt.g * mass` (`c3e6031.pretty.js:4424`).
    assert_eq!(CORPSE_FOOD, 3.0);
    assert_eq!(colony_carry::worth(1.0, false), 3.0);
    // A burning corpse is worth half (`c3e6031.pretty.js:4424`).
    assert_eq!(colony_carry::worth(1.0, true), 1.5);
    // An Ant's own mass is 0.6 (`module527.txt:86`).
    assert!((colony_carry::worth(0.6, false) - 1.8).abs() < 1e-5);
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.bank_corpse(1.0, false);
    assert_eq!(c.food, 3.0);
}

#[test]
fn a_corpse_is_claimed_hauled_and_banked() {
    let (mut b, corpse) = with_corpse("Soldier", 120.0, 23);
    let food0 = b.colonies[0].food;
    let mut claimed = false;
    let mut carried = false;
    for _ in 0..1800 {
        b.tick(1.0 / 60.0);
        if b.world.units[corpse].corpse.claimed_by != 0 {
            claimed = true;
        }
        if b.world
            .units
            .iter()
            .any(|u| u.haul == Some(corpse) && u.sub_state == state::ANT_CARRYING)
        {
            carried = true;
        }
        if b.world.units[corpse].corpse.eaten {
            break;
        }
    }
    assert!(claimed, "no colony ever claimed the corpse");
    assert!(carried, "no ant ever hauled the corpse");
    assert!(
        b.world.units[corpse].corpse.eaten,
        "the corpse was never eaten"
    );
    // A Soldier's mass is 1 (`unit-stats.json`), so the bank is `3 * 1`.
    let gained = b.colonies[0].food + food_spent(&b) - food0;
    assert!(
        gained >= 3.0 - 1e-4,
        "the corpse banked {gained}, under the extracted 3 * mass"
    );
}

/// Food the colony has already turned into eggs, so the test can measure what was
/// actually banked rather than what is left over.
fn food_spent(b: &battle::Battle) -> f32 {
    let c = &b.colonies[0];
    c.eggs as f32 * crate::sim::colony::FOOD_PER_EGG
}

#[test]
fn a_burning_corpse_banks_half() {
    // Two identical battles: the only difference is the corpse being alight, so
    // the difference in banked food is the halving itself.
    let banked = |burning: bool| {
        let (mut b, corpse) = with_corpse("Soldier", 90.0, 29);
        if burning {
            b.world.units[corpse].burning = 5.0;
        }
        for _ in 0..1800 {
            b.tick(1.0 / 60.0);
            if b.world.units[corpse].corpse.eaten {
                break;
            }
        }
        assert!(
            b.world.units[corpse].corpse.eaten,
            "the corpse was not eaten"
        );
        b.colonies[0].food + food_spent(&b)
    };
    let (plain, burned) = (banked(false), banked(true));
    let delta = plain - burned;
    assert!(
        (delta - 1.5).abs() < 0.05,
        "a burning corpse changed the bank by {delta}, not the extracted half of 3"
    );
}

#[test]
fn a_corpse_beyond_the_claim_radius_is_left_alone() {
    // The claim scan takes a body within 300 px of the hill (`:4723-4724`).
    let (mut b, corpse) = with_corpse("Soldier", CORPSE_RADIUS + 200.0, 31);
    for _ in 0..1800 {
        b.tick(1.0 / 60.0);
    }
    assert_eq!(b.world.units[corpse].corpse.claimed_by, 0);
    assert!(!b.world.units[corpse].corpse.eaten);
}

#[test]
fn a_corpse_is_only_banked_once() {
    let (mut b, corpse) = with_corpse("Soldier", 90.0, 37);
    for _ in 0..1800 {
        if b.world.units[corpse].corpse.eaten {
            break;
        }
        b.tick(1.0 / 60.0);
    }
    assert!(b.world.units[corpse].corpse.eaten);
    let claims = b
        .world
        .units
        .iter()
        .filter(|u| u.haul == Some(corpse))
        .count();
    assert_eq!(claims, 0, "an eaten corpse is still being hauled");
    // The bank happens once: watch the food total over a further window and
    // confirm it never jumps by a whole corpse again (`Yt.g * mass` is 3 for a
    // Soldier, against 0.3 for a forage run, so a second bank would show).
    let baseline = b.colonies[0].food + food_spent(&b);
    let mut prev = baseline;
    for _ in 0..600 {
        b.tick(1.0 / 60.0);
        let now = b.colonies[0].food + food_spent(&b);
        assert!(
            now - prev < 2.0,
            "food jumped by {} after the corpse was eaten",
            now - prev
        );
        prev = now;
    }
}

#[test]
fn corpse_feeding_is_deterministic_in_play() {
    let run = || {
        let (mut b, corpse) = with_corpse("Soldier", 120.0, 41);
        for _ in 0..900 {
            b.tick(1.0 / 60.0);
        }
        (
            b.colonies[0].food,
            b.colonies[0].eggs,
            b.colonies[0].workers,
            b.world.units[corpse].corpse.eaten,
        )
    };
    assert_eq!(run(), run());
}
