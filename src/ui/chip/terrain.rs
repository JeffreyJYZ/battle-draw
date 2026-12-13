//! The terrain chip painter: one small vector drawing per terrain kind, in the reference
//! crop's own colours and shapes (`ref-04-terrain.png`).
//!
//! These colours are fixed per kind and no team or body tint is accepted, so a grey wall or
//! olive mine can never be normalised into the red the unit tint made of a grey hue.

#[path = "terrain_geo.rs"]
mod geo;
#[path = "terrain_props.rs"]
mod props;
#[path = "terrain_shapes.rs"]
mod shapes;

use crate::types::{Brush, BrushCategory};
use rune::Shape;

type Pt = [f32; 2];
type Srgb = (f32, f32, f32);

/// Whether `brush` is a terrain brush (its category is the tab the palette shows it on).
pub fn is_terrain(brush: &Brush) -> bool {
    brush.category == BrushCategory::Terrain
}

/// Draw a terrain brush into the square `(ox, oy)` with side `s`. False when the brush id is
/// not one of the seven, so the caller keeps its disc fallback.
pub fn draw(sh: &mut Shape, brush: &Brush, origin: (f32, f32), side: f32) -> bool {
    let b = (origin.0, origin.1, side.max(1.0));
    match brush.id.0 {
        22 => shapes::wall(sh, b),
        23 => shapes::water(sh, b),
        24 => shapes::ice(sh, b),
        25 => shapes::mines(sh, b),
        26 => props::banana(sh, b),
        27 => props::barrel(sh, b),
        28 => props::tree(sh, b),
        _ => return false,
    }
    true
}

#[cfg(test)]
#[path = "terrain_raster.rs"]
pub(super) mod raster;

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "terrain_tests_more.rs"]
mod tests_more;
