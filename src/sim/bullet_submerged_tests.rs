//! Swept bullet path (`first_hit`) must skip submerged deep-walkers
//! (`c3:6325`, helper `c3:12258-12262`) while still hitting surface targets.
//! The oracle below is an independent transcription of the bundle's `x` ramp
//! (`c3:12305-12310`) and `submerged` predicate, so it compiles against
//! production before the fix and goes red only on the submerged cases.

use super::defs::index_of;
use super::projectile::Projectile;
use super::projectile_hit::first_hit;
use super::terrain::TerrainKind;
use super::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

/// Bundle constants `f`, `l`, `h` (`c3:11952-11956`) and `v`, `y`, `w`
/// (`:12302-12304`).
const F: f32 = 0.05;
const L: f32 = 0.45;
const H: f32 = 1.0;
const V: f32 = 2.2;
const X_LOW: f32 = 4.0;
const X_HIGH: f32 = 26.0;
/// Centre of the interior cell (50, 37) of a large dab: depth 1, deep cells present.
const DEEP: Vec2 = Vec2 { x: 400.0, y: 300.0 };
/// A dry point away from any pond.
const DRY: Vec2 = Vec2 { x: 100.0, y: 100.0 };

/// Independent transcription of `x` (`c3:12305-12310`), never the production helper.
fn bundle_x(depth: f32) -> f32 {
    if depth < F {
        0.0
    } else if depth <= L {
        X_LOW * (depth / L).min(1.0)
    } else {
        let e = ((depth - L) / (H - L)).min(1.0);
        X_LOW + (X_HIGH - X_LOW) * e * e * (3.0 - 2.0 * e)
    }
}

fn world_with_pond(radius: f32, centre: Vec2) -> World {
    let mut w = World::new(800.0, 600.0, 3);
    if radius > 0.0 {
        w.terrains
            .push(mk_terrain(TerrainKind::Water, centre, radius));
        w.rebuild_water();
    }
    w
}

fn bullet(team: u8) -> Projectile {
    Projectile {
        pos: Vec2 { x: 0.0, y: 0.0 },
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 30.0,
        team,
        alive: true,
        life: 1.0,
        max_life: 1.0,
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
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

/// The bundle's `submerged` outcome from independent reads, used to say what
/// the swept bullet path must decide for this body.
fn expect_skip(w: &World, j: usize) -> bool {
    let u = &w.units[j];
    let name = &super::defs::UNIT_DEFS[u.def].name;
    let deep_walker = matches!(name.as_str(), "Dragon" | "Giant" | "Zombie") || u.undead;
    !(w.water.deep_cells() == 0 || !deep_walker || u.z > 0.0)
        && bundle_x(w.water.depth_at(u.pos)) >= u.radius * V
}

/// A team-1 bullet swept horizontally through `at`; every fixture has one
/// team-0 body, so any hit is that body at fraction 0.5.
fn swept_hit(w: &World, at: Vec2) -> Option<(usize, Vec2)> {
    first_hit(
        w,
        &bullet(1),
        Vec2 {
            x: at.x - 60.0,
            y: at.y,
        },
        Vec2 {
            x: at.x + 60.0,
            y: at.y,
        },
    )
}

#[test]
fn deep_water_zombie_is_skipped_by_the_bullet_sweep() {
    let mut w = world_with_pond(120.0, DEEP);
    w.units.push(mk_unit(0, 0, index_of("Zombie"), DEEP));
    assert!(w.water.deep_cells() > 0, "fixture has no deep cells");
    assert_eq!(w.units[0].z, 0.0, "fixture body is raised");
    assert!(expect_skip(&w, 0), "oracle: Zombie is submerged");

    assert_eq!(
        swept_hit(&w, DEEP),
        None,
        "old first_hit hit the submerged Zombie"
    );
}

#[test]
fn dry_zombie_is_hit_by_the_bullet_sweep() {
    let mut w = world_with_pond(0.0, DRY);
    w.units.push(mk_unit(0, 0, index_of("Zombie"), DRY));
    assert!(!expect_skip(&w, 0), "oracle: dry body cannot be submerged");

    let hit = swept_hit(&w, DRY);
    assert_eq!(
        hit.map(|(j, _)| j),
        Some(0),
        "dry surface target must take the hit"
    );
    assert!(
        (hit.unwrap().1.x - DRY.x).abs() < 1e-3,
        "hit point must sit on the body centre"
    );
}

#[test]
fn deep_water_non_walker_is_hit_by_the_bullet_sweep() {
    let mut w = world_with_pond(120.0, DEEP);
    w.units.push(mk_unit(0, 0, index_of("Soldier"), DEEP));
    assert!(w.water.deep_cells() > 0, "fixture has no deep cells");
    assert!(!expect_skip(&w, 0), "oracle: Soldier is not a deep walker");

    assert_eq!(
        swept_hit(&w, DEEP).map(|(j, _)| j),
        Some(0),
        "non-deep-walker must take the hit in deep water"
    );
}

#[test]
fn deep_water_risen_non_zombie_is_skipped() {
    let mut w = world_with_pond(120.0, DEEP);
    let mut u = mk_unit(0, 0, index_of("Soldier"), DEEP);
    u.undead = true;
    w.units.push(u);
    assert!(expect_skip(&w, 0), "oracle: risen bodies walk deep water");

    assert_eq!(
        swept_hit(&w, DEEP),
        None,
        "old first_hit hit the risen deep-walker"
    );
}
