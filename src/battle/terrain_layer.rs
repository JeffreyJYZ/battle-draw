//! The painted terrain: each kind as the mask its own fragment shader samples.
//!
//! The three ground layers are shaders over a per-cell mask, not flat fills
//! (`c3e6031.pretty.js:22220` water, `:22224` ice, `:22228` walls). `src/visuals` holds the masks
//! themselves (`tools/geom/masks.ts` generates them), so this file only says which colour each
//! layer's shading lands on and which of the shader's own layers can be drawn without a texture.
//!
//! What is here is the part of each shader that is geometry: a wall's face under its top, the
//! water's two depth steps. What is not here is every term that needs a noise field or a
//! derivative: stone courses, watermark wobble, ice's Voronoi cracks. Those are named at the end
//! of each arm so the gap is recorded rather than silently dropped.

use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::types::Vec2;
use crate::visuals;
use rune::{Color, Shape};

/// Extracted wall fill, the terrain toolbar's own `look.color` (`c3e6031.pretty.js:678905`,
/// module 614's `k`): `rgb(102, 100, 98)`.
const WALL_FILL: (f32, f32, f32) = (102.0 / 255.0, 100.0 / 255.0, 98.0 / 255.0);
/// Extracted from `walls.frag` (`:22228`): a wall's top is its colour lifted this much, and the
/// face hanging under it this much darker.
const WALL_TOP_LIGHT: f32 = 1.21;
const WALL_FACE_DARK: f32 = 0.68;
/// Extracted `WALL_HEIGHT` px (`:22228`): the face hangs this far below the ridge's top.
const WALL_FACE_PX: f32 = 7.0;
/// Extracted `WALL_SHADOW` px and `SHADOW` alpha (`:22228`): the soft shadow on the ground below.
const WALL_SHADOW_PX: f32 = 4.0;
const WALL_SHADOW_ALPHA: f32 = 0.144;

/// Extracted from `water.frag` (`:22220`): the shallow band at the shore, and the deep it steps to.
const WATER_BAND: (f32, f32, f32) = (0.56, 0.85, 0.88);
const WATER_DEEP: (f32, f32, f32) = (0.34, 0.68, 0.87);
/// How much smaller the deep reads than the whole band, and how far it sits below the middle: the
/// shader ramps from one to the other across the mask's green channel, which this port has no
/// texture for, so the two steps are drawn as nested footprints instead.
const WATER_DEEP_SCALE: f32 = 0.82;
const WATER_DEEP_DROP: f32 = 0.14;

/// Extracted from `ice.frag` (`:22224`): pale frost on land, bluer and glassier over water.
const ICE_LAND: (f32, f32, f32) = (0.87, 0.94, 0.98);
const ICE_LAKE: (f32, f32, f32) = (0.66, 0.84, 0.94);

/// Kinds, in `SnapTerrain::kind`'s numbering (`src/sim/snapshot.rs`).
const KIND_WALL: u8 = 0;
const KIND_WATER: u8 = 1;
const KIND_ICE: u8 = 2;

fn tint(rgb: (f32, f32, f32), k: f32) -> Color {
    Color {
        r: (rgb.0 * k).min(1.0),
        g: (rgb.1 * k).min(1.0),
        b: (rgb.2 * k).min(1.0),
        a: 1.0,
    }
}

fn flat(rgb: (f32, f32, f32)) -> Color {
    tint(rgb, 1.0)
}

/// The brush each kind is drawn from: the catalogue's terrain brushes are ids 22..28 in kind
/// order (`src/sim/terrain.rs`).
fn brush_of(t: &SnapTerrain) -> crate::types::BrushId {
    crate::types::BrushId(22 + t.kind as u32)
}

/// Paint every terrain footprint, in the order the snapshot carries them (the sim's own, so a
/// later stamp covers an earlier one as it does in the reference's layer pass).
pub fn draw(sh: &mut Shape, snap: &Snapshot) {
    for t in &snap.terrains {
        draw_one(sh, t);
    }
}

