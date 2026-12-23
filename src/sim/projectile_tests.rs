//! The projectile block drives the shot: two brushes differ by their JSON.

use super::*;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::fmath::Det;
use crate::sim::world::{Projectile, World, mk_unit};
use crate::types::Vec2;

fn world_with(shooter: &str) -> (World, usize) {
    let mut w = World::new(1280.0, 720.0, 11);
    w.units.push(mk_unit(
        0,
        0,
        index_of(shooter),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Giant"),
        Vec2 { x: 380.0, y: 300.0 },
    ));
    (w, 0)
}

fn shot(w: &mut World, i: usize) -> &Projectile {
    w.units[i].cooldown = 0.0;
    w.units[i].ammo = 10.0;
    w.units[i].reload = 0.0;
    attack(w, i, Some(1));
    w.projectiles.last().expect("no projectile was fired")
}

/// Drive the Archer's own brain, its production launch path, until an arrow
/// exists. The shared shot no longer runs for an Archer.
fn archer_shot(w: &mut World, i: usize) -> Projectile {
    w.units[i].react_target = Some(1);
    w.units[i].react = 0.0;
    for _ in 0..240 {
        w.tick += 1;
        w.time += 1.0 / 60.0;
        crate::sim::step::step(w, i, Some(1), None, 1.0 / 60.0);
        if let Some(p) = w.projectiles.last() {
            return *p;
        }
    }
    panic!("the Archer brain fired no arrow");
}

fn speed_of(p: &Projectile) -> f32 {
    (p.vel.x * p.vel.x + p.vel.y * p.vel.y).sqrt()
}

fn aim_angle(w: &World) -> f32 {
    (w.units[1].pos.y - w.units[0].pos.y).det_atan2(w.units[1].pos.x - w.units[0].pos.x)
}

/// Two different brushes fire at their own JSON speeds, not one constant.
#[test]
fn each_brush_fires_its_own_json_speed() {
    let (mut w, i) = world_with("Soldier");
    let soldier = speed_of(shot(&mut w, i));
    let (mut w, i) = world_with("Sniper");
    let sniper = speed_of(shot(&mut w, i));
    let json = |name: &str| UNIT_DEFS[index_of(name)].projectile.as_ref().unwrap().speed;
    assert_eq!(soldier, json("Soldier").unwrap());
    assert_eq!(sniper, json("Sniper").unwrap());
    // The Grenadier declares no launch speed: 190 is the blast's tossSpeed.
    assert_eq!(json("Grenadier"), None);
    assert!(sniper > soldier, "one speed for all");
}

/// Spread is read too: a block that declares it scatters the angle, one that
/// does not fires straight at the aim.
#[test]
fn spread_comes_from_the_block() {
    let (mut w, i) = world_with("Soldier");
    let aim = aim_angle(&w);
    let mut deviated = false;
    for _ in 0..20 {
        let angle = {
            let v = shot(&mut w, i);
            v.vel.y.det_atan2(v.vel.x)
        };
        if (angle - aim).abs() > 1e-6 {
            deviated = true;
        }
    }
    assert!(deviated, "Soldier spread 0.16 never moved the angle");

    // The Archer no longer takes the shared shot: its own brain scatters
    // around its aim (`archer_shot::fire`), pinned by
    // `archer::shot_tests::the_launch_reproduces_the_bundle_exactly`.
}

/// The Archer's arrow damage is a bundle code constant, not a JSON field: it
/// must not fall to zero now that the block drives the shot.
#[test]
fn the_archers_code_constant_damage_survives() {
    let (mut w, i) = world_with("Archer");
    let d = archer_shot(&mut w, i).damage;
    assert!(
        (45.0 - 6.0..=45.0 + 6.0).contains(&d),
        "archer arrow damage {d}"
    );
}

/// The blast radius the Grenadier's block declares rides on the projectile.
#[test]
fn blast_radius_comes_from_the_block() {
    let (mut w, i) = world_with("Grenadier");
    assert_eq!(shot(&mut w, i).blast, 50.0);
    let (mut w, i) = world_with("Soldier");
    assert_eq!(shot(&mut w, i).blast, 0.0);
}

