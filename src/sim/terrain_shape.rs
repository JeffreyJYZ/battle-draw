//! Terrain footprints: the extracted non-circular shapes.
//!
//! Split from `terrain.rs` so each file keeps one responsibility: this one owns
//! *where a painted prop occupies space*, and `terrain.rs` owns the kind table
//! and their numbers.

use crate::sim::fmath::Det;
use crate::types::Vec2;

use super::terrain::TerrainKind;

/// A terrain footprint: the reference's shapes are not all circles. A wall is a
/// wide, shallow box (a low stone ridge, drawn 2.5× as wide as deep); a water or
/// ice field is a disc; a tree's collision is its narrow trunk while its canopy
/// is a wider disc drawn above it. The extracted props carry only a radius, so
/// the aspect and canopy are the reference's own silhouette constants applied to
/// that radius, labelled below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Axis-aligned box: half-width `radius`, half-depth `radius / aspect`.
    Box { aspect: f32 },
    /// A disc of `radius`.
    Circle,
}

/// Extracted wall ridge aspect: a wall is drawn 2.5× as wide as it is deep (its
/// shader builds it `WALL_HEIGHT` 7 px tall from a 1-cell-wide top, and the app
/// stamps it as a wide flat ridge, `c3e6031:22228` wall shader). The port uses
/// the silhouette's horizontal stretch as the footprint aspect.
pub const WALL_ASPECT: f32 = 2.5;

/// Extracted tree canopy radius over trunk radius (`c3e6031:26243`, `26816`: a
/// tree's drawn body is `Fe` 3.2× its collision radius, the canopy the leaves in
/// front of a perched sniper come from).
pub const TREE_CANOPY: f32 = 3.2;

/// True when `p` lies on a footprint of this shape and radius.
pub fn contains(shape: Shape, c: Vec2, radius: f32, p: Vec2) -> bool {
    match shape {
        Shape::Circle => (p.x - c.x).det_powi(2) + (p.y - c.y).det_powi(2) <= radius * radius,
        Shape::Box { aspect } => {
            let half_w = radius;
            let half_h = radius / aspect.max(0.01);
            (p.x - c.x).abs() <= half_w && (p.y - c.y).abs() <= half_h
        }
    }
}

/// True when `p`, inflated by `br`, touches a footprint (for a slip or a
/// trigger, where a body's edge counts).
pub fn contains_inflated(shape: Shape, c: Vec2, radius: f32, p: Vec2, br: f32) -> bool {
    match shape {
        Shape::Circle => {
            (p.x - c.x).det_powi(2) + (p.y - c.y).det_powi(2) <= (radius + br) * (radius + br)
        }
        Shape::Box { aspect } => {
            let half_w = radius + br;
            let half_h = radius / aspect.max(0.01) + br;
            (p.x - c.x).abs() <= half_w && (p.y - c.y).abs() <= half_h
        }
    }
}

/// The footprint a kind takes at a given hosted radius. A wall is a ridge box,
/// a tree's trunk a circle but its canopy wider; everything else a circle.
pub fn shape_for(kind: TerrainKind) -> Shape {
    match kind {
        TerrainKind::Wall => Shape::Box {
            aspect: WALL_ASPECT,
        },
        _ => Shape::Circle,
    }
}

/// Extracted tree canopy disc: a tree's leaves cover `TREE_CANOPY` times its
/// trunk radius. `None` for every other kind.
pub fn canopy_radius(kind: TerrainKind, radius: f32) -> Option<f32> {
    if kind == TerrainKind::Tree {
        Some(radius * TREE_CANOPY)
    } else {
        None
    }
}
