//! The ripple splat helpers: only deep water takes a bump.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{mk_terrain, mk_unit};

/// A world with one water dab of `radius` at `(100, 100)`, its field built.
fn wet(radius: f32) -> (World, Vec2) {
    let at = Vec2 { x: 100.0, y: 100.0 };
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 10.0, y: 10.0 },
    ));
    w.terrains.push(mk_terrain(TerrainKind::Water, at, radius));
    w.rebuild_water();
    w.attach_ripple();
    (w, at)
}

#[test]
fn a_blast_bumps_deep_water() {
    let (mut w, at) = wet(120.0);
    blast(&mut w, at, 34.0 * 0.8, true);
    assert_eq!(
        w.water.ripple().expect("no ripple").peak(),
        0.0,
        "a queued bump is not stepped yet"
    );
    w.water.step_ripple(1.0 / 60.0);
    assert!(
        w.water.ripple().expect("no ripple").peak() > 0.0,
        "a kind-3 blast raised nothing"
    );
}

#[test]
fn a_splash_puff_bumps_deep_water() {
    let (mut w, at) = wet(120.0);
    splash(&mut w, at, 1.0);
    w.water.step_ripple(1.0 / 60.0);
    assert!(w.water.ripple().expect("no ripple").peak() > 0.0);
}

#[test]
fn shallow_water_takes_no_bump() {
    // A dab two cells across never reaches the 0.75 deep threshold, though
    // its middle is wet enough for the ripple mask to keep.
    let (mut w, at) = wet(16.0);
    assert!(w.depth_at(at) < crate::sim::terrain_mask::DEEP_LEVEL);
    assert!(w.water.wet_at(at) > 0.5, "the middle must be wet");
    blast(&mut w, at, 20.0, false);
    splash(&mut w, at, 1.0);
    w.water.step_ripple(1.0 / 60.0);
    assert_eq!(w.water.ripple().expect("no ripple").peak(), 0.0);
}

#[test]
fn a_dry_point_takes_no_bump() {
    let (mut w, _) = wet(120.0);
    splash(&mut w, Vec2 { x: 380.0, y: 380.0 }, 2.0);
    w.water.step_ripple(1.0 / 60.0);
    assert_eq!(w.water.ripple().expect("no ripple").peak(), 0.0);
}