/// The Archer's speed is the bundle's `distance / (A + distance*S)` line
/// (`c3:22379`, `A = 0.45`, `S = 1/520`), at any distance, with no 400 fallback.
#[test]
fn the_archers_speed_is_the_extracted_arrow_line() {
    use crate::sim::projectile_def::{ARCHER_SPEED_INTERCEPT, ARCHER_SPEED_SLOPE};
    let (mut w, i) = world_with("Archer");
    let p = UNIT_DEFS[index_of("Archer")].projectile.as_ref().unwrap();
    for d in [100.0f32, 340.0] {
        let expect = d / (ARCHER_SPEED_INTERCEPT + d * ARCHER_SPEED_SLOPE);
        assert!(
            (p.speed_at(d) - expect).abs() < 1e-4,
            "{d}: {}",
            p.speed_at(d)
        );
    }
    // And the launched arrow's speed is the same line at its own flown
    // distance: `k = A + dist*S` is the life, so `speed * life` is `dist`.
    let v = archer_shot(&mut w, i);
    let speed = speed_of(&v);
    assert!((speed - p.speed_at(speed * v.life)).abs() < 1e-3);
}

/// A shot raises the noise layer at the shooter (`c3:11493`), and the noise
/// decays at its own 1.5 s half-life (`c3:13041`).
#[test]
fn a_shot_raises_noise_that_halves_in_one_and_a_half_seconds() {
    use crate::sim::fear::NOISE_HALF_LIFE;
    let (mut w, i) = world_with("Soldier");
    let at = w.units[0].pos;
    shot(&mut w, i);
    let n0 = w.records.fear.sample_noise(at.x, at.y);
    assert!(n0 > 0.0, "the shot raised no noise");
    w.records.fear.decay(NOISE_HALF_LIFE);
    let n1 = w.records.fear.sample_noise(at.x, at.y);
    assert!((n1 - n0 * 0.5).abs() < 1e-4, "{n1} is not half of {n0}");
}

/// The extracted movement penalty (`c3:12953`, Soldier 0.8): spread grows with
/// speed over walk speed, and with lost morale.
#[test]
fn a_moving_shooter_scatters_more() {
    let s = UNIT_DEFS[index_of("Soldier")].projectile.as_ref().unwrap();
    let walk = UNIT_DEFS[index_of("Soldier")].walk_speed.unwrap();
    assert!((s.spread_scale(1.0, 0.0, walk) - 1.0).abs() < 1e-6);
    assert!((s.spread_scale(1.0, walk, walk) - 1.8).abs() < 1e-6);
    assert!((s.spread_scale(0.5, 0.0, walk) - 1.6).abs() < 1e-6);
}

/// The Mage block is a plasma bolt: radius 30 blast, push 170, stun 0.3,
/// noise 200 (`c3:19127-19136`).
#[test]
fn the_mage_block_carries_its_plasma_burst() {
    let (mut w, i) = world_with("Mage");
    let p = shot(&mut w, i);
    assert!(p.plasma);
    assert_eq!(p.blast, 30.0);
    assert_eq!(p.push, 170.0);
    assert_eq!(p.stun, 0.3);
    assert_eq!(p.noise_radius, 200.0);
}

/// A magazine empties and reloads from the block's own numbers.
#[test]
fn magazine_and_reload_come_from_the_block() {
    let (mut w, i) = world_with("Soldier");
    let mag = UNIT_DEFS[index_of("Soldier")]
        .projectile
        .as_ref()
        .unwrap()
        .magazine();
    w.units[i].ammo = 1.0;
    w.units[i].cooldown = 0.0;
    attack(&mut w, i, Some(1));
    assert_eq!(w.units[i].ammo, 0.0);
    // The next call starts a reload instead of firing.
    w.units[i].cooldown = 0.0;
    w.projectiles.clear();
    attack(&mut w, i, Some(1));
    assert!(w.projectiles.is_empty(), "fired on an empty magazine");
    assert!(w.units[i].reload > 0.0, "no reload started");
    // It ends after the block's reload time and refills the magazine.
    for _ in 0..600 {
        tick_reload(&mut w, i, 1.0 / 60.0);
    }
    assert_eq!(w.units[i].reload, 0.0);
    assert_eq!(w.units[i].ammo, mag);
}
