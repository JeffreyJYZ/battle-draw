//! The projectile step: wall bounces, penetration, plasma bursts and expiry.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::explosion::{self, Blast};
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

fn shot(pos: Vec2, vel: Vec2) -> Projectile {
    Projectile {
        pos,
        vel,
        damage: 100.0,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 50.0,
        min_falloff: 0.2,
        push: 220.0,
        stun: 0.5,
        noise_radius: 380.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: -1,
    }
}

/// Extracted grenade wall bounce (`c3:3721-3722`): both velocity components
/// reverse and keep half their speed, and the body stays where it was.
#[test]
fn a_lobbed_projectile_bounces_off_a_wall_at_half_speed() {
    let mut w = World::new(800.0, 600.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 300.0, y: 300.0 },
        14.0,
    ));
    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 190.0, y: 0.0 }));
    // 0.55 s at 190 px/s puts the next point at x = 304.5, inside the wall box.
    projectile_hits(&mut w, 0.55);
    let p = &w.projectiles[0];
    assert!(p.alive, "a bouncing grenade must survive");
    assert_eq!(p.pos.x, 200.0, "it moved into the wall");
    assert!(
        (p.vel.x + 190.0 * WALL_RESTITUTION).abs() < 1e-4,
        "{}",
        p.vel.x
    );
}

/// A bullet has no wall bounce: the wall stops it (`c3:3663`).
#[test]
fn a_bullet_stops_at_a_wall() {
    let mut w = World::new(800.0, 600.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 300.0, y: 300.0 },
        14.0,
    ));
    let mut p = shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 0.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.17);
    assert!(w.projectiles.is_empty(), "bullet survived the wall");
}

/// Extracted penetration (`c3:3542-3543`, `:6362`): a pen-3 shot passes two
/// density-1 bodies (damage 100 then 50) and stops on the third for 50.
#[test]
fn penetration_passes_two_bodies_and_stops_on_the_third() {
    let mut w = World::new(800.0, 600.0, 7);
    let giant = index_of("Giant");
    for (id, x) in [100.0, 140.0, 180.0].into_iter().enumerate() {
        w.units
            .push(mk_unit(id as u32, 1, giant, Vec2 { x, y: 100.0 }));
    }
    let mut p = shot(Vec2 { x: 50.0, y: 100.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 0.0;
    p.penetration = 3.0;
    w.projectiles.push(p);
    // 40 px per call: one body enters the swept circle each time.
    for _ in 0..3 {
        projectile_hits(&mut w, 40.0 / 600.0);
    }
    let hp = |w: &World, i: usize| w.units[i].max_hp - w.units[i].hp;
    assert!((hp(&w, 0) - 100.0).abs() < 1e-3, "first {}", hp(&w, 0));
    // Each pass scales what is left by (pen-density)/pen: 2/3 then 1/2.
    assert!(
        (hp(&w, 1) - 200.0 / 3.0).abs() < 1e-3,
        "second {}",
        hp(&w, 1)
    );
    assert!(
        (hp(&w, 2) - 100.0 / 3.0).abs() < 1e-3,
        "third {}",
        hp(&w, 2)
    );
    assert!(
        w.projectiles.is_empty(),
        "pen 3 must stop on the third body"
    );
}

/// Extracted blast push/stun (`c3:11159`, `:11236-11243`): both scale with the
/// falloff and the shield multiplier, and push divides by mass.
#[test]
fn push_and_stun_apply_the_extracted_amounts() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 120.0, y: 100.0 },
    ));
    w.units[0].hp = 1000.0;
    let b = Blast {
        radius: 50.0,
        min_falloff: 0.2,
        damage: 125.0,
        push: 220.0,
        stun: 0.5,
        noise_radius: 380.0,
        plasma: false,
        owner: 0,
    };
    explosion::explode(&mut w, Vec2 { x: 100.0, y: 100.0 }, &b);
    let reach = b.radius + w.units[0].radius;
    let fall = 1.0 - 20.0 / reach;
    let mass = crate::sim::motion::motion_for(w.units[0].def).mass;
    assert!((w.units[0].vel.x - b.push * fall / mass).abs() < 1e-3);
    assert!(w.units[0].vel.y.abs() < 1e-6);
    assert!((w.units[0].stun - b.stun * fall).abs() < 1e-5);
}

/// A plasma bolt bursts on contact instead of passing: the target takes the
/// blast and the bolt is gone (`c3:6341-6354`).
#[test]
fn a_plasma_bolt_bursts_on_contact() {
    let mut w = World::new(800.0, 600.0, 7);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Giant"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let mut p = shot(Vec2 { x: 40.0, y: 100.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 30.0;
    p.plasma = true;
    p.penetration = 9.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.1);
    assert!(w.projectiles.is_empty(), "plasma kept flying");
    assert!(w.units[0].hp < w.units[0].max_hp, "no burst damage");
}

/// A grenade with relights left scatters and flies again; with none it bursts.
#[test]
fn a_grenade_relights_then_bursts() {
    let mut w = World::new(800.0, 600.0, 7);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Giant"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let mut p = shot(Vec2 { x: 260.0, y: 300.0 }, Vec2 { x: 100.0, y: 0.0 });
    p.life = 0.01;
    p.max_life = 1.0;
    p.bounces = 1;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.02);
    assert_eq!(w.projectiles[0].bounces, 0);
    assert!(w.projectiles[0].alive, "a relight must keep it alive");
    assert!((w.projectiles[0].max_life - 0.4).abs() < 1e-5);
    // Second expiry: no relights left, so it bursts.
    w.projectiles[0].life = 0.01;
    projectile_hits(&mut w, 0.02);
    assert!(w.projectiles.is_empty(), "spent grenade not gone");
    assert!(
        w.units[0].hp < w.units[0].max_hp,
        "no burst on the last expiry"
    );
}
