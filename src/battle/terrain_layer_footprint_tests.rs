//! The painted terrain at its footprint: props, their stamp ratio, and masks drawn at real size.

use super::*;
use crate::battle::field;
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
            Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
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