fn draw_one(sh: &mut Shape, t: &SnapTerrain) {
    let brush = brush_of(t);
    // A prop's own quad: the reference draws each of these on a fixed-size quad from its radius
    // (`MINE_HALF` for a mine, `PEEL_HALF` for a peel), so the layer scale is its footprint's
    // width, as the terrain mask itself is authored across ±1.15 radii (`tools/geom/masks.ts`).
    let quad = t.radius * 2.0;
    match t.kind {
        KIND_WALL => wall(sh, brush, t, quad),
        KIND_WATER => water(sh, brush, t, quad),
        KIND_ICE => {
            // The sheet carries its own chip as a hole in the mask, so one fill is the shape.
            visuals::draw_terrain(sh, brush, t.pos, quad, flat(ICE_LAND));
            // Over water the sheet reads bluer; the snapshot has no water underlay, so the lake
            // tint is drawn as a smaller sheet inside the same outline.
            visuals::draw_terrain(
                sh,
                brush,
                Vec2 {
                    x: t.pos.x,
                    y: t.pos.y + quad * 0.03,
                },
                quad * 0.8,
                flat(ICE_LAKE),
            );
            // Not drawn: the Voronoi crack net and its sheen streaks (`:22224`), which need the
            // mask's green channel and a per-pixel derivative.
        }
        _ => prop(sh, brush, t, quad),
    }
}

/// A wall: its ridge top, the face hanging under it, and the shadow on the ground below. All
/// three are the same mask, dropped by the shader's own px offsets.
fn wall(sh: &mut Shape, brush: crate::types::BrushId, t: &SnapTerrain, quad: f32) {
    // The shadow first, under everything the wall stands on.
    visuals::draw_terrain(
        sh,
        brush,
        Vec2 {
            x: t.pos.x - 1.5,
            y: t.pos.y + WALL_FACE_PX + WALL_SHADOW_PX,
        },
        quad,
        Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: WALL_SHADOW_ALPHA,
        },
    );
    // The face: the ridge dropped by `WALL_HEIGHT`, so only the band under the top shows.
    visuals::draw_terrain(
        sh,
        brush,
        Vec2 {
            x: t.pos.x,
            y: t.pos.y + WALL_FACE_PX,
        },
        quad,
        tint(WALL_FILL, WALL_FACE_DARK),
    );
    visuals::draw_terrain(sh, brush, t.pos, quad, tint(WALL_FILL, WALL_TOP_LIGHT));
    // Not drawn: the block courses and flagstone joints, the chips knocked out of a damaged
    // wall's edge and its crack net (`:22228`). All of them read the mask's green channel (how
    // knocked about it is), and nothing in this port damages a wall: `Terrain::max_hp` is 0 for
    // every kind but the barrel and the tree, so the state they need does not exist.
}

/// Water: the shallow band at the shore, then the deep inside it.
fn water(sh: &mut Shape, brush: crate::types::BrushId, t: &SnapTerrain, quad: f32) {
    visuals::draw_terrain(sh, brush, t.pos, quad, flat(WATER_BAND));
    visuals::draw_terrain(
        sh,
        brush,
        Vec2 {
            x: t.pos.x,
            y: t.pos.y + quad * WATER_DEEP_DROP,
        },
        quad * WATER_DEEP_SCALE,
        flat(WATER_DEEP),
    );
    // Not drawn: the shoreline wobble, the drifting wave bands, the ripple crests and the thin
    // dark line along each depth step (`:22220`). Each needs a glyph-space noise sample or a
    // texture derivative the shape pass cannot supply.
}

/// A destructible prop draws as its own silhouette: a mine, a peel, a barrel, a tree. Their
/// shading is per-primitive in the shader (a mine's lid and plate, a peel's three flaps), so
/// this is one fill in the prop's colour.
fn prop(sh: &mut Shape, brush: crate::types::BrushId, t: &SnapTerrain, quad: f32) {
    let rgb = crate::battle::ground::terrain_color(kind_of(t.kind));
    visuals::draw_terrain(sh, brush, t.pos, quad, flat(rgb));
}

/// Map a snapshot kind back onto the sim's enum, for the palette lookup.
fn kind_of(kind: u8) -> crate::sim::terrain::TerrainKind {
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
