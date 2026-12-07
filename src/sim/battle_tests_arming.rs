//! The colony arming reach through `Battle::tick`: a foe arms the colony at
//! `M + hill.radius`, `M = 110`, not at a fixed 400 px.
//!
//! Extracted `c3e6031.pretty.js:14818-14819`:
//! `dist(foe, hill) - foe.radius < M + (settled ? hill.radius : 40)`, with
//! `M = 110` (`module527.txt:63`). A colony is settled from the moment its hill
//! exists (`:4504`).

use crate::sim::battle::Battle;
use crate::sim::colony_consts::{ANT_ARM, DEFENDING};
use crate::sim::defs;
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
fn an_ant_arms_at_one_hundred_ten_plus_the_hill_radius() {
    let mut b = Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), 3);
    b.started = true;
    let hill = b.colonies[0].hill_unit.expect("the colony emitted a hill");
    let (hx, hy) = (b.world.units[hill].pos.x, b.world.units[hill].pos.y);
    let hr = b.world.units[hill].radius;
    assert_eq!(ANT_ARM, 110.0);

    let foe = b.world.units.len();
    let mut e = mk_unit(
        0,
        1,
        defs::index_of("Soldier"),
        Vec2 {
            x: hx + 400.0,
            y: hy,
        },
    );
    // Stunned, so its own approach cannot move the distance between checks.
    e.stun = 1e6;
    b.world.units.push(e);
    let fr = b.world.units[foe].radius;
    let arm = ANT_ARM + hr;

    // Just outside the reach: no defender pour.
    b.world.units[foe].pos.x = hx + arm + fr + 20.0;
    b.tick(1.0 / 60.0);
    assert_ne!(b.colonies[0].state, DEFENDING, "armed 20 px too far");

    // Just inside: the colony defends.
    b.world.units[foe].pos.x = hx + arm + fr - 20.0;
    b.tick(1.0 / 60.0);
    assert_eq!(
        b.colonies[0].state, DEFENDING,
        "did not arm inside the reach"
    );
}
