//! Seeding in play: a drawn hill becomes a colony with a reserve, and a battle
//! with no ant drawn gets nothing.

use super::seed_world;
use crate::sim::colony;
use crate::sim::defs::{self, index_of};
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::{Drawing, Stroke, Vec2};

fn world() -> World {
    World::new(1280.0, 720.0, 3)
}

fn line(brush: u32, x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 14.0,
            brush,
        }],
    }
}

#[test]
fn a_battle_with_no_ant_gets_no_colony() {
    let mut w = world();
    w.units.extend(crate::sim::spawn::spawn_units(
        &line(defs::index_of("Soldier") as u32, 200.0, 320.0, 360.0),
        0,
    ));
    w.units.extend(crate::sim::spawn::spawn_units(
        &line(defs::index_of("Soldier") as u32, 960.0, 1080.0, 360.0),
        1,
    ));
    let colonies = seed_world(&mut w);
    assert!(
        colonies.is_empty(),
        "no ant drawn, so no colony: got {}",
        colonies.len()
    );
    assert!(w.units.iter().all(|u| u.alive), "nothing was absorbed");
}

#[test]
fn a_drawn_ant_cluster_becomes_one_colony_with_a_reserve() {
    let mut w = world();
    w.units.extend(crate::sim::spawn::spawn_units(
        &line(defs::index_of("Ant") as u32, 200.0, 300.0, 360.0),
        0,
    ));
    let drawn = w.units.len();
    assert!(drawn > 0, "the drawing placed ants");
    let colonies = seed_world(&mut w);
    assert_eq!(colonies.len(), 1, "one cluster, one colony");
    let c = &colonies[0];
    assert_eq!(c.team, 0);
    // Every drawn ant is absorbed into the reserve, the extracted absorb
    // (`module527.txt:342-352`).
    assert_eq!(
        (c.workers + c.soldiers) as usize,
        drawn,
        "the drawn ants did not all reach the reserve"
    );
    // And they leave the field: a consumed ant is not a corpse. The hill body
    // the colony emitted stays alive — it is scenery, not a reserve member.
    assert!(
        w.units.iter().all(|u| !u.alive || u.is_prop()),
        "an absorbed ant is still on the field"
    );
}

#[test]
fn the_hill_sits_on_the_first_drawn_ant() {
    let mut w = world();
    w.units
        .push(mk_unit(0, 0, index_of("Ant"), Vec2 { x: 240.0, y: 410.0 }));
    let colonies = seed_world(&mut w);
    assert_eq!(colonies[0].hill, Vec2 { x: 240.0, y: 410.0 });
}

#[test]
fn each_side_seeds_its_own_colony() {
    let mut w = world();
    w.units
        .push(mk_unit(0, 0, index_of("Ant"), Vec2 { x: 200.0, y: 300.0 }));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Ant"),
        Vec2 {
            x: 1000.0,
            y: 300.0,
        },
    ));
    let colonies = seed_world(&mut w);
    assert_eq!(colonies.len(), 2);
    assert_eq!(colonies[0].team, 0);
    assert_eq!(colonies[1].team, 1);
    // Each colony gets its own spawn slot, the extracted `col.spawning = e + 1`.
    assert_ne!(colonies[0].spawning, colonies[1].spawning);
}

#[test]
fn an_absorbed_ant_is_owned_by_its_own_colony() {
    let mut w = world();
    w.units
        .push(mk_unit(0, 0, index_of("Ant"), Vec2 { x: 200.0, y: 300.0 }));
    let colonies = seed_world(&mut w);
    assert_eq!(w.units[0].colony, colonies[0].spawning);
    assert_eq!(w.units[0].sub_state, state::ANT_HOME);
    // And it sits inside the join radius, so a pour can reuse the slot.
    assert!(colony::owns(&w.units[0], &colonies[0]));
}
