//! Swept bullet hit push and `d >= 50` stun (`c3:6389-6395`), driven through
//! production `projectile_hits`. `B.p` is `et` at `c3:11236-11242`: shove along
//! the shot by `push / max(0.25, mass)`, raise stun by `max`, and return early
//! when `climb > 0`. Every expected value is an independent local transcription
//! of those bundle numbers, so this module compiles against the pre-fix tree.

use super::defs::index_of;
use super::projectile::Projectile;
use super::projectile_step::projectile_hits;
use super::world::{World, mk_unit};
use crate::types::Vec2;

/// `d >= 50 ? 0.22 * l : 0` (`c3:6395`).
const STUN_DAMAGE: f32 = 50.0;
const STUN_MULT: f32 = 0.22;
/// Roman `block` (`c3:5549`), so `l = 1 - block = 0.35`.
const ROMAN_BLOCK: f32 = 0.65;
const ROMAN_MASS: f32 = 1.4;
/// Victim centre and the shot's swept segment: 200 px along +x in 0.5 s.
const VICTIM: Vec2 = Vec2 { x: 400.0, y: 300.0 };
const FROM: Vec2 = Vec2 { x: 300.0, y: 300.0 };
const ATTACKER: Vec2 = Vec2 { x: 300.0, y: 300.0 };
/// In front of the Roman's +x facing, so `shield_block` returns the block.
const SHIELDED_ATTACKER: Vec2 = Vec2 { x: 500.0, y: 300.0 };
const DT: f32 = 0.5;

fn shot(damage: f32) -> Projectile {
    Projectile {
        pos: FROM,
        vel: Vec2 { x: 400.0, y: 0.0 },
        damage,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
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
        owner: 1,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

fn world_with(def: &str, attacker: Vec2, climb: f32) -> World {
    let mut w = World::new(800.0, 600.0, 1);
    let mut victim = mk_unit(0, 1, index_of(def), VICTIM);
    victim.hp = 1000.0;
    victim.max_hp = 1000.0;
    victim.stance.climb = climb;
    w.units.push(victim);
    w.units.push(mk_unit(1, 0, index_of("Soldier"), attacker));
    w
}

/// Fire one non-plasma, `blast = 0` shot and return the victim's velocity and
/// stun. The hit assertion stops a fixture that never reaches the production
/// hit arm from passing as a zero-push control.
fn fire(damage: f32, def: &str, attacker: Vec2, climb: f32) -> (f32, f32, f32) {
    let mut w = world_with(def, attacker, climb);
    let hp0 = w.units[0].hp;
    w.projectiles.push(shot(damage));
    projectile_hits(&mut w, DT);
    assert!(w.units[0].hp < hp0, "bullet never hit the victim");
    (w.units[0].vel.x, w.units[0].vel.y, w.units[0].stun)
}

#[test]
fn heavy_bullet_pushes_and_stuns() {
    let (vx, vy, stun) = fire(70.0, "Soldier", ATTACKER, 0.0);
    assert!((vx - 70.0).abs() < 1e-4, "push {vx}, want 70");
    assert!(vy.abs() < 1e-4, "lateral push {vy}");
    assert!((stun - STUN_MULT).abs() < 1e-6, "stun {stun}");
}

#[test]
fn light_bullet_pushes_without_stun() {
    let (vx, _, stun) = fire(30.0, "Soldier", ATTACKER, 0.0);
    assert!((vx - 30.0).abs() < 1e-4, "push {vx}, want 30");
    assert_eq!(stun, 0.0, "a 30-damage shot stunned the victim");
}

#[test]
fn stun_threshold_is_inclusive_at_fifty() {
    let (_, _, at) = fire(STUN_DAMAGE, "Soldier", ATTACKER, 0.0);
    let (_, _, below) = fire(STUN_DAMAGE - 0.01, "Soldier", ATTACKER, 0.0);
    assert!((at - STUN_MULT).abs() < 1e-6, "stun at 50 {at}");
    assert_eq!(below, 0.0, "stun just below 50 {below}");
}

#[test]
fn shield_scales_push_and_stun_by_blocked() {
    let blocked = 1.0 - ROMAN_BLOCK;
    let (vx, _, stun) = fire(70.0, "Roman", SHIELDED_ATTACKER, 0.0);
    let want = 70.0 * blocked / ROMAN_MASS;
    assert!((vx - want).abs() < 1e-4, "push {vx}, want {want}");
    assert!(
        (stun - STUN_MULT * blocked).abs() < 1e-6,
        "stun {stun}, want {}",
        STUN_MULT * blocked
    );
}

#[test]
fn climbing_body_takes_damage_but_no_push_or_stun() {
    let (vx, vy, stun) = fire(70.0, "Soldier", ATTACKER, 1.0);
    assert_eq!(vx, 0.0, "a climbing body was pushed");
    assert_eq!(vy, 0.0, "a climbing body was pushed sideways");
    assert_eq!(stun, 0.0, "a climbing body was stunned");
}
