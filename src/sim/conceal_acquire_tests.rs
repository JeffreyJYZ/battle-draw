//! Concealment as it reaches the rest of the sim: a lurker's two radii,
//! acquisition's hidden skip, the steam sight block, and the perch hidden
//! values.

use super::*;
use crate::sim::combat;
use crate::sim::stance;
use crate::sim::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain};
use crate::types::Vec2;

use super::test_util::add;

const DT: f32 = 1.0 / 60.0;

#[test]
fn a_lurker_hides_from_most_but_not_from_seers() {
    let mut w = World::new(1000.0, 1000.0, 3);
    let n = add(&mut w, "Necromancer", 400.0, 400.0);
    let mage = add(&mut w, "Mage", 200.0, 400.0);
    let soldier = add(&mut w, "Soldier", 200.0, 400.0);
    w.units[soldier].team = 0;
    pass(&mut w, DT);
    assert_eq!(w.units[n].conceal.unseen, 60.0);
    assert_eq!(w.units[n].conceal.unseen_by_seers, 0.0);
    assert_eq!(combat::nearest_enemy_seen(&w, mage, 500.0), Some(n));
    assert_eq!(combat::nearest_enemy_seen(&w, soldier, 500.0), None);
}

#[test]
fn acquisition_skips_a_hidden_candidate_beyond_its_radius() {
    let mut w = World::new(1000.0, 1000.0, 3);
    let s = add(&mut w, "Soldier", 100.0, 100.0);
    let sniper = add(&mut w, "Sniper", 300.0, 100.0);
    w.units[sniper].conceal.hidden = 90.0;
    pass(&mut w, DT);
    assert_eq!(w.units[sniper].conceal.unseen, 90.0);
    assert_eq!(combat::nearest_enemy_seen(&w, s, 500.0), None);
    // Inside the radius it is noticed again.
    w.units[sniper].pos.x = 150.0;
    assert_eq!(combat::nearest_enemy_seen(&w, s, 500.0), Some(sniper));
}

#[test]
fn deep_steam_blocks_a_target_beyond_fifty_px() {
    let mut w = World::new(1000.0, 1000.0, 3);
    let s = add(&mut w, "Soldier", 100.0, 100.0);
    add(&mut w, "Zombie", 300.0, 100.0);
    w.time = 0.5;
    assert!(step::acquire(&w, s).is_some(), "no steam, no block");
    w.steam.add(200.0, 100.0, 40.0, 2.0, 0.0);
    assert!(w.steam.blocks(100.0, 100.0, 300.0, 100.0, w.time));
    assert_eq!(step::acquire(&w, s), None, "steam did not block");
}

#[test]
fn a_sniper_perch_publishes_ninety_three_fifty_then_zero() {
    let mut w = World::new(400.0, 400.0, 5);
    w.terrains.push(mk_terrain(
        TerrainKind::Tree,
        Vec2 { x: 100.0, y: 100.0 },
        20.0,
    ));
    let i = add(&mut w, "Sniper", 100.0, 100.0);
    w.time = 5.0;
    w.units[i].stance.perch = 1;
    w.units[i].stance.climb = 0.99;
    stance::tick(&mut w, i, None, DT);
    assert_eq!(w.units[i].conceal.hidden, 90.0);
    w.units[i].fired_at = w.time - 0.5;
    stance::tick(&mut w, i, None, DT);
    assert_eq!(w.units[i].conceal.hidden, 350.0, "a fresh shot exposes it");
    w.units[i].fired_at = 0.0;
    w.units[i].stance.climb = 0.2;
    stance::tick(&mut w, i, None, DT);
    assert_eq!(
        w.units[i].conceal.hidden, 0.0,
        "below half way it is exposed"
    );
}

#[test]
fn an_ape_perch_publishes_eighty() {
    let mut w = World::new(400.0, 400.0, 5);
    w.terrains.push(mk_terrain(
        TerrainKind::Tree,
        Vec2 { x: 100.0, y: 100.0 },
        20.0,
    ));
    let i = add(&mut w, "Ape", 100.0, 100.0);
    w.units[i].stance.perch = 1;
    w.units[i].stance.climb = 0.99;
    stance::tick(&mut w, i, None, DT);
    assert_eq!(w.units[i].conceal.hidden, 80.0);
}
