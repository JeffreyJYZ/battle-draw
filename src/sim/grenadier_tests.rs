//! Production-path pins for the Grenadier launch (`c3e6031.pretty.js:4944-5091`):
//! cluster aim and lead, smoothing gates, exact distance flight, launch gates,
//! spread draw order and the unchanged blast fields.

use super::*;
use crate::sim::attack::attack;
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::projectile::GRENADE_BOUNCES;
use crate::sim::rng::Rng;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world(seed: u64, shooter: Vec2, target: Vec2) -> (World, usize, usize) {
    let mut w = World::new(800.0, 800.0, seed);
    w.units.push(mk_unit(0, 0, index_of("Grenadier"), shooter));
    w.units.push(mk_unit(1, 1, index_of("Giant"), target));
    (w, 0, 1)
}

fn mean(w: &World, i: usize) -> f32 {
    w.units[i].morale
}

/// Launch through `attack` and compare every drawn field against a control
/// RNG replay: this pins the extracted draw order tri, tri, signed, int(4).
fn flown(seed: u64, target_x: f32) -> crate::sim::world::Projectile {
    let (mut w, i, t) = world(
        seed,
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 {
            x: target_x,
            y: 100.0,
        },
    );
    let aim = aim_point(&w, i, t);
    let o = (aim.x - 100.0).det_hypot(aim.y - 100.0);
    let scale = 1.0 - mean(&w, i) + 1.0;
    let spread = (0.07 * o + 4.0) * scale;
    let mut ctrl = Rng::new(seed);
    let h = aim.x + ctrl.tri() * spread;
    let d = aim.y + ctrl.tri() * spread;
    let r = w.units[i].radius;
    let (y, q) = (100.0 + r, 100.0);
    let x = FLIGHT_INTERCEPT + (h - y).det_hypot(d - q) * FLIGHT_SLOPE;
    let damage = 125.0 + 12.0 * ctrl.signed();
    let bounces = ctrl.next_i32_range(0, GRENADE_BOUNCES - 1) as u8;
    attack(&mut w, i, Some(t));
    let p = *w.projectiles.last().expect("no grenade");
    assert!((p.life - x).abs() < 1e-6, "life {} want {x}", p.life);
    assert!((p.max_life - x).abs() < 1e-6);
    assert!((p.vel.x - (h - y) / x).abs() < 1e-6, "vx {}", p.vel.x);
    assert!((p.vel.y - (d - q) / x).abs() < 1e-6, "vy {}", p.vel.y);
    assert_eq!(p.damage, damage);
    assert_eq!(p.bounces, bounces);
    // `c3:5076`: the lob is `0.3 * dist(muzzle, post-spread aim)`.
    let arc = (h - y).det_hypot(d - q);
    assert!(
        (p.apex - 0.3 * arc).abs() < 1e-5,
        "apex {} want {}",
        p.apex,
        0.3 * arc
    );
    assert!((p.pos.x - y).abs() < 1e-6 && (p.pos.y - q).abs() < 1e-6);
    p
}

#[test]
fn flight_time_and_velocity_are_the_distance_model_near_and_far() {
    for target_x in [190.0, 300.0] {
        let p = flown(7, target_x);
        let speed = p.vel.x.det_hypot(p.vel.y);
        assert!((speed - (p.life - FLIGHT_INTERCEPT) / FLIGHT_SLOPE / p.life).abs() < 1e-3);
    }
    assert!(
        flown(7, 300.0).life > flown(7, 190.0).life,
        "far must fly longer"
    );
}

#[test]
fn launch_gates_block_range_heading_and_friendly_congestion() {
    for target_x in [160.0, 340.0] {
        let (mut w, i, t) = world(
            3,
            Vec2 { x: 100.0, y: 100.0 },
            Vec2 {
                x: target_x,
                y: 100.0,
            },
        );
        attack(&mut w, i, Some(t));
        assert!(w.projectiles.is_empty(), "range {target_x} fired");
    }
    let (mut w, i, t) = world(4, Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 300.0, y: 100.0 });
    w.units[i].facing = std::f32::consts::PI;
    attack(&mut w, i, Some(t));
    assert!(w.projectiles.is_empty(), "heading gate did not hold");
    let (mut w, i, t) = world(5, Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 300.0, y: 100.0 });
    w.units.push(mk_unit(
        2,
        0,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 100.0 },
    ));
    attack(&mut w, i, Some(t));
    assert!(w.projectiles.is_empty(), "friendly congestion did not hold");
}

#[test]
fn blast_fields_and_damage_jitter_are_unchanged() {
    let p = flown(9, 300.0);
    assert_eq!((p.blast, p.push, p.stun), (50.0, 220.0, 0.5));
    assert_eq!(p.noise_radius, 380.0);
    assert_eq!(p.min_falloff, 0.2);
    assert!(p.lobbed());
    assert!((p.damage - 125.0).abs() <= 12.0);
}

#[test]
fn the_aim_smoothing_runs_through_the_production_step_path() {
    let (mut w, i, t) = world(11, Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 300.0, y: 100.0 });
    let a1 = aim_point(&w, i, t);
    crate::sim::attack::attack_ctx(&mut w, i, Some(t), 1.0 / 60.0, false);
    assert!(
        (w.units[i].aim.x - a1.x).abs() < 1e-6,
        "first aim not direct"
    );
    w.units[t].pos.y = 140.0;
    let a2 = aim_point(&w, i, t);
    crate::sim::attack::attack_ctx(&mut w, i, Some(t), 0.175, true);
    let k = 0.5;
    assert!(
        (w.units[i].aim.x - (a1.x + (a2.x - a1.x) * k)).abs() < 1e-4,
        "x {:?} {:?} {:?}",
        w.units[i].aim,
        a1,
        a2
    );
    assert!(
        (w.units[i].aim.y - (a1.y + (a2.y - a1.y) * k)).abs() < 1e-4,
        "y {:?} {:?} {:?}",
        w.units[i].aim,
        a1,
        a2
    );
    w.units[t].pos.y = 180.0;
    let a3 = aim_point(&w, i, t);
    crate::sim::attack::attack_ctx(&mut w, i, Some(t), 0.175, false);
    assert!(
        (w.units[i].aim.y - a3.y).abs() < 1e-6,
        "re-entry not direct"
    );
}

#[test]
fn the_grenadier_declares_no_launch_speed() {
    let p = UNIT_DEFS[index_of("Grenadier")]
        .projectile
        .as_ref()
        .unwrap();
    assert_eq!(p.speed, None, "190 is not a launch speed");
    assert_eq!(crate::sim::specials::GRENADE_TOSS_SPEED, 190.0);
}

#[test]
fn a_soldier_keeps_its_block_speed_and_life() {
    let (mut w, i, t) = world(12, Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 300.0, y: 100.0 });
    w.units[i].def = index_of("Soldier");
    w.units[i].ammo = 8.0;
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().unwrap();
    attack(&mut w, i, Some(t));
    let shot = *w.projectiles.last().unwrap();
    let speed = shot.vel.x.det_hypot(shot.vel.y);
    assert!(
        (speed - p.speed_at(200.0)).abs() < 1e-3,
        "soldier speed {speed}"
    );
    assert!((shot.life - p.life_for(230.0, 200.0)).abs() < 1e-4);
}
