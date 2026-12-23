//! Tests for `specials_apply`, split out to keep the file under 200 lines.

use super::*;

use super::super::specials::BOAR_HEAL_RATE as RATE;
use super::super::terrain::TerrainKind;
use super::super::world::World;
use crate::types::Vec2;

#[test]
fn zombie_bite_infects_and_raises() {
    let mut w = World::new(400.0, 400.0, 7);
    let z = index_of("Zombie");
    let s = index_of("Soldier");
    w.units.push(mk_unit(0, 0, z, Vec2 { x: 100.0, y: 100.0 }));
    w.units.push(mk_unit(1, 1, s, Vec2 { x: 112.0, y: 100.0 }));
    for _ in 0..64 {
        infect(&mut w, 1, 0, super::super::specials::ZOMBIE_INFECT);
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
    // Shallow water: the heal is gated on `depthAt < 0.75` (`:894`), so a small
    // pond whose middle is still the shallow ramp is what heals.
    w.terrains.push(super::super::world::mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        12.0,
    ));
    w.rebuild_water();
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

/// A Grenadier's dropped grenade carries the extracted fuse `0.9` (jittered
/// within `rng.range(0.85, 1.15)`) and a radius-50 blast (`c3e6031:4881, 5098`).
#[test]
fn grenadier_drop_uses_the_extracted_fuse_and_blast() {
    use super::super::specials::{GRENADE_BLAST_RADIUS, GRENADE_FUSE, GRENADE_FUSE_JITTER};
    let mut w = World::new(400.0, 400.0, 7);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Grenadier"),
        Vec2 { x: 200.0, y: 200.0 },
    ));
    // 25% chance: roll up to the drop.
    let mut dropped = false;
    for _ in 0..40 {
        w.projectiles.clear();
        grenadier_death_drop(&mut w, 0);
        if let Some(p) = w.projectiles.first() {
            assert!((p.blast - GRENADE_BLAST_RADIUS).abs() < 1e-6);
            assert!(p.min_falloff > 0.0);
            let lo = GRENADE_FUSE * (1.0 - GRENADE_FUSE_JITTER);
            let hi = GRENADE_FUSE * (1.0 + GRENADE_FUSE_JITTER);
            assert!(
                p.life >= lo && p.life <= hi,
                "fuse {} out of [{lo},{hi}]",
                p.life
            );
            dropped = true;
            break;
        }
    }
    assert!(dropped, "no grenade dropped in 40 rolls");
}

/// A dropped grenade detonates on expiry through the same blast applier the
/// Barrel uses, and never before (`c3e6031:3708-3727`).
#[test]
fn a_grenade_blasts_on_expiry_not_before() {
    let mut w = World::new(400.0, 400.0, 7);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Grenadier"),
        Vec2 { x: 200.0, y: 200.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 210.0, y: 200.0 },
    ));
    // Force a grenade at rest with a known fuse.
    w.projectiles.push(super::super::world::Projectile {
        pos: Vec2 { x: 205.0, y: 200.0 },
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: super::super::specials::GRENADE_BLAST_DAMAGE,
        team: 0,
        alive: true,
        life: 0.05,
        max_life: 0.05,
        blast: super::super::specials::GRENADE_BLAST_RADIUS,
        min_falloff: super::super::specials::GRENADE_MIN_FALLOFF,
        push: super::super::specials::GRENADE_PUSH,
        stun: super::super::specials::GRENADE_STUN,
        noise_radius: super::super::specials::GRENADE_NOISE_RADIUS,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: 0,
        alight: false,
        apex: 0.0,
        shuriken: false,
    });
    let hp0 = w.units[1].hp;
    // One small step: not yet expired, so no damage.
    super::super::projectile_step::projectile_hits(&mut w, 0.01);
    assert_eq!(w.units[1].hp, hp0, "blast fired before the fuse ran out");
    // Past the fuse: it detonates.
    super::super::projectile_step::projectile_hits(&mut w, 0.1);
    assert!(w.units[1].hp < hp0, "grenade never detonated");
    assert!(w.projectiles.is_empty(), "spent grenade should be gone");
}
