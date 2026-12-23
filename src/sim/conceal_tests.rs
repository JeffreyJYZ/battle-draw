//! Concealment through the production pass: steam, water ice, water stealth and
//! a stalking Cheetah, with a non-steam and a dry control for each formula.

use super::test_util::add;
use super::*;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn water_world() -> World {
    let mut w = World::new(400.0, 400.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 200.0, y: 200.0 },
        120.0,
    ));
    w.rebuild_water();
    w
}

#[test]
fn steam_conceals_from_fifty_px_and_merges_with_hidden() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = add(&mut w, "Soldier", 100.0, 100.0);
    w.steam.add(100.0, 100.0, 30.0, 2.0, 0.0);
    w.time = 0.5;
    pass(&mut w, DT);
    assert_eq!(w.units[i].conceal.unseen, STEAM_HIDDEN);
    // A perched body's larger hidden radius is lowered to 50, never raised.
    w.units[i].conceal.hidden = 90.0;
    pass(&mut w, DT);
    assert_eq!(w.units[i].conceal.unseen, STEAM_HIDDEN);
}

#[test]
fn empty_steam_leaves_a_plain_body_unconcealed() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = add(&mut w, "Soldier", 100.0, 100.0);
    pass(&mut w, DT);
    assert_eq!(w.units[i].conceal.unseen, 0.0);
    assert_eq!(w.units[i].conceal.unseen_by_seers, 0.0);
}

#[test]
fn water_stealth_is_the_wet_radius() {
    let mut w = water_world();
    let g = add(&mut w, "Alligator", 200.0, 200.0);
    let p = add(&mut w, "Piranha", 210.0, 200.0);
    pass(&mut w, DT);
    assert_eq!(w.units[g].conceal.unseen, 70.0, "Alligator waterStealth");
    assert_eq!(w.units[p].conceal.unseen, 60.0, "Piranha waterStealth");
}

#[test]
fn a_frozen_aquatic_body_is_all_but_invisible() {
    let mut w = water_world();
    w.terrains.push(mk_terrain(
        TerrainKind::Ice,
        Vec2 { x: 200.0, y: 200.0 },
        60.0,
    ));
    w.rebuild_water();
    let p = add(&mut w, "Piranha", 200.0, 200.0);
    let g = add(&mut w, "Alligator", 200.0, 200.0);
    pass(&mut w, DT);
    assert_eq!(w.units[p].conceal.unseen, FROZEN_HIDDEN);
    // A frozen surface reads as no water under `depthAt`, so the non-aquatic
    // Alligator is not wet there and gets no water stealth.
    assert_eq!(w.units[g].conceal.unseen, 0.0);
}

#[test]
fn a_dry_body_gets_no_water_stealth() {
    let mut w = World::new(400.0, 400.0, 7);
    let g = add(&mut w, "Alligator", 200.0, 200.0);
    pass(&mut w, DT);
    assert_eq!(w.units[g].conceal.unseen, 0.0);
}

fn stalk_world(facing: f32) -> (World, usize) {
    let mut w = World::new(1000.0, 1000.0, 3);
    let c = add(&mut w, "Cheetah", 100.0, 100.0);
    let t = add(&mut w, "Soldier", 200.0, 100.0);
    w.units[c].state = state::ALERT;
    w.units[c].target = Some(t);
    w.units[c].conceal.target_gen = w.units[t].generation;
    w.units[t].facing = facing;
    (w, c)
}

#[test]
fn a_stalking_cheetah_halves_when_the_target_faces_away() {
    let (mut w, c) = stalk_world(0.0);
    pass(&mut w, DT);
    assert_eq!(w.units[c].conceal.unseen, 45.0);
    let (mut w, c) = stalk_world(std::f32::consts::PI);
    pass(&mut w, DT);
    assert_eq!(w.units[c].conceal.unseen, 90.0);
}

#[test]
fn a_wall_floors_a_stalking_cheetah_at_twenty_five() {
    let (mut w, c) = stalk_world(std::f32::consts::PI);
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 150.0, y: 100.0 },
        20.0,
    ));
    pass(&mut w, DT);
    assert_eq!(w.units[c].conceal.unseen, STALK_WALL_MIN);
}
