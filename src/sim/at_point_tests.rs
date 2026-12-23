//! Arrow life-end (`ft`) body skip driven through the production `at_point`
//! (`c3:3851-3853`). A shallow-wet body is hit where the old `wet` skip passed
//! it through; dry, deep deep-walker and deep non-walker controls pin the rest.
//! Every expected value comes from an independent local transcription of the
//! bundle's `x` ramp, so the test compiles against the pre-fix production path.

use super::defs::index_of;
use super::projectile::Projectile;
use super::projectile_arrow;
use super::projectile_hit::at_point;
use super::terrain::TerrainKind;
use super::terrain_mask::WET_LEVEL;
use super::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

/// Bundle constants `f`, `l`, `h` (`c3:11952-11956`) and `v`, `y`, `w` (`:12302-12304`).
const F: f32 = 0.05;
const L: f32 = 0.45;
const H: f32 = 1.0;
const V: f32 = 2.2;
const X_LOW: f32 = 4.0;
const X_HIGH: f32 = 26.0;
/// Centre of cell (50, 38) on the 8 px world lattice; a 1 px dab there paints
/// exactly one shallow cell, so `deepCells == 0` while `depthAt >= 0.05`.
const SHALLOW: Vec2 = Vec2 { x: 404.0, y: 308.0 };
/// Centre of the interior cell (50, 37) of a large dab: depth 1, deep cells present.
const DEEP: Vec2 = Vec2 { x: 400.0, y: 300.0 };

/// Independent transcription of `x` (`c3:12305-12310`) used as the oracle for
/// production's hit/skip, never the production helper itself.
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

fn arrow(team: u8) -> Projectile {
    Projectile {
        pos: Vec2 { x: 0.0, y: 0.0 },
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 10.0,
        team,
        alive: true,
        life: 0.01,
        max_life: 0.01,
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

fn world_with_pond(radius: f32, centre: Vec2) -> World {
    let mut w = World::new(800.0, 600.0, 3);
    if radius > 0.0 {
        w.terrains
            .push(mk_terrain(TerrainKind::Water, centre, radius));
        w.rebuild_water();
    }
    w
}

/// The bundle's `submerged` outcome from independent reads, used to say what
/// `at_point` must decide for this body.
fn expect_skip(w: &World, j: usize) -> bool {
    let u = &w.units[j];
    let name = &super::defs::UNIT_DEFS[u.def].name;
    let deep_walker = matches!(name.as_str(), "Dragon" | "Giant" | "Zombie") || u.undead;
    !(w.water.deep_cells() == 0 || !deep_walker || u.z > 0.0)
        && bundle_x(w.water.depth_at(u.pos)) >= u.radius * V
}

#[test]
fn x_ramp_pins_the_bundle_endpoints() {
    assert_eq!(bundle_x(F - 1e-3), 0.0, "x below f");
    assert!((bundle_x(L) - X_LOW).abs() < 1e-6, "x(l)");
    assert!((bundle_x(H) - X_HIGH).abs() < 1e-6, "x(h)");
}

#[test]
fn shallow_wet_body_is_hit_at_the_arrow_endpoint() {
    let mut w = world_with_pond(1.0, SHALLOW);
    w.units.push(mk_unit(0, 0, index_of("Roman"), SHALLOW));
    assert_eq!(w.water.deep_cells(), 0, "fixture is not shallow-only");
    assert!(w.water.depth_at(SHALLOW) >= WET_LEVEL, "fixture is dry");
    assert!(
        !expect_skip(&w, 0),
        "oracle: shallow body cannot be submerged"
    );

    let got = at_point(&w, &arrow(1), SHALLOW);
    assert_eq!(got, Some(0), "old wet skip passed the shallow body through");
}

#[test]
fn dry_body_is_still_hit() {
    let pos = Vec2 { x: 100.0, y: 100.0 };
    let mut w = world_with_pond(0.0, SHALLOW);
    w.units.push(mk_unit(0, 0, index_of("Roman"), pos));
    assert!(!expect_skip(&w, 0));
    assert_eq!(at_point(&w, &arrow(1), pos), Some(0));
}

#[test]
fn deep_water_deep_walker_still_skips() {
    let mut w = world_with_pond(120.0, DEEP);
    w.units.push(mk_unit(0, 0, index_of("Zombie"), DEEP));
    assert!(w.water.deep_cells() > 0, "fixture has no deep cells");
    assert!(expect_skip(&w, 0), "oracle: Zombie is a deep walker");
    assert_eq!(at_point(&w, &arrow(1), DEEP), None);
}

#[test]
fn deep_water_risen_non_zombie_still_skips() {
    let mut w = world_with_pond(120.0, DEEP);
    let mut u = mk_unit(0, 0, index_of("Soldier"), DEEP);
    u.undead = true;
    w.units.push(u);
    assert!(expect_skip(&w, 0), "oracle: risen bodies walk deep water");
    assert_eq!(at_point(&w, &arrow(1), DEEP), None);
}

#[test]
fn deep_water_non_walker_is_hit() {
    let mut w = world_with_pond(120.0, DEEP);
    w.units.push(mk_unit(0, 0, index_of("Soldier"), DEEP));
    assert!(!expect_skip(&w, 0), "oracle: Soldier is not a deep walker");
    assert_eq!(at_point(&w, &arrow(1), DEEP), Some(0));
}

#[test]
fn spent_arrow_expiry_hits_the_shallow_wet_body() {
    let mut w = world_with_pond(1.0, SHALLOW);
    w.units.push(mk_unit(0, 0, index_of("Roman"), SHALLOW));
    let hp = w.units[0].hp;
    let mut p = arrow(1);
    p.pos = SHALLOW;
    w.projectiles.push(p);

    projectile_arrow::step(&mut w, 0, 0.02);

    assert!(!w.projectiles[0].alive, "arrow did not expire");
    assert!(
        w.units[0].hp < hp,
        "spent arrow never reached the shallow body"
    );
}
