//! Deterministic proof of the alight hit arms (`c3:3644-3655`, `c3:3661`).
//!
//! The fixture is a synthetic alight projectile: the bundle sets `alight` on
//! the Dragon's fireball (`c3:1986`) and on a kindled Archer's arrow (`:22397`),
//! while the Flamethrower closure never does (spawn default 0, `:12708`). A
//! hit therefore halves, not zeroes, the flame's damage. The first body takes
//! full damage, later bodies take half, quarter, and so on. The non-alight arm
//! is proven in `projectile_flame_non_alight_tests.rs`.

use super::{ALIGHT_PUSH, step};
use crate::sim::defs::index_of;
use crate::sim::motion::motion_for;
use crate::sim::projectile::Projectile;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// The bundle's post-hit alight multiplier (`c3:3661`).
const ALIGHT_HIT_FACTOR: f32 = 0.5;
const ORIGINAL_DAMAGE: f32 = 2.0;
const DT: f32 = 0.2;

fn shot(vel: f32) -> Projectile {
    Projectile {
        pos: Vec2 { x: 100.0, y: 100.0 },
        vel: Vec2 { x: vel, y: 0.0 },
        damage: ORIGINAL_DAMAGE,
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
        owner: -1,
        alight: true,
        apex: 0.0,
        shuriken: false,
    }
}

fn field() -> World {
    World::new(800.0, 600.0, 3)
}

fn ant(w: &mut World, id: u32, x: f32) {
    w.units
        .push(mk_unit(id, 1, index_of("Ant"), Vec2 { x, y: 100.0 }));
}

/// One hit halves the flame's damage; the first body still takes the full hit,
/// and the target need not be burning (the implicit alight flag belongs to the
/// projectile, not the body).
#[test]
fn flame_halves_damage_after_first_body() {
    let mut w = field();
    ant(&mut w, 0, 140.0);
    let hp = w.units[0].hp;
    w.projectiles.push(shot(800.0));
    step(&mut w, 0, DT);
    assert!(
        (w.projectiles[0].damage - ORIGINAL_DAMAGE * ALIGHT_HIT_FACTOR).abs() < 1e-6,
        "alight flame did not halve damage: {}",
        w.projectiles[0].damage
    );
    assert!(
        (hp - w.units[0].hp - ORIGINAL_DAMAGE).abs() < 1e-6,
        "first body did not take full damage: {}",
        hp - w.units[0].hp
    );
}

/// A second body in the flame's path is hurt at half damage; the nearer body
/// takes the larger, full hit. Both stay alive so their HP deltas are exact.
#[test]
fn flame_hurts_a_second_body_at_half_damage() {
    let mut w = field();
    ant(&mut w, 0, 140.0);
    ant(&mut w, 1, 188.0);
    let near_hp = w.units[0].hp;
    let far_hp = w.units[1].hp;
    w.projectiles.push(shot(800.0));
    step(&mut w, 0, DT);
    step(&mut w, 0, DT);
    let near_loss = near_hp - w.units[0].hp;
    let far_loss = far_hp - w.units[1].hp;
    assert!(
        (near_loss - ORIGINAL_DAMAGE).abs() < 1e-6,
        "near body lost {near_loss}, expected {ORIGINAL_DAMAGE}"
    );
    assert!(
        (far_loss - ORIGINAL_DAMAGE * ALIGHT_HIT_FACTOR).abs() < 1e-6,
        "far body lost {far_loss}, expected half"
    );
    assert!(
        near_loss > far_loss,
        "near body did not take the larger hit"
    );
}

/// A non-flammable body is untouched and does not spend the flame's damage.
#[test]
fn flame_does_not_spend_damage_on_nonflammable_body() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        1,
        index_of("Dragon"),
        Vec2 { x: 140.0, y: 100.0 },
    ));
    let hp = w.units[0].hp;
    w.projectiles.push(shot(800.0));
    step(&mut w, 0, DT);
    assert_eq!(w.units[0].hp, hp, "a non-flammable body took flame damage");
    assert_eq!(
        w.projectiles[0].damage, ORIGINAL_DAMAGE,
        "a miss spent the flame's damage"
    );
}

/// Drive one flame hit on a single Ant and return the Ant's velocity after.
fn vel_after_hit(burning: f32) -> Vec2 {
    let mut w = field();
    ant(&mut w, 0, 140.0);
    w.units[0].burning = burning;
    w.projectiles.push(shot(800.0));
    step(&mut w, 0, DT);
    w.units[0].vel
}

/// The bundle's alight push (`B.p`, `c3:3648-3655`) is `0.35 * damage` along
/// the flame's velocity, divided by the target's mass (`c3:11236-11243`).
fn assert_alight_push(vel: Vec2) {
    let mass = motion_for(index_of("Ant")).mass.max(0.25);
    let expected = ALIGHT_PUSH * ORIGINAL_DAMAGE / mass;
    let (vx, vy) = (vel.x, vel.y);
    assert!(
        (vx - expected).abs() < 1e-3,
        "push magnitude {vx}, expected {expected}"
    );
    assert!(vy.abs() < 1e-6, "push had a y component {vy}");
}

/// The old predicate's false case: a non-burning target is still pushed,
/// because the bundle gates on the projectile's `alight`, not the target's
/// burning state (`c3:3644-3655`, `c3:1986`).
#[test]
fn non_burning_ant_is_pushed_by_alight_flame() {
    assert_alight_push(vel_after_hit(0.0));
}

/// The old predicate's true case stays pushed after the fix; both target
/// burning states now agree with the always-alight projectile.
#[test]
fn burning_ant_is_pushed_by_alight_flame() {
    assert_alight_push(vel_after_hit(1.0));
}
