//! Hill detection: a colony exists only where the drawing put ants, and the
//! hill's position is the first drawn ant's.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn ant(id: u32, team: u8, x: f32, y: f32) -> Unit {
    mk_unit(id, team, index_of("Ant"), Vec2 { x, y })
}

#[test]
fn only_an_ant_seeds_a_colony() {
    assert!(is_ant(index_of("Ant")));
    assert!(is_ant(index_of("SoldierAnt")));
    for name in ["Soldier", "Archer", "Rat", "Zombie", "Giant"] {
        assert!(!is_ant(index_of(name)), "{name} must not seed a colony");
    }
}

#[test]
fn a_battle_with_no_ant_has_no_colony() {
    let mut w = World::new(1280.0, 720.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Archer"),
        Vec2 {
            x: 1000.0,
            y: 300.0,
        },
    ));
    assert!(seed(&w.units, 0).is_empty());
    assert!(seed(&w.units, 1).is_empty());
}

#[test]
fn a_drawn_ant_puts_the_hill_where_it_was_drawn() {
    let mut w = World::new(1280.0, 720.0, 1);
    w.units.push(ant(0, 0, 240.0, 410.0));
    let seeds = seed(&w.units, 0);
    assert_eq!(seeds.len(), 1);
    assert_eq!(seeds[0].hill, Vec2 { x: 240.0, y: 410.0 });
    assert_eq!(seeds[0].workers + seeds[0].soldiers, 1);
    assert_eq!(seeds[0].workers, 1);
    assert_eq!(seeds[0].soldiers, 0);
}

#[test]
fn ants_within_the_join_radius_share_one_hill() {
    let mut w = World::new(1280.0, 720.0, 1);
    // 100 px apart: inside the extracted `n = 150` (`module527.txt:139`).
    w.units.push(ant(0, 0, 200.0, 300.0));
    w.units.push(ant(1, 0, 300.0, 300.0));
    let seeds = seed(&w.units, 0);
    assert_eq!(seeds.len(), 1, "one cluster, one hill");
    assert_eq!(seeds[0].workers + seeds[0].soldiers, 2);
    assert_eq!(seeds[0].hill, Vec2 { x: 200.0, y: 300.0 });
}

#[test]
fn ants_beyond_the_join_radius_get_their_own_hill() {
    let mut w = World::new(1280.0, 720.0, 1);
    // 300 px apart: outside 150, so a second colony starts there.
    w.units.push(ant(0, 0, 200.0, 300.0));
    w.units.push(ant(1, 0, 500.0, 300.0));
    let seeds = seed(&w.units, 0);
    assert_eq!(seeds.len(), 2);
    assert_eq!(seeds[0].workers + seeds[0].soldiers, 1);
    assert_eq!(seeds[1].hill, Vec2 { x: 500.0, y: 300.0 });
}

#[test]
fn a_drawn_soldier_ant_is_a_soldier_in_the_reserve() {
    // The extracted absorb buckets a `SoldierAnt` as a soldier and an `Ant` as a
    // worker (`module527.txt:345-347`).
    let mut w = World::new(1280.0, 720.0, 1);
    w.units.push(ant(0, 0, 300.0, 300.0));
    w.units.push(mk_unit(
        1,
        0,
        index_of("SoldierAnt"),
        Vec2 { x: 310.0, y: 300.0 },
    ));
    let seeds = seed(&w.units, 0);
    assert_eq!(seeds.len(), 1);
    assert_eq!(seeds[0].workers, 1);
    assert_eq!(seeds[0].soldiers, 1);
}

#[test]
fn one_team_seeds_only_its_own_colonies() {
    let mut w = World::new(1280.0, 720.0, 1);
    w.units.push(ant(0, 0, 200.0, 300.0));
    w.units.push(ant(1, 1, 1000.0, 300.0));
    assert_eq!(seed(&w.units, 0).len(), 1);
    assert_eq!(seed(&w.units, 1).len(), 1);
    assert_eq!(seed(&w.units, 0)[0].hill.x, 200.0);
    assert_eq!(seed(&w.units, 1)[0].hill.x, 1000.0);
}
