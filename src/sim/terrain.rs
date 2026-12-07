//! Terrain kinds and their constants. Per-tick effects are in
//! [`super::terrain_hazards`].

use crate::types::{BrushId, Vec2};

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

/// Extracted water pace factor (`k = 0.6`).
pub const WATER_PACE: f32 = 0.6;
/// Extracted ice friction.
pub const ICE_FRICTION: f32 = 0.3;
/// Extracted banana slip factor.
pub const BANANA_SLIP: f32 = -0.4;
/// Extracted mine trigger radius and damage. Radius `MINE_R` 9.45 plus its
/// plate `MINE_PLATE_R` 5.46 is the extraction's 9.45 body with a 5.46 plate
/// (`c3e6031.pretty.js:14367-14368`); the blast damage is the barrel-class
/// explosion the extraction routes through the same blast applier.
pub const MINE_RADIUS: f32 = 9.45;
#[allow(dead_code)]
pub const MINE_PLATE: f32 = 5.46;
pub const MINE_DAMAGE: f32 = 110.0;

pub fn blocks(kind: TerrainKind) -> bool {
    // Barrel and Tree are destructible props, not walls: the extraction walks
    // through them and they explode or fall (`c3e6031.pretty.js:18100`,
    // `23489`), so only a painted wall keeps a body out.
    matches!(kind, TerrainKind::Wall)
}

/// Extracted water pace helper, kept beside the constant so a caller that wants
/// the factor without a world can read it. `apply_fluids` writes the same value
/// onto the unit.
#[allow(dead_code)]
pub fn water_pace_factor(on_water: bool, base: f32) -> f32 {
    if on_water { base } else { 1.0 }
}

#[allow(dead_code)]
pub fn ice_friction(on_ice: bool) -> f32 {
    if on_ice { ICE_FRICTION } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_blocks() {
        assert!(blocks(TerrainKind::Wall));
        assert!(!blocks(TerrainKind::Water));
    }

    #[test]
    fn water_pace_constant() {
        assert!((water_pace_factor(true, WATER_PACE) - 0.6).abs() < 1e-6);
    }

    #[test]
    fn the_seven_terrain_brushes_map_to_kinds() {
        for (brush, kind) in [
            (22, TerrainKind::Wall),
            (23, TerrainKind::Water),
            (24, TerrainKind::Ice),
            (25, TerrainKind::Mines),
            (26, TerrainKind::Banana),
            (27, TerrainKind::Barrel),
            (28, TerrainKind::Tree),
        ] {
            assert_eq!(kind_for_brush(brush), Some(kind));
            assert_eq!(brush_for_kind(kind).0, brush);
        }
        // A unit brush is not terrain.
        assert_eq!(kind_for_brush(0), None);
        assert_eq!(kind_for_brush(28), Some(TerrainKind::Tree));
        assert_eq!(kind_for_brush(29), None);
    }
}
