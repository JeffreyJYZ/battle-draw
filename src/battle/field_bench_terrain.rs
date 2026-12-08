//! The bench's terrain rows: every kind the field draws, with a lake under each ice sheet so the
//! per-cell water underlay is measured as it is in a battle, not just its boolean fallback.

use crate::sim::snapshot::SnapTerrain;
use crate::sim::terrain::{Shape as Foot, Terrain, TerrainKind};
use crate::types::Vec2;
use crate::ui::theme as t;

fn foot(kind: TerrainKind, pos: Vec2, radius: f32) -> Terrain {
    Terrain {
        kind,
        pos,
        radius,
        hp: 0.4,
        shape: Foot::Circle,
        afloat: false,
    }
}

fn terrain(i: usize) -> SnapTerrain {
    // All seven kinds, so the bench measures every layer's full shading, the tree's canopy
    // included, not just the three ground shaders.
    let kind = (i % 7) as u8;
    let pos = Vec2 {
        x: (i as f32 * 57.0) % t::CANVAS_W,
        y: (i as f32 * 41.0) % t::CANVAS_H,
    };
    let radius = 16.0;
    let mut t = SnapTerrain {
        kind,
        pos,
        radius,
        canopy: if kind == 6 { 16.0 * 3.2 } else { 0.0 },
        ..SnapTerrain::default()
    };
    // The fluid rows carry the channels a live snapshot publishes, so the per-cell water and
    // ice paths are measured too, not just their base fills.
    if kind == 1 {
        t.water = foot(TerrainKind::Water, pos, radius).water_cells();
    } else if kind == 2 {
        t.ice = foot(TerrainKind::Ice, pos, radius).ice_sheet(&[]);
    }
    t
}

/// The terrain rows: every footprint, plus a water row under each ice sheet, with the ice reading
/// it, so the per-cell lake underlay is measured as it is in a battle and not just its fallback.
pub(super) fn terrains(n: usize) -> Vec<SnapTerrain> {
    let mut out = Vec::with_capacity(n + n / 7);
    for i in 0..n {
        let mut ice = terrain(i);
        if ice.kind == 2 {
            let wet = foot(TerrainKind::Water, ice.pos, ice.radius);
            let mut w = terrain(i);
            w.kind = 1;
            w.ice = None;
            w.water = wet.water_cells();
            ice.ice = foot(TerrainKind::Ice, ice.pos, ice.radius).ice_sheet(&[wet]);
            out.push(w);
        }
        out.push(ice);
    }
    out
}
