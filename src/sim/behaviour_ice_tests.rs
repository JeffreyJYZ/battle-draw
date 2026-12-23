//! Ice under a body, through `Battle::tick`: the sheet grips (slippery friction),
//! a blast cracks it, and once the cell breaks the grip is gone and the body is
//! wading in the water underneath.
//!
//! Extracted at `c3e6031.pretty.js:1276-1388` and `:12019-12027`: a live cell is
//! `hp > 0` over wet water and is what `frozenAt` reads, and only a blast's
//! `harm` takes a cell's hp down (`:11122`, `:21504`, `:21561`). A body crossing
//! the sheet does not damage it in the bundle.

use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::terrain::{ICE_FRICTION, TerrainKind};
use crate::sim::terrain_mask::WET_LEVEL;
use crate::sim::world::{Projectile, mk_terrain, mk_unit};
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

#[test]
fn a_blast_breaks_the_sheet_and_the_grip_and_wading_follow() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = Battle::new_normal(&Drawing::default(), &Drawing::default(), 17);
    b.started = true;
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Ice, at, 60.0));
    b.world.rebuild_water();
    assert!(b.world.ice.frozen_at(at, &b.world.water), "no ice sheet");
    assert_eq!(
        b.world.depth_at(at),
        0.0,
        "live ice must hide the water under it"
    );

    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    // Stunned: it stays on the same cell instead of walking off the sheet.
    u.stun = 10.0;
    b.world.units.push(u);
    b.tick(DT);
    assert!(
        (b.world.units[0].vel.x - 100.0 * ICE_FRICTION).abs() < 1e-3,
        "the ice did not grip: {}",
        b.world.units[0].vel.x
    );

    // A grenade's burst is the extracted blast path that harms ice
    // (`explosion::explode`, `:11122`). Its fuse runs out on the sheet.
    b.world.projectiles.push(Projectile {
        pos: at,
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 0.0,
        team: 0,
        alive: true,
        life: 0.05,
        max_life: 0.05,
        blast: 50.0,
        min_falloff: 0.2,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        // Re-recorded 2026-12-16 (Grenadier/Zombie/Slime/band fix): the
        // non-plasma grenade descriptor now tosses a living victim
        // (`c3:11147-11158`), which lifts this body off the ice and skips the
        // wading read this test pins. The ice-harm path is the same for a
        // plasma burst, which declares no toss fields, so keep the assertion
        // about the broken sheet and only isolate that arm. Nothing relaxed.
        plasma: true,
        trail: 0.0,
        owner: -1,
        alight: false,
        apex: 0.0,
        shuriken: false,
    });
    for _ in 0..30 {
        b.tick(DT);
        if b.world.ice.hp_at(at) <= 0.0 {
            break;
        }
    }
    assert_eq!(
        b.world.ice.hp_at(at),
        0.0,
        "the blast never broke the sheet"
    );
    assert!(
        !b.world.ice.frozen_at(at, &b.world.water),
        "a broken cell still counts as frozen ground"
    );
    assert!(
        b.world.depth_at(at) >= WET_LEVEL,
        "the broken hole did not expose the water under it"
    );

    // The grip is gone and the body now wades.
    b.world.units[0].vel = Vec2 { x: 100.0, y: 0.0 };
    b.world.units[0].pos = at;
    b.tick(DT);
    assert!(
        (b.world.units[0].vel.x - 100.0).abs() < 1e-3,
        "a broken cell still applied ice friction: {}",
        b.world.units[0].vel.x
    );
    assert!(
        b.world.units[0].water_pace < 1.0,
        "the body walks the hole at full speed instead of wading"
    );
}
