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
use crate::sim::state;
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

#[test]
fn an_ant_adjacent_to_a_foe_arms_without_hill_reach() {
    // The extracted `c` arm (`module527.txt:188-191`): a foe inside 30 px of an
    // ant's edge turns that ant Defending wherever the hill is.
    let mut b = Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), 5);
    b.started = true;
    let hill = b.colonies[0].hill;
    let foe = b.world.units.len();
    let mut e = mk_unit(
        foe as u32,
        1,
        defs::index_of("Soldier"),
        Vec2 {
            x: hill.x + 500.0,
            y: hill.y,
        },
    );
    e.stun = 1e6;
    e.hp = 1e6;
    e.max_hp = 1e6;
    b.world.units.push(e);
    let ant = b.world.units.len();
    let mut a = mk_unit(
        ant as u32,
        0,
        defs::index_of("Ant"),
        Vec2 {
            x: hill.x + 250.0,
            y: hill.y,
        },
    );
    a.colony = b.colonies[0].spawning;
    a.sub_state = state::ANT_HOME;
    a.target = Some(foe);
    // Locked target: the sight scan never replaces it.
    a.next_think = u64::MAX;
    b.world.units.push(a);
    // Edge to edge 20 px: inside the 30 px arm, far outside the hill's.
    b.world.units[foe].pos = Vec2 {
        x: b.world.units[ant].pos.x + b.world.units[ant].radius + b.world.units[foe].radius + 20.0,
        y: b.world.units[ant].pos.y,
    };
    let hill_unit = b.colonies[0].hill_unit.expect("hill");
    assert!(
        b.world.units[foe].pos.x - hill.x > ANT_ARM + b.world.units[hill_unit].radius + 100.0,
        "the foe must be outside the hill's arm"
    );
    b.tick(1.0 / 60.0);
    assert_eq!(
        b.world.units[ant].sub_state,
        state::ANT_DEFENDING,
        "the 30 px adjacency did not arm the ant"
    );
    assert_eq!(b.world.units[ant].target, Some(foe));
}
