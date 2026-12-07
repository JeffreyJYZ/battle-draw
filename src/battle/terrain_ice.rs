//! Ice: the frost sheet, its lake tint, the Voronoi crack net and the glossy sheen.
//!
//! `ice.frag` (`fbb34fa.js`) mixes a land frost to a lake blue by the water under it, lays long
//! diagonal sheens over that, darkens the sheet as it cracks, and draws the edges of a jittered
//! Voronoi net as thin dark lines, each cell showing by its own hash roll against the sheet's
//! crack level. The net is a real polygon net, so it is rebuilt exactly (`terrain_net.rs`); the
//! sheet's crack and lake channels come from `IceSheet`, and the per-cell roll is the net's own
//! edge hash.

use super::terrain_cells::{Lattice, runs};
use super::terrain_detail::{alpha, bbox, clip_segment, line, mask, mix, rgba, smoothstep};
use super::terrain_net::voronoi_edges;
use crate::sim::snapshot::SnapTerrain;
use crate::sim::terrain_mask::WaterCells;
use crate::types::{BrushId, Vec2};
use crate::visuals;
use rune::Shape;

/// `ice.frag` (`fbb34fa.js`): pale frost on land, bluer and glassier over water.
pub const ICE_LAND: (f32, f32, f32) = (0.87, 0.94, 0.98);
pub const ICE_LAKE: (f32, f32, f32) = (0.66, 0.84, 0.94);
/// The crack net's cell, px (`ice.frag` `px / 16.0`), its line colour and how much of it shows.
pub const ICE_CELL: f32 = 16.0;
const CRACK_INK: (f32, f32, f32) = (0.42, 0.6, 0.72);
/// How far a cell's hash roll reaches against the sheet's crack level: `step(hash, crack*1.3)`
/// (`ice.frag`), so a more cracked sheet shows more of the net.
pub const ICE_SHOW: f32 = 1.3;
/// The thin bluer line along the sheet's edge, `vec3(0.5, 0.7, 0.84)` at 0.75.
const RIM: (f32, f32, f32) = (0.5, 0.7, 0.84);

/// The shader's sheen field (`ice.frag`): two crossed sines along the diagonals.
pub fn sheen(x: f32, y: f32) -> f32 {
    ((x - y * 0.6) * 0.045).sin() * ((x * 0.4 + y) * 0.013).sin()
}

/// Draw one ice sheet: frost, lake tint, sheen streaks, crack net and edge line. `under` is the
/// per-cell water under it when the row itself carries none (`underlay`).
pub fn draw(
    sh: &mut Shape,
    brush: BrushId,
    t: &SnapTerrain,
    quad: f32,
    under: Option<&WaterCells>,
) {
    let loops = mask(brush, t.pos, quad);
    let sheet = t.ice.unwrap_or_default();
    // The sheet darkens as it cracks: `mix(c, c*(0.82, 0.9, 0.95), 0.6*smoothstep(0.5, 1, crack))`.
    let wear = 0.6 * smoothstep(0.5, 1.0, sheet.crack);
    let base = mix(
        ICE_LAND,
        (ICE_LAND.0 * 0.82, ICE_LAND.1 * 0.9, ICE_LAND.2 * 0.95),
        wear,
    );
    // The sheet carries its own chip as a hole in the mask, so one fill is the shape.
    visuals::draw_terrain(sh, brush, t.pos, quad, rgba(base));
    // Over water it reads bluer: the blue channel is the water's softened deep mask under the
    // sheet (`c3:24708`), drawn per cell when the row carries that field or a water row under it
    // does. Without either, the one inset sheet the lake flag asks for stands in.
    match under.or(t.water.as_ref()) {
        Some(under) => lake_tint(sh, t, under),
        None if sheet.lake => {
            visuals::draw_terrain(
                sh,
                brush,
                Vec2 {
                    x: t.pos.x,
                    y: t.pos.y + quad * 0.03,
                },
                quad * 0.8,
                rgba(ICE_LAKE),
            );
        }
        None => {}
    }
    // Glossy streaks: the bright diagonals of the sheen field, clipped to the sheet and anchored
    // on its middle so a shallow sheet is actually crossed.
    let (x0, y0, x1, y1) = bbox(&loops);
    let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    for k in 0..2 {
        let c = (k as f32 - 0.5) * (y1 - y0) * 1.2;
        let at = |x: f32| [x, cy + (x - cx) / 0.6 + c];
        for run in clip_segment(&loops, at(x0), at(x1), 2.0) {
            // The streak is the sheen field's bright half, not a straight line: keep the runs
            // where the shader's product is positive.
            let mut seg: Vec<[f32; 2]> = Vec::new();
            for p in run {
                if sheen(p[0], p[1]) > 0.2 {
                    seg.push(p);
                } else {
                    line(sh, &seg, 2.5, alpha((1.0, 1.0, 1.0), 0.3));
                    seg.clear();
                }
            }
            line(sh, &seg, 2.5, alpha((1.0, 1.0, 1.0), 0.3));
        }
    }
    // Cracks: the net's edges, each cell showing by its own roll against the sheet's level.
    if sheet.crack > 0.0 {
        for (roll, edge) in voronoi_edges(&loops, ICE_CELL) {
            if roll <= sheet.crack * ICE_SHOW {
                line(sh, &edge, 1.0, alpha(CRACK_INK, 0.85));
            }
        }
    }
    if let Some(outer) = loops.first() {
        line(sh, outer, 1.0, alpha(RIM, 0.75));
    }
}

/// Depth bands the lake underlay is batched to: one fill per run of like cells.
pub const ICE_TINT_BANDS: u32 = 8;

/// The lake tint per cell: the water's softened deep mask under the sheet, each run
/// filled at that mask's alpha, so the blue follows the deep water instead of the whole sheet.
fn lake_tint(sh: &mut Shape, t: &SnapTerrain, under: &WaterCells) {
    if under.is_empty() {
        return;
    }
    let lat = Lattice::of(under, t.pos, t.radius);
    let mut rs = runs(under, &lat, ICE_TINT_BANDS);
    rs.sort_by_key(|r| r.key());
    let mut i = 0;
    while i < rs.len() {
        let band = rs[i];
        let d = band.depth(ICE_TINT_BANDS);
        let mut path = rune::shape::Path::new();
        while i < rs.len() && rs[i].key() == band.key() {
            let [x0, y0, x1, y1] = rs[i].rect;
            path = path.polygon(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
            i += 1;
        }
        if d > 0.0 {
            *sh = std::mem::take(sh).fill_path_with(
                &path,
                rune::shape::FillRule::NonZero,
                alpha(ICE_LAKE, d * 0.9),
            );
        }
    }
}

#[path = "terrain_ice_under.rs"]
mod under;
pub use under::{DeepGrid, deep_grid, underlay};

#[cfg(test)]
#[path = "terrain_ice_tests.rs"]
mod tests;
