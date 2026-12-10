//! The hill's remembered foe through `Battle::tick`: a blow from a known
//! attacker arms the alarm and records it, and defenders charge it even when
//! their own sight would never reach (`module527.txt:177-198`, `:445-452`).

use crate::sim::battle;
use crate::sim::defs;
use crate::sim::fmath::Det;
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

fn battle_with_hill(seed: u64) -> battle::Battle {
    let mut b = battle::Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), seed);
    b.started = true;
    b
}

/// A foe 200 px from the hill: far outside an ant's own sight, inside the
/// colony's 450 px memory.
fn add_foe(b: &mut battle::Battle) -> usize {
    let hill = b.colonies[0].hill;
    let i = b.world.units.len();
    let mut u = mk_unit(
        i as u32,
        1,
        defs::index_of("Soldier"),
        Vec2 {
            x: hill.x + 200.0,
            y: hill.y,
        },
    );
    // Hold it still and make it survive, so the only thing under test is the
    // defenders' response.
    u.stun = 1e6;
    u.hp = 1e6;
    u.max_hp = 1e6;
    b.world.units.push(u);
    i
}

/// A colony ant at `pos`, owned by colony 0, with its target locked.
fn add_ant(b: &mut battle::Battle, pos: Vec2, target: usize) -> usize {
    let i = b.world.units.len();
    let mut u = mk_unit(i as u32, 0, defs::index_of("Ant"), pos);
    u.colony = b.colonies[0].spawning;
    u.sub_state = state::ANT_HOME;
    u.target = Some(target);
    // The sight scan never replaces a target while nextThink is far away.
    u.next_think = u64::MAX;
    b.world.units.push(u);
    i
}

#[test]
fn an_alarm_records_its_foe_and_defenders_engage_it() {
    let mut b = battle_with_hill(23);
    let hill = b.colonies[0].hill_unit.expect("the colony emitted a hill");
    let foe = add_foe(&mut b);
    crate::sim::damage::apply(&mut b.world, hill, 10.0, foe as i32);
    b.tick(1.0 / 60.0);
    assert_eq!(
        b.colonies[0].foe,
        Some(foe),
        "the hill did not remember its attacker"
    );

    for _ in 0..10 {
        b.tick(1.0 / 60.0);
    }
    let chasing = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.sub_state == state::ANT_DEFENDING && u.target == Some(foe))
        .count();
    assert!(chasing > 0, "no defender ever aimed at the remembered foe");

    let pos0 = b.world.units[foe].pos;
    for _ in 0..600 {
        b.tick(1.0 / 60.0);
    }
    let foe_pos = b.world.units[foe].pos;
    let closest = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.sub_state == state::ANT_DEFENDING)
        .map(|u| (u.pos.x - foe_pos.x).det_hypot(u.pos.y - foe_pos.y))
        .fold(f32::INFINITY, f32::min);
    let engaged = b
        .world
        .units
        .iter()
        .filter(|u| u.alive && u.sub_state == state::ANT_DEFENDING && u.state == state::ENGAGE)
        .count();
    let moved = (foe_pos.x - pos0.x).det_hypot(foe_pos.y - pos0.y);
    assert!(
        moved > 1.0,
        "the defenders never reached the foe: closest {closest}, engaged {engaged}, \
         foe moved {moved}, hp {}",
        b.world.units[foe].hp
    );
}

#[test]
fn a_foe_beyond_450_px_is_forgotten() {
    let mut b = battle_with_hill(24);
    let hill = b.colonies[0].hill_unit.expect("hill");
    let foe = add_foe(&mut b);
    crate::sim::damage::apply(&mut b.world, hill, 10.0, foe as i32);
    b.tick(1.0 / 60.0);
    assert_eq!(b.colonies[0].foe, Some(foe));
    // The extracted drop is `dist(foe, hill) > 450` (`module527.txt:181`).
    b.world.units[foe].pos.x = b.colonies[0].hill.x + 460.0;
    b.tick(1.0 / 60.0);
    assert_eq!(b.colonies[0].foe, None, "the foe was not forgotten");
}

#[test]
fn a_remembered_foe_arms_a_far_ant_only_while_it_is_valid() {
    let mut b = battle_with_hill(25);
    let hill_unit = b.colonies[0].hill_unit.expect("hill");
    let hill = b.colonies[0].hill;
    let foe = add_foe(&mut b); // 200 px from the hill, outside its arm
    let ant = add_ant(
        &mut b,
        Vec2 {
            x: hill.x,
            y: hill.y + 300.0,
        },
        foe,
    );
    // No blow yet: not remembered, not near the hill, not adjacent.
    b.tick(1.0 / 60.0);
    assert_ne!(
        b.world.units[ant].sub_state,
        state::ANT_DEFENDING,
        "armed with no foe memory"
    );
    // A hit on the hill records the foe; the ant charges it even though its own
    // sight and the hill arm would never reach (`module527.txt:192`, `e === w`).
    crate::sim::damage::apply(&mut b.world, hill_unit, 10.0, foe as i32);
    b.tick(1.0 / 60.0);
    assert_eq!(b.colonies[0].foe, Some(foe));
    assert_eq!(
        b.world.units[ant].sub_state,
        state::ANT_DEFENDING,
        "the remembered foe did not arm the ant"
    );
    // Past 450 px the memory is dropped, so a fresh ant is not armed by it.
    b.world.units[foe].pos.x = hill.x + 460.0;
    b.tick(1.0 / 60.0);
    assert_eq!(b.colonies[0].foe, None, "the foe was not forgotten");
    let fresh = add_ant(
        &mut b,
        Vec2 {
            x: hill.x,
            y: hill.y - 300.0,
        },
        foe,
    );
    b.tick(1.0 / 60.0);
    assert_ne!(
        b.world.units[fresh].sub_state,
        state::ANT_DEFENDING,
        "a forgotten foe still armed an ant"
    );
}
