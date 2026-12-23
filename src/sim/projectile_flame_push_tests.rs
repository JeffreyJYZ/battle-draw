//! Deterministic proof of the two remaining `c3:3644-3655` push-arm fixes.
//!
//! The fixture is a synthetic alight flame (the Dragon's fireball, `c3:1986`,
//! or a kindled Archer's arrow, `:22397`; the Flamethrower closure never sets
//! `alight`, `:12708`), because the push exists only on the alight arm. The
//! bundle gates its push on `u.hp[n] > 0` (`c3:3647`) and pushes
//! `0.35 * damage` unscaled (`c3:3653`), discarding `B.h`'s shield-scaled
//! return at `c3:3644`. Expected values are local constants, not production
//! ones, so these tests go red when either behaviour regresses.

use super::apply_alight_push;
use super::step;
use crate::sim::defs::index_of;
use crate::sim::motion::motion_for;
use crate::sim::projectile::Projectile;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// Bundle literals (`c3:3653`, `c3:3647`), independent of production.
const BUNDLE_PUSH: f32 = 0.35;
const ORIGINAL_DAMAGE: f32 = 2.0;
const LIVE_HP: f32 = 30.0;
const DEAD_TARGET_HP: f32 = 1.0;
const SHIELD_BLOCKED: f32 = 0.5;
const DT: f32 = 0.2;
const EPS: f32 = 1.0e-4;

fn shot() -> Projectile {
    Projectile {
        pos: Vec2 { x: 100.0, y: 100.0 },
        vel: Vec2 { x: 800.0, y: 0.0 },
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

fn ant(w: &mut World, hp: f32) {
    let mut u = mk_unit(0, 1, index_of("Ant"), Vec2 { x: 140.0, y: 100.0 });
    u.hp = hp;
    w.units.push(u);
}

fn push_speed() -> f32 {
    BUNDLE_PUSH * ORIGINAL_DAMAGE / motion_for(index_of("Ant")).mass.max(0.25)
}

/// `c3:3647`: the hit kills this Ant, so it must keep its pre-hit velocity.
#[test]
fn a_body_killed_by_the_hit_is_not_pushed() {
    let mut w = field();
    ant(&mut w, DEAD_TARGET_HP);
    w.projectiles.push(shot());
    step(&mut w, 0, DT);
    assert_eq!(w.units[0].hp, 0.0, "target survived the lethal flame hit");
    assert!(!w.units[0].alive, "target was not marked dead");
    assert!(
        w.units[0].vel.x.abs() < EPS,
        "dead body was pushed: {}",
        w.units[0].vel.x
    );
    assert!(
        w.units[0].vel.y.abs() < EPS,
        "dead body had a y push: {}",
        w.units[0].vel.y
    );
}

/// A surviving Ant still gets the full bundle push (`c3:3648-3655`).
#[test]
fn a_surviving_body_gets_the_exact_unscaled_push() {
    let mut w = field();
    ant(&mut w, LIVE_HP);
    w.projectiles.push(shot());
    step(&mut w, 0, DT);
    assert!(w.units[0].hp > 0.0, "control target died");
    let expected = push_speed();
    assert!(
        (w.units[0].vel.x - expected).abs() < EPS,
        "live push {}, expected {expected}",
        w.units[0].vel.x
    );
    assert!(
        w.units[0].vel.y.abs() < EPS,
        "push had a y component {}",
        w.units[0].vel.y
    );
}

/// `c3:3644` discards the shield-scaled return, so a `blocked < 1` factor
/// must not shrink the push (`c3:3653`). No shipped def is both flammable and
/// shielded, so this direct fixture is the only reachable way to exercise the
/// factor the port used to apply.
#[test]
fn shield_blocked_factor_does_not_scale_the_push() {
    let mut w = field();
    ant(&mut w, LIVE_HP);
    apply_alight_push(
        &mut w,
        0,
        Vec2 { x: 800.0, y: 0.0 },
        ORIGINAL_DAMAGE,
        SHIELD_BLOCKED,
    );
    let expected = push_speed();
    assert!(
        (w.units[0].vel.x - expected).abs() < EPS,
        "blocked push {}, expected unscaled {expected}",
        w.units[0].vel.x
    );
    assert!(
        w.units[0].vel.y.abs() < EPS,
        "push had a y component {}",
        w.units[0].vel.y
    );
}
