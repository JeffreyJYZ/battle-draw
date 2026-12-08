//! The one water field: overlapping dabs sharing depth, the accessors and
//! determinism.

use super::*;
use crate::sim::terrain::{Shape, Terrain};
use crate::types::Vec2;

fn water(pos: Vec2, radius: f32) -> Terrain {
    Terrain {
        kind: TerrainKind::Water,
        pos,
        radius,
        hp: 0.0,
        shape: Shape::Circle,
        afloat: false,
    }
}

/// The corner of a footprint's window, the grid's own anchor rule.
fn window_origin(t: &Terrain) -> (f32, f32) {
    let tile = crate::sim::terrain_cells::TILE;
    (
        ((t.pos.x - t.radius) / tile).floor() * tile,
        ((t.pos.y - t.radius) / tile).floor() * tile,
    )
}

#[test]
fn two_overlapping_water_footprints_share_one_depth_field() {
    let a = water(Vec2 { x: 300.0, y: 300.0 }, 16.0);
    let b = water(Vec2 { x: 320.0, y: 300.0 }, 16.0);
    let solo = WaterField::over(std::slice::from_ref(&a), 640.0, 640.0);
    let both = WaterField::over(&[a.clone(), b.clone()], 640.0, 640.0);
    // A point on a's rim that b covers: alone it is a shore, in the union it is water.
    let p = Vec2 { x: 316.0, y: 300.0 };
    assert!(
        a.contains(p) && b.contains(p),
        "the fixture must overlap at p"
    );
    assert!(
        both.depth_at(p) > solo.depth_at(p) + 0.05,
        "the second dab did not deepen the shared field: {} vs {}",
        both.depth_at(p),
        solo.depth_at(p)
    );
    assert!(
        both.deep_cells() >= solo.deep_cells(),
        "the union has fewer deep cells than one dab"
    );
    // Both windows read that same array, cell for cell.
    let (ox, oy) = window_origin(&a);
    let wa = both.window(&a);
    let tile = crate::sim::terrain_cells::TILE;
    for r in 0..wa.rows as usize {
        for c in 0..wa.cols as usize {
            let q = Vec2 {
                x: ox + (c as f32 + 0.5) * tile,
                y: oy + (r as f32 + 0.5) * tile,
            };
            assert_eq!(
                wa.level_at(r * wa.cols as usize + c),
                both.depth_at(q),
                "window cell ({c}, {r}) is not the shared field"
            );
        }
    }
}

#[test]
fn the_field_exposes_the_reference_accessors() {
    let t = water(Vec2 { x: 200.0, y: 200.0 }, 40.0);
    let f = WaterField::over(std::slice::from_ref(&t), 400.0, 400.0);
    let mid = Vec2 { x: 200.0, y: 200.0 };
    assert_eq!(
        f.depth_at(mid),
        f.depth_under(mid),
        "the two depth reads agree"
    );
    assert!(f.is_deep_at(mid), "the centre of a 40 px pond is deep");
    assert!(
        f.shore_at(mid) > 2,
        "shore {} at the centre",
        f.shore_at(mid)
    );
    let out = Vec2 { x: 390.0, y: 390.0 };
    assert_eq!(f.depth_at(out), 0.0);
    assert_eq!(f.shore_at(out), 0);
    assert!(!f.is_deep_at(out));
    assert!(f.cells() > 0 && f.deep_cells() > 0);
    assert!(f.wet_at(mid) > 0.5 && f.deep_at(mid) > 0.5);
}

#[test]
fn the_field_carries_a_ripple_window_when_it_runs_one() {
    let t = water(Vec2 { x: 100.0, y: 100.0 }, 24.0);
    let mut f = WaterField::over(std::slice::from_ref(&t), 256.0, 256.0).with_ripple(256.0, 256.0);
    assert!(f.ripple().is_some());
    f.splat(Vec2 { x: 100.0, y: 100.0 }, 8.0, 1.0);
    f.step_ripple(0.0);
    let v = f.window(&t).ripple.expect("the window dropped the ripple");
    assert!(
        v.sample(100.0, 100.0) > 0.0,
        "the ripple is flat on the water"
    );
    // A field without one publishes none.
    let plain = WaterField::over(std::slice::from_ref(&t), 256.0, 256.0);
    assert!(plain.window(&t).ripple.is_none());
}

#[test]
fn the_field_is_deterministic() {
    let ts = [
        water(Vec2 { x: 100.0, y: 100.0 }, 20.0),
        water(Vec2 { x: 130.0, y: 110.0 }, 24.0),
    ];
    assert_eq!(
        WaterField::over(&ts, 320.0, 320.0),
        WaterField::over(&ts, 320.0, 320.0)
    );
}
