//! Tests for `specials_apply`, split out to keep the file under 200 lines.

use super::*;

use super::super::specials::BOAR_HEAL_RATE as RATE;
use super::super::terrain::TerrainKind;
use super::super::world::World;
use super::*;
use crate::types::Vec2;

#[test]
fn zombie_bite_infects_and_raises() {
    let mut w = World::new(400.0, 400.0, 7);
    let z = index_of("Zombie");
    let s = index_of("Soldier");
    w.units.push(mk_unit(0, 0, z, Vec2 { x: 100.0, y: 100.0 }));
    w.units.push(mk_unit(1, 1, s, Vec2 { x: 112.0, y: 100.0 }));
    for _ in 0..64 {
        infect(&mut w, 1, 0);
        if w.units[1].infection > 0.0 {
            break;
        }
    }
    assert!(w.units[1].infection > 0.0, "no infection in 64 rolls");
    w.units[1].hp = 0.0;
    w.units[1].alive = false;
    let before = w.units.len();
    raise_if_infected(&mut w, 1);
    assert_eq!(w.units.len(), before + 1);
    assert_eq!(w.units[before].team, 0);
    assert_eq!(w.units[before].def, z);
}

#[test]
fn slime_splits_once_per_generation_and_halves() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Slime"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let hp0 = w.units[0].max_hp;
    w.units[0].hp = hp0 * 0.4;
    let before = w.units.len();
    split_slime(&mut w, 0);
    assert_eq!(w.units.len(), before + 1);
    assert_eq!(w.units[0].split, 1);
    assert!((w.units[0].max_hp - hp0 * 0.5).abs() < 1e-3);
    w.units[0].hp = w.units[0].max_hp;
    split_slime(&mut w, 0);
    assert_eq!(w.units.len(), before + 1, "above half must not split");
}

#[test]
fn boar_heals_only_in_water_below_the_gate() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Boar"), Vec2 { x: 100.0, y: 100.0 }));
    let max = w.units[0].max_hp;
    w.units[0].hp = max * 0.5;
    water_heal(&mut w, 0, 1.0);
    assert_eq!(w.units[0].hp, max * 0.5, "dry: no heal");
    w.terrains.push(super::super::world::mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        40.0,
    ));
    water_heal(&mut w, 0, 1.0);
    assert!((w.units[0].hp - (max * 0.5 + RATE)).abs() < 1e-3);
    w.units[0].hp = max * 0.9;
    water_heal(&mut w, 0, 1.0);
    assert_eq!(w.units[0].hp, max * 0.9, "at the gate: no heal");
}

#[test]
fn barrel_death_blasts_nearby_units() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let hp0 = w.units[0].hp;
    barrel_death(&mut w, Vec2 { x: 108.0, y: 100.0 });
    assert!(w.units[0].hp < hp0, "no blast damage");
}

#[test]
fn peel_slip_stuns_and_reverses() {
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 10.0, y: 10.0 });
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    peel_slip(&mut u);
    assert!(u.stun >= 0.9);
    assert!(u.vel.x < 0.0);
}

#[test]
fn soldier_has_no_special() {
    assert_eq!(
        super::super::specials::special_for("Soldier"),
        super::super::specials::Special::None
    );
}
