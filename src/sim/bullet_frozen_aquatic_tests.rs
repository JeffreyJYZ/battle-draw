//! Swept bullet path (`first_hit`) must skip a frozen aquatic body
//! (`c3:6323`), while an unfrozen, non-aquatic or broken-ice body still takes
//! the hit. The oracle below reads ice hp and water depth directly, never the
//! production skip helper, so it compiles against `91e0f36` and goes red only
//! on the frozen-Piranha case.

use super::defs;
use super::defs::index_of;
use super::projectile::Projectile;
use super::projectile_hit::first_hit;
use super::terrain::TerrainKind;
use super::terrain_mask::WET_LEVEL;
use super::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

const AT: Vec2 = Vec2 { x: 400.0, y: 300.0 };

fn world_with_sheet(water_radius: f32, ice_radius: f32) -> World {
    let mut w = World::new(800.0, 600.0, 3);
    if water_radius > 0.0 {
        w.terrains
            .push(mk_terrain(TerrainKind::Water, AT, water_radius));
    }
    if ice_radius > 0.0 {
        w.terrains
            .push(mk_terrain(TerrainKind::Ice, AT, ice_radius));
    }
    w.rebuild_water();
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

fn add_unit(w: &mut World, name: &str) {
    w.units.push(mk_unit(0, 0, index_of(name), AT));
}

/// A team-1 bullet swept horizontally through `AT`; every fixture has one
/// team-0 body there, so any hit is that body.
fn swept_hit(w: &World) -> Option<usize> {
    first_hit(
        w,
        &bullet(1),
        Vec2 {
            x: AT.x - 60.0,
            y: AT.y,
        },
        Vec2 {
            x: AT.x + 60.0,
            y: AT.y,
        },
    )
    .map(|(j, _)| j)
}

/// Independent transcription of `c3:6323`: `1 === V[h[e]]` with `V` the
/// Piranha-only `aquatic` flag (`c3:5185`), and `frozenAt` = live cell over
/// water at least `f = 0.05` (`c3:12019-12027`, `:11956`). It reads the fields
/// directly so it never calls `aquatic_for` or `frozen_at`.
fn expect_skip(w: &World, j: usize) -> bool {
    let u = &w.units[j];
    let aquatic = defs::UNIT_DEFS[u.def].name == "Piranha";
    let frozen = w.ice.hp_at(u.pos) > 0.0 && w.water.depth_at(u.pos) >= WET_LEVEL;
    aquatic && frozen
}

#[test]
fn frozen_piranha_is_skipped_by_the_bullet_sweep() {
    let mut w = world_with_sheet(60.0, 16.0);
    add_unit(&mut w, "Piranha");
    assert!(w.ice.hp_at(AT) > 0.0, "fixture has no ice");
    assert!(w.water.depth_at(AT) >= WET_LEVEL, "fixture water is dry");
    assert!(expect_skip(&w, 0), "oracle: Piranha is frozen aquatic");

    assert_eq!(swept_hit(&w), None, "old first_hit hit the frozen Piranha");
}

#[test]
fn unfrozen_piranha_is_hit_by_the_bullet_sweep() {
    let mut w = world_with_sheet(60.0, 0.0);
    add_unit(&mut w, "Piranha");
    assert!(!expect_skip(&w, 0), "oracle: no ice cannot be frozen");

    assert_eq!(
        swept_hit(&w),
        Some(0),
        "Piranha off the ice must take the hit"
    );
}

#[test]
fn ice_with_no_water_does_not_skip() {
    let mut w = world_with_sheet(0.0, 16.0);
    add_unit(&mut w, "Piranha");
    assert!(w.ice.hp_at(AT) > 0.0, "fixture has no ice");
    assert!(w.water.depth_at(AT) < WET_LEVEL, "fixture has water");
    assert!(!expect_skip(&w, 0), "oracle: dry ice is not frozen ground");

    assert_eq!(
        swept_hit(&w),
        Some(0),
        "Piranha on dry ice must take the hit"
    );
}

#[test]
fn broken_ice_cell_does_not_skip() {
    let mut w = world_with_sheet(60.0, 16.0);
    add_unit(&mut w, "Piranha");
    assert!(expect_skip(&w, 0), "oracle: sheet starts frozen");
    assert!(
        w.ice.harm(AT, 8.0, 2.0, 1.0),
        "blast never touched the sheet"
    );
    assert_eq!(w.ice.hp_at(AT), 0.0, "blast never broke the cell");
    assert!(!expect_skip(&w, 0), "oracle: broken cell is not frozen");

    assert_eq!(
        swept_hit(&w),
        Some(0),
        "Piranha on broken ice must take the hit"
    );
}

#[test]
fn soldier_on_the_frozen_cell_is_hit() {
    let mut w = world_with_sheet(60.0, 16.0);
    add_unit(&mut w, "Soldier");
    assert!(
        w.ice.hp_at(AT) > 0.0 && w.water.depth_at(AT) >= WET_LEVEL,
        "fixture is not frozen"
    );
    assert!(!expect_skip(&w, 0), "oracle: Soldier is not aquatic");

    assert_eq!(
        swept_hit(&w),
        Some(0),
        "non-aquatic body must take the hit on the same ice"
    );
}
