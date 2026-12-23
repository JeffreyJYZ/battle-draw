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
            (FLAME_SPEED_BASE * FLAME_ROLL_LO..FLAME_SPEED_BASE * FLAME_ROLL_HI).contains(&speed),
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

#[test]
fn the_json_row_pins_the_exact_closure_values() {
    let d = &UNIT_DEFS[index_of("Flamethrower")];
    assert_eq!(d.attack_cooldown_s, Some(1.0 / 30.0), "Ae = 1/30");
    assert_eq!(d.attack_cooldown_jitter, None, "no jitter value");
    assert_eq!(d.damage_per_hit, Some(2.0), "c3:4860");
    let p = d.projectile.as_ref().expect("block");
    assert_eq!(p.speed, Some(300.0), "c3:4850");
    assert_eq!(p.flame_life, Some(0.5), "c3:4859");
    assert_eq!(p.spread, Some(0.22), "c3:4849");
    assert_eq!(p.aim_tolerance, Some(0.3), "c3:4848");
    assert_eq!(p.ammo, Some(90.0), "c3:4810");
    assert_eq!(p.reload_s, Some(2.2), "c3:4847");
}

/// The shared gun control: `fire` keeps its jitter draw, its 0.4 noise splat and
/// its launch pose (`c3:11493-11496`, `N` `:12956`).
#[test]
fn a_soldier_shot_keeps_its_jitter_draw_noise_and_pose() {
    let mut w = World::new(800.0, 800.0, 21);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Giant"),
        Vec2 { x: 300.0, y: 100.0 },
    ));
    let p = UNIT_DEFS[w.units[0].def].projectile.clone().expect("block");
    let cd = UNIT_DEFS[w.units[0].def].attack_cooldown_s.unwrap();
    let jitter = UNIT_DEFS[w.units[0].def].attack_cooldown_jitter.unwrap();
    let mut expect = w.rng.clone();
    expect.tri();
    expect.signed();
    let cooldown_draw = expect.next_f32();
    fire(&mut w, 0, 1, &p, cd);
    assert_eq!(w.units[0].stance.attack, 1.0, "a shared shot takes no pose");
    assert!(
        (w.units[0].cooldown - (cd + cooldown_draw * jitter)).abs() < 1e-5,
        "shared cooldown jitter draw lost: {}",
        w.units[0].cooldown
    );
    assert_eq!(w.rng.next_f32(), expect.next_f32(), "shared draw order");
    let mut c = World::new(800.0, 800.0, 21);
    // The Soldier's own block noise radius, read off `unit-stats.json`.
    c.records.fear.splat_noise(100.0, 100.0, 0.4, 260.0);
    assert_eq!(
        w.records.fear.sample_noise(100.0, 100.0),
        c.records.fear.sample_noise(100.0, 100.0)
    );
}
