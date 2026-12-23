//! Arrow shield-block sound (`c3:3898-3904`, `:3899`): a shield-facing arrow
//! queues `Block`, not the bullet path's `Ricochet` (`c3:6401`). An unblocked
//! arrow keeps `ArrowHit`, and a shield-facing bullet keeps `Ricochet`.
//! Fail-on-old: the old arrow arm emitted `Ricochet`, so the blocked case is red
//! while both controls stay green.

use super::step;
use crate::sim::defs::index_of;
use crate::sim::projectile::Projectile;
use crate::sim::projectile_step::projectile_hits;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DAMAGE: f32 = 2.0;

fn field() -> World {
    World::new(800.0, 600.0, 3)
}

/// Facing 0.0 makes the Roman face +x, so a shooter at x = 150 is in its arc
/// (`damage::shield_block`, `c3:11028-11040`).
fn roman_and_shooter(w: &mut World, shooter: &str) {
    w.units.push(mk_unit(
        0,
        0,
        index_of(shooter),
        Vec2 { x: 150.0, y: 100.0 },
    ));
    let mut roman = mk_unit(1, 1, index_of("Roman"), Vec2 { x: 100.0, y: 100.0 });
    roman.facing = 0.0;
    w.units.push(roman);
}

fn shot(pos: Vec2, vel: Vec2, life: f32, owner: i32) -> Projectile {
    Projectile {
        pos,
        vel,
        damage: DAMAGE,
        team: 0,
        alive: true,
        life,
        max_life: life,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

fn heard(w: &World, from: u64, kind: &str) -> usize {
    (from..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some(kind))
        .count()
}

#[test]
fn a_shield_facing_arrow_sounds_block_not_ricochet() {
    let mut w = field();
    roman_and_shooter(&mut w, "Archer");
    let from = w.sounds.written();
    w.projectiles.push(shot(
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 { x: 1.0, y: 0.0 },
        0.01,
        0,
    ));
    step(&mut w, 0, 0.02);
    assert_eq!(heard(&w, from, "Block"), 1, "blocked arrow lost its Block");
    assert_eq!(
        heard(&w, from, "Ricochet"),
        0,
        "arrow played the bullet sound"
    );
    assert!(!w.projectiles[0].alive, "the arrow never landed");
}

#[test]
fn a_shield_facing_bullet_keeps_ricochet() {
    let mut w = field();
    roman_and_shooter(&mut w, "Soldier");
    let from = w.sounds.written();
    w.projectiles.push(shot(
        Vec2 { x: 150.0, y: 100.0 },
        Vec2 { x: -300.0, y: 0.0 },
        10.0,
        0,
    ));
    projectile_hits(&mut w, 0.2);
    assert_eq!(heard(&w, from, "Ricochet"), 1, "bullet lost its Ricochet");
    assert_eq!(heard(&w, from, "Block"), 0, "bullet played the arrow sound");
}

#[test]
fn an_unblocked_arrow_keeps_arrow_hit() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Archer"),
        Vec2 { x: 150.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let from = w.sounds.written();
    w.projectiles.push(shot(
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 { x: 1.0, y: 0.0 },
        0.01,
        0,
    ));
    step(&mut w, 0, 0.02);
    assert_eq!(
        heard(&w, from, "ArrowHit"),
        1,
        "unblocked arrow lost ArrowHit"
    );
    assert_eq!(heard(&w, from, "Block"), 0, "unshielded hit named Block");
    assert_eq!(
        heard(&w, from, "Ricochet"),
        0,
        "unshielded hit named Ricochet"
    );
}

#[test]
fn an_unblocked_bullet_keeps_bullet_hit() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 150.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let from = w.sounds.written();
    w.projectiles.push(shot(
        Vec2 { x: 150.0, y: 100.0 },
        Vec2 { x: -300.0, y: 0.0 },
        10.0,
        0,
    ));
    projectile_hits(&mut w, 0.2);
    assert_eq!(
        heard(&w, from, "BulletHit"),
        1,
        "unblocked bullet lost BulletHit"
    );
    assert_eq!(
        heard(&w, from, "Ricochet"),
        0,
        "unblocked bullet named Ricochet"
    );
}

#[test]
fn a_zero_penetration_shot_from_a_ninja_keeps_the_bullet_sound() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Ninja"),
        Vec2 { x: 150.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let from = w.sounds.written();
    let mut p = shot(
        Vec2 { x: 150.0, y: 100.0 },
        Vec2 { x: -300.0, y: 0.0 },
        10.0,
        0,
    );
    // Both non-identities at once: zero penetration and a live Ninja owner.
    p.penetration = 0.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.2);
    assert_eq!(
        heard(&w, from, "ArrowHit"),
        0,
        "a plain shot rang as a shuriken"
    );
    assert_eq!(
        heard(&w, from, "BulletHit"),
        1,
        "a plain shot lost its bullet hit"
    );
}
