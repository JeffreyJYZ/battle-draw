//! The arc channel in the bundle's grenade travel (`c3e6031.pretty.js:3708-3724`,
//! `:3777-3807`): a wall only stops a lob near the ground, and a ground relight
//! scales the apex.

use crate::sim::projectile_step::projectile_hits;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{Projectile, World, mk_terrain};
use crate::types::Vec2;

fn lob(pos: Vec2, vel: Vec2, apex: f32, life: f32) -> Projectile {
    Projectile {
        pos,
        vel,
        damage: 100.0,
        alive: true,
        life,
        max_life: 10.0,
        blast: 50.0,
        min_falloff: 0.2,
        penetration: 1.0,
        passed: -1,
        scale: 1.0,
        owner: -1,
        apex,
        ..Projectile::default()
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

/// Mid-arc the grenade is 24 px up, over the 10 px wall threshold, so it flies
/// through: its position advances and its velocity is untouched (`c3:3723`).
#[test]
fn an_arcing_grenade_clears_a_wall_mid_arc() {
    let mut w = wall_world();
    // At x 250 with dt 0.3 at 190 px/s the proposed point is x 307, inside the
    // wall; life 5 of 10 pins r = 0.5, height 4*24*0.5*0.5 = 24.
    w.projectiles.push(lob(
        Vec2 { x: 250.0, y: 300.0 },
        Vec2 { x: 190.0, y: 0.0 },
        24.0,
        5.0,
    ));
    projectile_hits(&mut w, 0.3);
    let p = &w.projectiles[0];
    assert!(p.alive);
    assert!(
        (p.pos.x - 307.0).abs() < 1e-4,
        "cleared shot did not move: {}",
        p.pos.x
    );
    assert!((p.vel.x - 190.0).abs() < 1e-4, "cleared shot lost velocity");
}

/// Near the ground the same wall turns it back at half speed and holds its
/// position (`c3:3715-3722`).
#[test]
fn a_grenade_near_the_ground_bounces_off_the_wall() {
    let mut w = wall_world();
    // life 1 of 10: r = 0.9, height 4*24*0.9*0.1 = 8.64 < 10.
    w.projectiles.push(lob(
        Vec2 { x: 250.0, y: 300.0 },
        Vec2 { x: 190.0, y: 0.0 },
        24.0,
        1.0,
    ));
    projectile_hits(&mut w, 0.3);
    let p = &w.projectiles[0];
    assert!((p.pos.x - 250.0).abs() < 1e-6, "wall let the shot through");
    assert!(
        (p.vel.x + 95.0).abs() < 1e-4,
        "not half-speed reversed: {}",
        p.vel.x
    );
}

/// The threshold is strict `< 10`: exactly 10 px up clears, 9.9 does not.
#[test]
fn the_wall_height_threshold_is_exact() {
    for (apex, clears) in [(10.0, true), (9.9, false)] {
        let mut w = wall_world();
        // r = 0.5 at life 5 of 10, so the height is exactly apex.
        w.projectiles.push(lob(
            Vec2 { x: 250.0, y: 300.0 },
            Vec2 { x: 190.0, y: 0.0 },
            apex,
            5.0,
        ));
        projectile_hits(&mut w, 0.3);
        let p = &w.projectiles[0];
        assert_eq!(
            (p.pos.x - 250.0).abs() < 1e-6,
            !clears,
            "apex {apex} moved {}",
            p.pos.x
        );
    }
}

/// `c3:3797`: a ground relight multiplies the apex by 0.3, or 0.12 on ice.
#[test]
fn a_ground_bounce_scales_the_apex() {
    for (ice, want) in [(false, 3.0), (true, 1.2)] {
        let mut w = World::new(800.0, 600.0, 3);
        if ice {
            w.terrains.push(mk_terrain(
                TerrainKind::Ice,
                Vec2 { x: 200.0, y: 200.0 },
                20.0,
            ));
        }
        let mut p = lob(
            Vec2 { x: 200.0, y: 200.0 },
            Vec2 { x: 40.0, y: 0.0 },
            10.0,
            0.001,
        );
        p.bounces = 1;
        w.projectiles.push(p);
        projectile_hits(&mut w, 0.01);
        let got = w.projectiles[0].apex;
        assert!(
            (got - want).abs() < 1e-5,
            "ice {ice}: apex {got} want {want}"
        );
    }
}
