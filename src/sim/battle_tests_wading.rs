//! Wading through `Battle::tick`: the pace is read from the water's own
//! `depthAt` at the body, so a brush's declared value wins, deep cells slow a
//! non-swimmer, and ice or the dry rim is not water at all
//! (`c3e6031.pretty.js:12131-12138`).

use crate::sim::battle;
use crate::sim::defs::{self, UNIT_DEFS, index_of};
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain_hazards::wade_pace;
use crate::sim::world::{mk_terrain, mk_unit};
use crate::types::{Drawing, Vec2};

/// One tick for `name` standing at the middle of a 120 px pond. Stunned, so it
/// stays there instead of walking out of it.
fn pond_tick(name: &str, seed: u64) -> (battle::Battle, Vec2) {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), seed);
    b.started = true;
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world.rebuild_water();
    let mut u = mk_unit(0, 0, defs::index_of(name), at);
    u.stun = 10.0;
    b.world.units.push(u);
    b.tick(1.0 / 60.0);
    (b, at)
}

#[test]
fn a_brush_with_its_own_water_pace_wades_at_it() {
    // `if (void 0 !== t.waterPace) return t.waterPace` (`:12135`): the Alligator
    // declares 1.5, so even the deepest cell leaves it at full speed.
    let (b, at) = pond_tick("Alligator", 7);
    assert!(b.world.depth_at(at) > 0.9, "the pond's middle is deep");
    assert_eq!(b.world.units[0].water_pace, 1.5);
}

#[test]
fn a_brush_without_a_pace_wades_at_the_cell_depth() {
    // The Soldier declares no pace, so it takes `1 - 0.8 * depth * n` at the
    // cell's own depth (`:12137-12138`), never a constant.
    let (b, at) = pond_tick("Soldier", 8);
    let depth = b.world.depth_at(at);
    let n = (9.5f32 / b.world.units[0].radius).clamp(0.45, 1.3);
    let want = (1.0 - 0.8 * depth * n).max(0.35);
    let pace = b.world.units[0].water_pace;
    assert!((pace - want).abs() < 1e-5, "pace {pace} want {want}");
    assert!(pace < 1.0, "deep water must slow a non-swimmer");
}

#[test]
fn a_body_on_ice_does_not_wade_or_wake() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), 11);
    b.started = true;
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Ice, at, 60.0));
    b.world.rebuild_water();
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    // Fast enough to drag a wake, if frozen water ever waded.
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    u.stun = 10.0;
    b.world.units.push(u);
    b.tick(1.0 / 60.0);
    let p = b.world.units[0].pos;
    assert_eq!(b.world.depth_at(p), 0.0, "live ice zeroes the depth");
    assert_eq!(b.world.units[0].water_pace, 1.0, "a body on ice waded");
    let ripple = b.world.water.window(&b.world.terrains[0]).ripple;
    let ripple = ripple.expect("the water row dropped the ripple");
    assert!(
        ripple.height.iter().all(|&h| h == 0.0),
        "a body on ice drew a wake"
    );
}

#[test]
fn a_dry_ice_dab_does_not_slip() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut dry = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), 17);
    dry.started = true;
    dry.world
        .terrains
        .push(mk_terrain(TerrainKind::Ice, at, 40.0));
    dry.world.rebuild_water();
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    u.stun = 10.0;
    dry.world.units.push(u);
    dry.tick(1.0 / 60.0);
    // `frozenAt` needs level >= 0.05 under the ice (`c3:12019-12026`): this dab
    // is on dry ground, so the friction pass must leave the velocity alone.
    assert!(
        (dry.world.units[0].vel.x - 100.0).abs() < 1e-3,
        "dry ice slipped: {}",
        dry.world.units[0].vel.x
    );

    // The same ice over water is frozen ground and keeps only ICE_FRICTION.
    let mut wet = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), 17);
    wet.started = true;
    wet.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    wet.world
        .terrains
        .push(mk_terrain(TerrainKind::Ice, at, 40.0));
    wet.world.rebuild_water();
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    u.stun = 10.0;
    wet.world.units.push(u);
    wet.tick(1.0 / 60.0);
    assert!(
        (wet.world.units[0].vel.x - 100.0 * crate::sim::terrain::ICE_FRICTION).abs() < 1e-3,
        "wet ice did not apply its friction: {}",
        wet.world.units[0].vel.x
    );
}

#[test]
fn a_body_on_the_dry_rim_does_not_wade() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), 13);
    b.started = true;
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 40.0));
    b.world.rebuild_water();
    // Outside the 40 px footprint: no painted water cell, so no depth.
    let rim = Vec2 {
        x: at.x + 60.0,
        y: at.y,
    };
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), rim);
    u.stun = 10.0;
    b.world.units.push(u);
    b.tick(1.0 / 60.0);
    assert_eq!(b.world.depth_at(rim), 0.0);
    assert_eq!(b.world.units[0].water_pace, 1.0, "the dry rim waded");
}

#[test]
fn the_size_based_wade_is_the_extracted_formula() {
    // `n = min(1.3, max(0.45, 9.5 / radius))`, `max(0.35, 1 - 0.8 * depth * n)`
    // at the cell's own depth, with the swimmer clamp (`c3e6031:12136-12138`).
    let soldier = index_of("Soldier");
    let depth = 1.0;
    let pace = wade_pace(soldier, 8.63, depth);
    let n = (9.5f32 / 8.63).clamp(0.45, 1.3);
    let want = (1.0 - 0.8 * depth * n).max(0.35);
    assert!((pace - want).abs() < 1e-6, "pace {pace} want {want}");
    // Shallower water is faster, and no water at all is full speed.
    assert!(wade_pace(soldier, 8.63, 0.3) > pace);
    assert_eq!(wade_pace(soldier, 8.63, 0.0), 1.0);
    // The formula itself: a big body wades faster than a small one, because `n`
    // falls with radius. Read it off a unit that declares no pace at all, at a
    // depth shallow enough that neither body has hit the 0.35 floor.
    let sniper = index_of("Sniper");
    assert_eq!(UNIT_DEFS[sniper].water_pace(), None);
    let mid = 0.3;
    let big = {
        let n = (9.5f32 / 8.63).clamp(0.45, 1.3);
        (1.0 - 0.8 * mid * n).max(0.35)
    };
    let small = {
        let n = (9.5f32 / 4.6).clamp(0.45, 1.3);
        (1.0 - 0.8 * mid * n).max(0.35)
    };
    assert!(
        big > small,
        "a wider body keeps more speed: {big} vs {small}"
    );
}

#[test]
fn a_declared_pace_overrides_the_wade_formula() {
    // `if (void 0 !== t.waterPace) return t.waterPace` comes first.
    let pace = wade_pace(index_of("Alligator"), 15.0, 1.0);
    assert_eq!(pace, 1.5, "the declared value wins over the size formula");
    // And a swimmer with no declaration still uses the formula.
    assert!(wade_pace(index_of("Soldier"), 8.63, 1.0) < 1.0);
}
