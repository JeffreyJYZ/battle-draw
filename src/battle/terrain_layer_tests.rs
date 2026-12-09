//! The painted terrain: which layers draw, and that each kind reads as itself.

use super::*;
use crate::battle::field;
use crate::battle::terrain_ice::{ICE_LAKE, ICE_LAND};
use crate::battle::terrain_water::WATER_BAND;
use crate::sim::snapshot::Snapshot;
use crate::types::Vec2;
use rune::Color;
use rune::shape::Op;

fn terrain(kind: u8, x: f32, radius: f32) -> SnapTerrain {
    SnapTerrain {
        kind,
        pos: Vec2 { x, y: 400.0 },
        radius,
        ..SnapTerrain::default()
    }
}

/// Every fill the field paints after its own background rect.
fn fills(sh: &Shape) -> Vec<(Color, usize)> {
    sh.ops
        .iter()
        .skip(1)
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } => Some((*color, contours.len())),
            _ => None,
        })
        .collect()
}

fn rendered(terrains: Vec<SnapTerrain>) -> Shape {
    let s = Snapshot {
        terrains,
        ..Snapshot::default()
    };
    field::shape(&s, &[], 1280.0, 720.0)
}

#[test]
fn a_wall_draws_a_shadow_a_face_and_a_top() {
    // `walls.frag` (`c3e6031.pretty.js:22228`) shades one mask three ways: the shadow on the
    // ground, the face hanging `WALL_HEIGHT` below the ridge, and the lit top. Three fills, in
    // that order, and the top is the lightest of them.
    let f = fills(&rendered(vec![terrain(KIND_WALL, 100.0, 14.0)]));
    assert_eq!(f.len(), 3, "a wall drew {} fills", f.len());
    let lum = |c: &Color| 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
    assert!(lum(&f[0].0) < 0.05, "the first fill is not the shadow");
    assert!(
        lum(&f[2].0) > lum(&f[1].0),
        "the top is not lighter than the face"
    );
}

#[test]
fn water_without_a_published_field_still_draws_its_band() {
    let f = fills(&rendered(vec![terrain(KIND_WATER, 100.0, 20.0)]));
    assert_eq!(f.len(), 1, "water drew {} fills", f.len());
    assert!(
        (f[0].0.r - WATER_BAND.0).abs() < 1e-3,
        "the fallback is not the shader's band colour"
    );
}

#[test]
fn ice_draws_its_sheet_over_lake_colour() {
    let mut t = terrain(KIND_ICE, 100.0, 20.0);
    t.ice = Some(crate::sim::terrain_ice::IceSheet {
        crack: 0.3,
        lake: true,
    });
    let f = fills(&rendered(vec![t]));
    assert!(f.len() >= 2, "ice drew {} fills", f.len());
    assert!((f[0].0.r - ICE_LAND.0).abs() < 1e-3, "not the frost colour");
    assert!(
        f.iter().any(|(c, _)| (c.r - ICE_LAKE.0).abs() < 1e-3),
        "not the lake colour"
    );
    // The sheet carries its chip as a hole, so the first fill is a compound of two contours.
    assert_eq!(f[0].1, 2, "the ice sheet lost its chipped hole");
}

#[test]
fn the_three_layers_keep_their_own_masks() {
    // A wall is a 2.5:1 ridge, water a wide shallow band, ice a flat sheet: each fill's outline
    // must be its own mask rather than one shared footprint.
    let shape_of = |kind: u8| -> (f32, f32) {
        let sh = rendered(vec![terrain(kind, 400.0, 20.0)]);
        for op in sh.ops.iter().skip(1) {
            if let Op::FillCompound { contours, .. } = op {
                let (mut x0, mut x1) = (f32::MAX, f32::MIN);
                let (mut y0, mut y1) = (f32::MAX, f32::MIN);
                for p in contours.iter().flatten() {
                    x0 = x0.min(p[0]);
                    x1 = x1.max(p[0]);
                    y0 = y0.min(p[1]);
                    y1 = y1.max(p[1]);
                }
                return (x1 - x0, y1 - y0);
            }
        }
        (0.0, 0.0)
    };
    let (wall, water, ice) = (
        shape_of(KIND_WALL),
        shape_of(KIND_WATER),
        shape_of(KIND_ICE),
    );
    for (name, s) in [("wall", wall), ("water", water), ("ice", ice)] {
        assert!(s.0 > 0.0 && s.1 > 0.0, "{name} drew no mask");
    }
    // The wall's aspect is the shader's own `WALL_ASPECT` 2.5 pulled onto the quad's 6-radii
    // frame, so it is the flattest of the three; the water band is the widest; the ice sheet
    // sits between them and is the tallest.
    let aspect = |s: (f32, f32)| s.0 / s.1;
    assert!(
        aspect(water) > aspect(ice) * 1.2,
        "water {:.2} and ice {:.2} share an aspect",
        aspect(water),
        aspect(ice)
    );
    assert!(
        ice.1 > water.1,
        "the ice sheet {:.2} is not taller than the band {:.2}",
        ice.1,
        water.1
    );
    assert!(
        aspect(wall) > 2.0,
        "the wall ridge lost its aspect: {:.2}",
        aspect(wall)
    );
}

