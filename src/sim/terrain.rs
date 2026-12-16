//! Terrain kinds, the brush table, and their numbers. Per-tick effects are in
//! [`super::terrain_hazards`]; the non-circular footprints are in
//! [`super::terrain_shape`], re-exported here so callers keep one import path.

use crate::types::{BrushId, Vec2};

#[path = "mine_state.rs"]
pub mod mine_state;

pub use super::terrain_consts::{
    BANANA_SLIP, BARREL_DAMAGE, BARREL_MIN_FALLOFF, BARREL_RADIUS, ICE_FRICTION, ICE_HP,
    MINE_DAMAGE, MINE_PLATE, MINE_RADIUS,
};
pub use super::terrain_shape::{
    Shape, TREE_CANOPY, WALL_ASPECT, canopy_radius, contains, contains_inflated,
};

/// Retired: the global water pace. The bundle has **no** global factor; a unit
/// declares its own `waterPace` (`c3e6031.pretty.js:12135`) and only a unit that
/// declares none falls through to the size-based `wade` in
/// [`super::terrain_hazards::wade_pace`]. Kept so an older reader still compiles;
/// nothing in the sim applies it.
#[allow(dead_code)]
pub const WATER_PACE: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainKind {
    Wall,
    Water,
    Ice,
    Mines,
    Banana,
    Barrel,
    Tree,
}

#[derive(Clone, Debug)]
pub struct Terrain {
    pub kind: TerrainKind,
    pub pos: Vec2,
    pub radius: f32,
    pub hp: f32,
    pub shape: Shape,
    /// A Banana peel that has drifted onto deep water (`t.peels.afloat`, read
    /// at `c3e6031.pretty.js:62-65`): it floats, so it stops slipping bodies and
    /// it splashes once as it enters. Every other terrain keeps it false.
    pub afloat: bool,
}

impl Terrain {
    /// True when `p` lies on this footprint, this close to its centre.
    pub fn contains(&self, p: Vec2) -> bool {
        contains(self.shape, self.pos, self.radius, p)
    }

    /// True when `p`, inflated by `br`, touches this footprint (for a slip or a
    /// trigger, where a body's edge counts).
    pub fn contains_inflated(&self, p: Vec2, br: f32) -> bool {
        contains_inflated(self.shape, self.pos, self.radius, p, br)
    }

    /// Extracted tree canopy disc: a tree's leaves cover `TREE_CANOPY` times its
    /// trunk radius. `None` for every other kind.
    pub fn canopy_radius(&self) -> Option<f32> {
        canopy_radius(self.kind, self.radius)
    }

    /// Per-cell water depth, the ramp `water.frag` samples; `None` when this
    /// footprint is not water (`terrain_mask::water_cells`).
    pub fn water_cells(&self) -> Option<super::terrain_mask::WaterCells> {
        super::terrain_mask::water_cells(self)
    }

    /// The ice sheet's crack level and lake tint; `None` when this footprint is
    /// not ice. `around` is the world's terrain, as the underlay follows what
    /// the sheet was drawn over.
    pub fn ice_sheet(&self, around: &[Terrain]) -> Option<super::terrain_ice::IceSheet> {
        super::terrain_ice::ice_sheet(self, around)
    }
}

/// The footprint a kind takes at a given hosted radius. A wall is a ridge box, a
/// tree's trunk a circle but its canopy wider; everything else a circle.
pub fn shape_for(kind: TerrainKind, _radius: f32) -> Shape {
    super::terrain_shape::shape_for(kind)
}

/// Extracted: the seven terrain brushes are brush ids 22..28 in the catalogue
/// order (`src/data.rs`: Wall, Water, Ice, Mines, Banana Peel, Barrel, Tree),
/// and the reference paints them as terrain tools, not units
/// (`c3e6031.pretty.js:9757-9786`).
pub fn kind_for_brush(brush: u32) -> Option<TerrainKind> {
    Some(match brush {
        22 => TerrainKind::Wall,
        23 => TerrainKind::Water,
        24 => TerrainKind::Ice,
        25 => TerrainKind::Mines,
        26 => TerrainKind::Banana,
        27 => TerrainKind::Barrel,
        28 => TerrainKind::Tree,
        _ => return None,
    })
}

/// The catalogue brush id for a kind, so the renderer can look up its
/// silhouette (brush 22 + kind index). `src/battle/view.rs` reads the kind
/// number instead; kept for the palette and any later caller.
#[allow(dead_code)]
pub fn brush_for_kind(kind: TerrainKind) -> BrushId {
    BrushId(match kind {
        TerrainKind::Wall => 22,
        TerrainKind::Water => 23,
        TerrainKind::Ice => 24,
        TerrainKind::Mines => 25,
        TerrainKind::Banana => 26,
        TerrainKind::Barrel => 27,
        TerrainKind::Tree => 28,
    })
}

/// Extracted props keep a body HP so a blast can destroy them: Barrel `maxHp`
/// 45, Tree `maxHp` 700 (`c3e6031.pretty.js:18114`, `23498`). Everything else
/// is a painted field with no HP.
pub fn max_hp(kind: TerrainKind) -> f32 {
    match kind {
        TerrainKind::Barrel => 45.0,
        TerrainKind::Tree => 700.0,
        // An ice sheet is a field of hp-1 cells (`c3e6031.pretty.js:1276-1278`);
        // the port keeps one hp for the whole sheet.
        TerrainKind::Ice => ICE_HP,
        _ => 0.0,
    }
}

/// Painted footprint radius per terrain kind, from the extracted prop radii and
/// silhouette aspects: Wall 14 (aspect 2.5), Water/Ice 20, Mines 9.45
/// (`MINE_R`), Banana 16 (`PEEL_HALF`), Barrel 9, Tree 5.5
/// (`c3e6031.pretty.js:18100`, `23490`).
pub fn terrain_radius(kind: TerrainKind) -> f32 {
    match kind {
        TerrainKind::Wall => 14.0,
        TerrainKind::Water | TerrainKind::Ice => 20.0,
        TerrainKind::Mines => 9.45,
        TerrainKind::Banana => 16.0,
        TerrainKind::Barrel => 9.0,
        TerrainKind::Tree => 5.5,
    }
}

pub fn blocks(kind: TerrainKind) -> bool {
    // Barrel and Tree are destructible props, not walls: the extraction walks
    // through them and they explode or fall (`c3e6031.pretty.js:18100`,
    // `23489`), so only a painted wall keeps a body out.
    matches!(kind, TerrainKind::Wall)
}

/// Distance between the stamps of a terrain stroke, px.
///
/// A ground layer is stamped at twice its footprint radius. The tree is a unit
/// prop in the bundle (`unit_tree.js`) with its own `brushSpacing` 30, wider
/// than its 5.5 footprint: at 2 radii a stroke of trees merges into a hedge.
pub fn stamp_spacing(kind: TerrainKind) -> f32 {
    match kind {
        TerrainKind::Tree => 30.0,
        _ => (terrain_radius(kind) * 2.0).max(6.0),
    }
}

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;
