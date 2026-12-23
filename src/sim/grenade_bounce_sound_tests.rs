//! Grenade rebound sound: the wall arm (`c3:3715-3720`) and the ground arm
//! (`c3:3781-3786`) queue `Bounce`, bridged to the already-routed event by
//! `Sfx::Bounce`. The oracle reads the sim's sound ring by event name, size and
//! position, never `Sfx::Bounce`, so every test here compiles against the
//! pre-fix tree and goes red only on the two missing emissions. Controls pin
//! the plasma burst, the bullet ricochet and the spent-grenade blast unchanged.

use super::projectile::Projectile;
use super::projectile_step::projectile_hits;
use super::terrain::TerrainKind;
use super::world::{World, mk_terrain};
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
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

fn wall_world() -> World {
    let mut w = World::new(800.0, 600.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 300.0, y: 300.0 },
        14.0,
    ));
    w
}

fn sizes_named(w: &World, name: &str) -> Vec<f32> {
    (0..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some(name))
        .filter_map(|s| w.sounds.size(s))
        .collect()
}

#[test]
fn wall_rebound_queues_one_bounce_at_the_bundle_magnitude() {
    let mut w = wall_world();
    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 190.0, y: 0.0 }));
    // 0.55 s at 190 px/s puts the candidate point at x = 304.5, in the wall.
    projectile_hits(&mut w, 0.55);
    let bounces = sizes_named(&w, "Bounce");
    assert_eq!(
        bounces.len(),
        1,
        "wall rebound queued {} Bounce events",
        bounces.len()
    );
    assert!((bounces[0] - 0.76).abs() < 1e-5, "wall size {}", bounces[0]);
    let at = w
        .sounds
        .position(0)
        .expect("the Bounce slot is still in the ring");
    assert_eq!(at.0, 200.0, "wall Bounce must sit at the pre-move x");
    assert_eq!(
        w.projectiles[0].vel.x, -95.0,
        "wall motion must be unchanged"
    );
}

#[test]
fn ground_rebounce_queues_one_bounce_before_the_scatter() {
    let mut w = World::new(800.0, 600.0, 7);
    let mut p = shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 100.0, y: 0.0 });
    p.life = 0.01;
    p.max_life = 1.0;
    p.bounces = 1;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.02);
    let bounces = sizes_named(&w, "Bounce");
    assert_eq!(
        bounces.len(),
        1,
        "ground rebounce queued {} Bounce events",
        bounces.len()
    );
    assert!(
        (bounces[0] - 0.5).abs() < 1e-5,
        "pre-scatter size {}",
        bounces[0]
    );
    let at = w
        .sounds
        .position(0)
        .expect("the Bounce slot is still in the ring");
    assert_eq!(at.0, 202.0, "ground Bounce must sit at the landing x");
    assert!(w.projectiles[0].alive, "the relit grenade must survive");
}

#[test]
fn plasma_wall_burst_queues_no_bounce() {
    let mut w = wall_world();
    let mut p = shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 190.0, y: 0.0 });
    p.plasma = true;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.55);
    assert!(
        sizes_named(&w, "Bounce").is_empty(),
        "plasma burst queued Bounce"
    );
    assert_eq!(
        sizes_named(&w, "Explosion").len(),
        1,
        "plasma burst lost its blast"
    );
}

#[test]
fn bullet_wall_keeps_ricochet_and_queues_no_bounce() {
    let mut w = wall_world();
    let mut p = shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 0.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.17);
    assert_eq!(
        sizes_named(&w, "Ricochet").len(),
        1,
        "bullet wall lost Ricochet"
    );
    assert!(
        sizes_named(&w, "Bounce").is_empty(),
        "bullet wall queued Bounce"
    );
    assert!(w.projectiles.is_empty(), "bullet survived the wall");
}

#[test]
fn spent_grenade_burst_queues_no_bounce() {
    let mut w = World::new(800.0, 600.0, 7);
    let mut p = shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 100.0, y: 0.0 });
    p.life = 0.01;
    p.max_life = 1.0;
    p.bounces = 0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.02);
    assert!(
        sizes_named(&w, "Bounce").is_empty(),
        "spent grenade queued Bounce"
    );
    assert_eq!(
        sizes_named(&w, "Explosion").len(),
        1,
        "spent grenade lost its blast"
    );
}
