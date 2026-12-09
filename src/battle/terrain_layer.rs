//! The painted terrain: each kind as the mask its own fragment shader samples.
//!
//! The three ground layers are shaders over a per-cell mask, not flat fills
//! (`c3e6031.pretty.js:22220` water, `:22224` ice, `:22228` walls). `src/visuals` holds the masks
//! themselves (`tools/geom/masks.ts` generates them), so this file says which colour each layer's
//! shading lands on and dispatches the detail each shader paints on top of it.
//!
//! What is geometry is drawn: a wall's face under its top with its block courses, flagstone
//! joints, chips and crack net (`terrain_wall.rs`); the water's real per-cell depth ramp with its
//! wobbled shore, moving wave bands and half-depth line (`terrain_water.rs`); the ice sheet with
//! its crack-level Voronoi net, lake tint and sheen (`terrain_ice.rs`). What needs a per-pixel
//! derivative or a live noise texture is named as approximated in the module that draws its
//! closest static form.

use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::sim::terrain::TerrainKind;
use crate::visuals;
use rune::Shape;
use rune::shape::{FillRule, Path};

use super::{terrain_detail, terrain_ice, terrain_wall, terrain_water};

/// Kinds, in `SnapTerrain::kind`'s numbering (`src/sim/snapshot.rs`).
pub const KIND_WALL: u8 = 0;
pub const KIND_WATER: u8 = 1;
pub const KIND_ICE: u8 = 2;

/// The brush each kind is drawn from: the catalogue's terrain brushes are ids 22..28 in kind
/// order (`src/sim/terrain.rs`).
pub fn brush_of(t: &SnapTerrain) -> crate::types::BrushId {
    crate::types::BrushId(22 + t.kind as u32)
}

/// Paint every terrain footprint, in the order the snapshot carries them (the sim's own, so a
/// later stamp covers an earlier one as it does in the reference's layer pass). `time` is the
/// battle clock, for the shaders whose surface moves.
pub fn draw(sh: &mut Shape, snap: &Snapshot, time: f32) {
    // One merge of the water field per frame, read by every ice sheet over it. The merged grid
    // is only read by an ice sheet with no water window of its own that tints its lake from the
    // water around it, so a field with no ice (or where every lake sheet carries its own window,
    // or sits on land) skips the merge entirely.
    let needs_deep = snap
        .terrains
        .iter()
        .any(|t| t.kind == KIND_ICE && t.water.is_none() && t.ice.as_ref().is_some_and(|s| s.lake));
    let deep = needs_deep.then(|| terrain_ice::deep_grid(snap)).flatten();
    // The water shader samples one mask over the whole battle and draws it once
    // (`c3e6031.pretty.js:24503-24516`), so the layer is drawn once from the merged field at the
    // first water row's place in the order; overlapping dabs cannot double-paint.
    let water = terrain_water::union(&snap.terrains);
    let mut water_done = false;
    for t in &snap.terrains {
        if t.kind == KIND_WATER
            && t.water.is_some()
            && let Some(u) = &water
        {
            if !water_done {
                terrain_water::draw_union(sh, u, time);
                water_done = true;
            }
            continue;
        }
        draw_one(sh, t, deep.as_ref());
    }
}

fn draw_one(sh: &mut Shape, t: &SnapTerrain, deep: Option<&terrain_ice::DeepGrid>) {
    let brush = brush_of(t);
    // A prop's mask is drawn at its real footprint: the masks are authored with one unit about
    // the prop's radius (`tools/geom/masks.ts`, a wall ridge ±1.15 units for a footprint of
    // `radius`), and a unit's quad is six radii across, so the frame is `6 * radius`. A mine is
    // the one exception: its mask is authored in the mine quad's half extent (`MINE_HALF`, twice
    // `MINE_R`, `c3e6031.pretty.js:22209`), so it takes twice that. At the old `2 * radius` every
    // prop drew a third of its size and a wall stamp read as a tent.
    let quad = prop_scale(t.kind, t.radius);
    match t.kind {
        KIND_WALL => terrain_wall::draw(sh, brush, t, quad),
        KIND_WATER => terrain_water::draw_fallback(sh, brush, t, quad),
        KIND_ICE => {
            let under = terrain_ice::underlay(deep, t);
            terrain_ice::draw(sh, brush, t, quad, under.as_ref());
        }
        _ => prop(sh, brush, t, quad),
    }
}

/// The frame a prop's mask is drawn at, in points across (see [`draw_one`]).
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
fn prop(sh: &mut Shape, brush: crate::types::BrushId, t: &SnapTerrain, quad: f32) {
    let kind = kind_of(t.kind);
    let rgb = crate::battle::ground::terrain_color(kind);
    if kind == TerrainKind::Tree {
        tree(sh, brush, t, quad, rgb);
        return;
    }
    visuals::draw_terrain(sh, brush, t.pos, quad, terrain_detail::tint(rgb, 1.0));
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

#[cfg(test)]
#[path = "terrain_layer_tests.rs"]
mod tests;