#[test]
fn a_prop_draws_its_own_silhouette_in_its_own_colour() {
    // A tree is a prop, not a ground layer: its mask in bark, then its canopy in leaf green.
    let f = fills(&rendered(vec![terrain(6, 100.0, 5.5)]));
    assert_eq!(f.len(), 2, "a tree drew {} fills", f.len());
    let tree = crate::battle::ground::terrain_color(crate::sim::terrain::TerrainKind::Tree);
    assert!((f[1].0.g - tree.1).abs() < 1e-3, "a tree lost its green");
    assert!(
        f[0].0.r > f[0].0.g && f[0].0.g > f[0].0.b,
        "the trunk is not bark: {:?}",
        f[0].0
    );
}

/// One stamp reads as one tree: its canopy sits over its trunk at the reference's ratio, so a
/// stroke at the bundle's spacing is a line of trees, not a hedge.
#[test]
fn a_tree_stamp_is_canopy_over_trunk_at_the_reference_ratio() {
    let r = 5.5;
    let sh = rendered(vec![terrain(6, 400.0, r)]);
    let e = extents(&sh);
    assert_eq!(e.len(), 2, "a tree is not two inks");
    // The canopy is drawn in the tree's own frame, at its real width.
    let want = crate::visuals::canopy_width() * r;
    assert!(
        (e[1].0 - want).abs() < 0.5,
        "canopy {:.2} px, want {want:.2}",
        e[1].0
    );
    // Canopy over trunk at the reference's ratio.
    let ratio = e[1].0 / (2.0 * crate::visuals::TRUNK_BASE_R * r);
    assert!(
        (ratio - crate::visuals::canopy_trunk_ratio()).abs() < 0.05,
        "stamp ratio {ratio:.2}, reference {:.2}",
        crate::visuals::canopy_trunk_ratio()
    );
    // The reference's own numbers: a 2.56-radius canopy over a 0.5-wide trunk.
    assert!(
        (crate::visuals::canopy_trunk_ratio() - 5.04).abs() < 0.1,
        "the extracted ratio moved: {:.2}",
        crate::visuals::canopy_trunk_ratio()
    );
}

/// Every fill's outline size, as `(width, height)`.
fn extents(sh: &Shape) -> Vec<(f32, f32)> {
    sh.ops
        .iter()
        .skip(1)
        .filter_map(|op| match op {
            Op::FillCompound { contours, .. } => {
                let (mut x0, mut x1) = (f32::MAX, f32::MIN);
                let (mut y0, mut y1) = (f32::MAX, f32::MIN);
                for p in contours.iter().flatten() {
                    x0 = x0.min(p[0]);
                    x1 = x1.max(p[0]);
                    y0 = y0.min(p[1]);
                    y1 = y1.max(p[1]);
                }
                Some((x1 - x0, y1 - y0))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_wall_is_drawn_at_its_footprint_not_as_a_stamp() {
    // A wall footprint is `radius` half-wide and `radius / WALL_ASPECT` deep
    // (`src/sim/terrain_shape.rs`). The ridge mask is ±1.25 units, drawn at `6 * radius`,
    // so it spans 2.5 radii: it covers the footprint instead of shrinking to a tent.
    let r = 14.0;
    let e = extents(&rendered(vec![terrain(KIND_WALL, 400.0, r)]));
    assert_eq!(e.len(), 3, "a wall is a shadow, a face and a top");
    let (w, h) = e[2];
    assert!(w >= 2.0 * r && w <= 2.8 * r, "wall top {w:.1} px for r={r}");
    assert!(
        h >= 0.8 * r && h <= 1.2 * r,
        "wall top {h:.1} px deep for r={r}"
    );
}

#[test]
fn a_barrel_stands_taller_than_it_is_wide() {
    // The barrel mask is the prop's own body: two units wide, 2.46 tall. Drawn at its radius
    // it reads as a barrel, not a mushroom cap.
    let r = 9.0;
    let e = extents(&rendered(vec![terrain(5, 400.0, r)]));
    let (w, h) = e[0];
    assert!(h > w, "barrel {w:.1} wide but {h:.1} tall");
    assert!(
        (w - 2.0 * r).abs() < 0.3 * r,
        "barrel width {w:.1} for r={r}"
    );
}
