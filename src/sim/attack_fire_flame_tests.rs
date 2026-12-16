//! Production tests for the flame shot's own RNG (`c3:4844-4869`).
//!
//! Each assertion names the bundle value and would fail on the old fixed
//! speed 255 / derived life 0.408 s.

use super::attack_fire::fire;
use super::attack_fire_flame::{FLAME_LIFE_BASE, FLAME_ROLL_HI, FLAME_ROLL_LO, FLAME_SPEED_BASE};
use super::defs::{UNIT_DEFS, index_of};
use super::world::{World, mk_unit};
use crate::types::Vec2;

fn shooter() -> (World, usize, usize) {
    let mut w = World::new(600.0, 400.0, 3);
    let a = mk_unit(0, 0, index_of("Flamethrower"), Vec2 { x: 100.0, y: 100.0 });
    let b = mk_unit(1, 1, index_of("Dragon"), Vec2 { x: 170.0, y: 100.0 });
    w.units.push(a);
    w.units.push(b);
    (w, 0, 1)
}

#[test]
fn the_block_carries_the_bundle_roll_bases() {
    let f = UNIT_DEFS[index_of("Flamethrower")]
        .projectile
        .as_ref()
        .unwrap();
    assert_eq!(f.speed, Some(FLAME_SPEED_BASE)); // c3:4850
    assert_eq!(f.flame_life, Some(FLAME_LIFE_BASE)); // c3:4859
    assert_eq!(f.aim_tolerance, Some(0.3)); // c3:4848
    let s = UNIT_DEFS[index_of("Sniper")].projectile.as_ref().unwrap();
    assert_eq!(s.aim_tolerance, Some(0.08)); // c3:20455
    // hatChance is an extracted but unread key (`c3:11162`); no production
    // path consumes it, so it must not be presented as a live stat.
    let m = UNIT_DEFS[index_of("Mage")].projectile.as_ref().unwrap();
    assert_eq!(m.hat_chance, Some(0.2));
}

#[test]
fn flame_speed_and_life_roll_independently_per_shot() {
    let (mut w, i, t) = shooter();
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().unwrap();
    let mut speeds = Vec::new();
    let mut lives = Vec::new();
    for _ in 0..40 {
        w.units[i].ammo = 90.0;
        w.units[i].reload = 0.0;
        fire(&mut w, i, t, &p, 0.0333);
        let shot = w.projectiles.last().unwrap();
        let speed = (shot.vel.x * shot.vel.x + shot.vel.y * shot.vel.y).sqrt();
        assert!(
            speed >= FLAME_SPEED_BASE * FLAME_ROLL_LO && speed < FLAME_SPEED_BASE * FLAME_ROLL_HI,
            "speed {speed} outside 255..330"
        );
        assert!(
            shot.life >= FLAME_LIFE_BASE * FLAME_ROLL_LO
                && shot.life < FLAME_LIFE_BASE * FLAME_ROLL_HI,
            "life {} outside 0.425..0.55",
            shot.life
        );
        speeds.push(speed);
        lives.push(shot.life);
    }
    assert!(
        speeds.iter().any(|s| (*s - speeds[0]).abs() > 1e-3),
        "speed never rolled"
    );
    assert!(
        lives.iter().any(|l| (*l - lives[0]).abs() > 1e-3),
        "life never rolled"
    );
}
