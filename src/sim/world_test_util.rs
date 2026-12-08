//! Test helpers for [`super::world`], split out to keep that file under the
//! repo's per-file cap.

use crate::sim::terrain::{self, Terrain};

/// A terrain entry, for tests and hazard wiring.
pub fn mk_terrain(kind: terrain::TerrainKind, pos: crate::types::Vec2, radius: f32) -> Terrain {
    Terrain {
        kind,
        pos,
        radius,
        hp: terrain::max_hp(kind),
        shape: terrain::shape_for(kind, 0.0),
        afloat: false,
    }
}
