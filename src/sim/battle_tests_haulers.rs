//! The corpse-hauler cap through `Battle::tick`: a body wants
//! `min(8, ceil(2 * sqrt(mass)))` `Carrying` ants, the extracted `ae`
//! (`c3e6031.pretty.js:4414-4418`, read at `:4612-4620`).

use crate::sim::battle::Battle;
use crate::sim::colony_carry;
use crate::sim::defs::{self, UNIT_DEFS};
use crate::sim::world::mk_unit;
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
fn a_heavy_corpse_sends_the_extracted_hauler_count() {
    let mut b = Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), 19);
    b.started = true;
    // A big reserve, so the worker count is never what caps the pour (the
    // forage gate stops at 40 indoors).
    b.colonies[0].workers = 20;
    let hill = b.colonies[0].hill;
    let def = defs::index_of("Dragon");
    let mass = UNIT_DEFS[def].mass.expect("the Dragon has a mass");
    let mut body = mk_unit(
        b.world.units.len() as u32,
        1,
        def,
        Vec2 {
            x: hill.x + 250.0,
            y: hill.y,
        },
    );
    body.alive = false;
    body.hp = 0.0;
    let corpse = b.world.units.len();
    b.world.units.push(body);

    let want = colony_carry::hauler_count(mass);
    assert_eq!(want, 8, "a Dragon's 14 mass fills the cap");
    let mut most = 0;
    for _ in 0..300 {
        b.tick(1.0 / 60.0);
        let now = b.colonies[0]
            .hauls
            .iter()
            .filter(|&&(c, _)| c == corpse)
            .count();
        most = most.max(now);
    }
    assert_eq!(
        most as u32, want,
        "the colony sent {most} haulers, not {want}"
    );
}

#[test]
fn a_corpse_banks_only_after_every_wanted_hauler_arrives() {
    // The extracted bank is guarded by `Ut[q] < h` (`c3e6031.pretty.js:4621`):
    // `Ut` counts the haulers within 14 px of the body, so one straggler holds
    // the whole crew.
    let mut b = Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), 23);
    b.started = true;
    b.colonies[0].workers = 20;
    let hill = b.colonies[0].hill;
    let def = defs::index_of("Dragon");
    let mut body = mk_unit(
        b.world.units.len() as u32,
        1,
        def,
        Vec2 {
            x: hill.x + 250.0,
            y: hill.y,
        },
    );
    body.alive = false;
    body.hp = 0.0;
    let corpse = b.world.units.len();
    let at = body.pos;
    b.world.units.push(body);
    let want = colony_carry::hauler_count(UNIT_DEFS[def].mass.expect("Dragon mass"));
    assert!(want >= 2, "the test needs a crew, not one ant");

    // Hold one hauler a long way off: the rest gather, but the bank must wait.
    let mut held = None;
    for _ in 0..400 {
        if held.is_none() {
            held = b.colonies[0]
                .hauls
                .iter()
                .find(|&&(c, _)| c == corpse)
                .map(|&(_, a)| a);
        }
        if let Some(a) = held {
            b.world.units[a].pos = Vec2 {
                x: at.x + 500.0,
                y: at.y,
            };
        }
        b.tick(1.0 / 60.0);
        assert!(
            !b.world.units[corpse].corpse.eaten,
            "the corpse banked while a wanted hauler was still away"
        );
    }
    let crew = b.colonies[0]
        .hauls
        .iter()
        .filter(|&&(c, _)| c == corpse)
        .count();
    assert_eq!(
        crew, want as usize,
        "the colony stopped topping up the crew"
    );

    // Release it: now the whole crew can arrive and the bank lands.
    for _ in 0..1800 {
        if b.world.units[corpse].corpse.eaten {
            break;
        }
        b.tick(1.0 / 60.0);
    }
    assert!(
        b.world.units[corpse].corpse.eaten,
        "the corpse never banked after the crew arrived"
    );
}

#[test]
fn the_hauler_formula_matches_the_bundle() {
    // `n < 0.7 ? 1 : min(8, ceil(2 * sqrt(n)))` (`c3e6031.pretty.js:4417`).
    assert_eq!(colony_carry::hauler_count(0.6), 1);
    assert_eq!(colony_carry::hauler_count(1.0), 2);
    assert_eq!(colony_carry::hauler_count(4.0), 4);
    assert_eq!(colony_carry::hauler_count(12.0), 7);
    assert_eq!(colony_carry::hauler_count(100.0), 8);
}
