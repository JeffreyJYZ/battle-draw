//! Props: a destructible stamp drawn as its own silhouette (a mine, a barrel, a tree), the
//! frame its mask is drawn at, and the snapshot kind byte's mapping onto the sim's enum.

use crate::battle::{terrain_detail, terrain_stamps};
use crate::sim::snapshot::SnapTerrain;
use crate::sim::terrain::TerrainKind;
use crate::visuals;
use rune::Shape;
use rune::shape::{FillRule, Path};

/// Map a snapshot kind back onto the sim's enum, for the palette lookup.
pub fn kind_of(kind: u8) -> crate::sim::terrain::TerrainKind {
    use crate::sim::terrain::TerrainKind;
    match kind {
        0 => TerrainKind::Wall,
        1 => TerrainKind::Water,
        2 => TerrainKind::Ice,
        3 => TerrainKind::Mines,
        4 => TerrainKind::Banana,
        5 => TerrainKind::Barrel,
        _ => TerrainKind::Tree,
    }
}

/// The frame a prop's mask is drawn at, in points across (see `draw_one` in the parent module).
pub fn prop_scale(kind: u8, radius: f32) -> f32 {
    if matches!(kind_of(kind), crate::sim::terrain::TerrainKind::Mines) {
        12.0 * radius
    } else {
        6.0 * radius
    }
}

/// A destructible prop draws as its own silhouette: a mine, a peel, a barrel, a tree. Their
/// shading is per-primitive in the shader (a mine's lid and plate, a peel's three flaps), so
/// this is one fill in the prop's colour - two for a tree, bark under its canopy.
pub(super) fn prop(sh: &mut Shape, brush: crate::types::BrushId, t: &SnapTerrain, quad: f32) {
    let kind = kind_of(t.kind);
    let rgb = crate::battle::ground::terrain_color(kind);
    if kind == TerrainKind::Tree {
        tree(sh, brush, t, quad, rgb);
        return;
    }
    // A barrel and a mine are objects, not fields: each stamp paints its own silhouette
    // (bulge, hoops, rim; disc, plate, spikes), so a stroke of them stays a row of
    // objects instead of merging into one band at stamp spacing.
    match kind {
        TerrainKind::Barrel => terrain_stamps::barrel(sh, t.pos, t.radius),
        TerrainKind::Mines => terrain_stamps::mine(sh, t.pos, t.radius),
        _ => visuals::draw_terrain(sh, brush, t.pos, quad, terrain_detail::tint(rgb, 1.0)),
    }
}

/// The tree's bark, `treeBean`'s `vec3(0.45, 0.31, 0.2)` (`c3e6031.pretty.js:22213`).
const TREE_BARK: (f32, f32, f32) = (0.45, 0.31, 0.2);

/// A tree is two inks, not one green blob: its whole mask in bark, then its canopy over it in
/// leaf. The canopy is the reference's five `smin`'d circles at the tree's drawn size
/// (`visuals::canopy_points`, the same frame the mask uses), so one stamp reads as a tree -
/// canopy over trunk at [`visuals::canopy_trunk_ratio`] - even where the next stamp touches it.
fn tree(
    sh: &mut Shape,
    brush: crate::types::BrushId,
    t: &SnapTerrain,
    quad: f32,
    leaf: (f32, f32, f32),
) {
    let bark = rune::Color {
        r: TREE_BARK.0,
        g: TREE_BARK.1,
        b: TREE_BARK.2,
        a: 1.0,
    };
    visuals::draw_terrain(sh, brush, t.pos, quad, bark);
    let canopy = visuals::canopy_points(t.pos, quad);
    if canopy.len() < 3 {
        return;
    }
    *sh = std::mem::take(sh).fill_path_with(
        &Path::new().polygon(canopy),
        FillRule::EvenOdd,
        terrain_detail::tint(leaf, 1.0),
    );
}
