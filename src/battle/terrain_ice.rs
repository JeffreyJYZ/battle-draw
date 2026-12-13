//! Ice: the frost sheet, its lake tint, the Voronoi crack net and the glossy sheen.
//!
//! `ice.frag` (`fbb34fa.js`) mixes a land frost to a lake blue by the water under it, lays long
//! diagonal sheens over that, darkens the sheet as it cracks, and draws the edges of a jittered
//! Voronoi net as thin dark lines, each cell showing by its own hash roll against the sheet's
//! crack level. The net is a real polygon net, so it is rebuilt exactly (`terrain_net.rs`); the
//! sheet's crack and lake channels come from `IceSheet`, and the per-cell roll is the net's own
//! edge hash.
//!
//! The shader's green channel is per cell (`:24712-24719`), so a hole and a cracked neighbour
//! show differently there: `SnapTerrain.ice_cells` carries the mask and each cell's crack, and
//! `terrain_ice_cells` reads the window a sheet covers. A broken cell cuts a hole from the
//! fill and hides the net inside it; every net edge shows by the crack level at its own
//! midpoint instead of one mean for the whole sheet. The mean `IceSheet` stays the fallback
//! for a row without the per-cell channels.

use self::cells::{MASK_CUT, edge_crack, holes, in_loops, mask_at};
use super::terrain_cells::{Lattice, depth_key, runs, runs_with};
use super::terrain_detail::{alpha, bbox, line, mask, mix, rgba, smoothstep};
use super::terrain_ice_sheen;
#[cfg(test)]
use super::terrain_net::voronoi_edges;
use super::terrain_net::{MaskKey, voronoi_edges_cached};
use crate::sim::snapshot::SnapTerrain;
use crate::sim::terrain_ice::IceCells;
use crate::sim::terrain_mask::WaterCells;
use crate::types::{BrushId, Vec2};
use crate::visuals;
use rune::Shape;

/// `ice.frag` (`fbb34fa.js`): pale frost on land, bluer and glassier over water. The bundle's
/// land `(0.87, 0.94, 0.98)` is near-invisible on this field's white canvas at 720p (luma
/// 0.08 under white), so the land tint sits darker at the same hue: luma 0.16 under white,
/// still plainly paler than the lake blue. A recorded divergence, not parity.
pub const ICE_LAND: (f32, f32, f32) = (0.74, 0.87, 0.94);
pub const ICE_LAKE: (f32, f32, f32) = (0.66, 0.84, 0.94);
/// The crack net's cell, px (`ice.frag` `px / 16.0`), its line colour and how much of it shows.
pub const ICE_CELL: f32 = 16.0;
const CRACK_INK: (f32, f32, f32) = (0.42, 0.6, 0.72);
/// How far a cell's hash roll reaches against the sheet's crack level: `step(hash, crack*1.3)`
/// (`ice.frag`), so a more cracked sheet shows more of the net.
pub const ICE_SHOW: f32 = 1.3;
/// The thin bluer line along the sheet's edge, `vec3(0.5, 0.7, 0.84)` at 0.75.
const RIM: (f32, f32, f32) = (0.5, 0.7, 0.84);

/// The frost ink at a sheet's crack level: `mix(c, c*(0.82, 0.9, 0.95), 0.6*smoothstep(0.5, 1, crack))`
/// (`ice.frag`). Shared with the layer pass, which paints the same ink along a bridged run.
pub fn base_color(crack: f32) -> (f32, f32, f32) {
    let wear = 0.6 * smoothstep(0.5, 1.0, crack);
    mix(
        ICE_LAND,
        (ICE_LAND.0 * 0.82, ICE_LAND.1 * 0.9, ICE_LAND.2 * 0.95),
        wear,
    )
}

/// Draw one ice sheet: frost, lake tint, sheen, crack net and edge line. `under` is the
/// per-cell water under it when the row itself carries none (`underlay`). `rim` draws the
/// sheet's edge line; a dab bridged into a run passes false, so no seam crosses the sheet.
pub fn draw(
    sh: &mut Shape,
    brush: BrushId,
    t: &SnapTerrain,
    quad: f32,
    under: Option<&WaterCells>,
    rim: bool,
) {
    let loops = mask(brush, t.pos, quad);
    let sheet = t.ice.unwrap_or_default();
    let wear = 0.6 * smoothstep(0.5, 1.0, sheet.crack);
    let base = base_color(sheet.crack);
    // The sheet carries its own chip as a hole in the mask, so one fill is the shape; the
    // per-cell mask adds the broken cells as further holes of the same even-odd fill.
    let area = bbox(&loops);
    let cells = t.ice_cells.as_ref();
    let cut = cells.map(|ic| holes(ic, area, |p| in_loops(&loops, p)));
    match &cut {
        Some(h) if !h.is_empty() => {
            visuals::draw_terrain_cut(sh, brush, t.pos, quad, rgba(base), h);
        }
        _ => visuals::draw_terrain(sh, brush, t.pos, quad, rgba(base)),
    }
    // Over water it reads bluer: `mix(land, lake, smoothstep(0.2, 0.8, t.b))`, the water's
    // softened deep mask under the sheet (`c3:24708`), drawn per cell when the row carries that
    // field or a water row under it does. Without either, the lake flag's inset stands in.
    match under.or(t.water.as_ref()) {
        Some(under) => lake_tint(sh, t, under, wear, cells),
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
    // Glossy streaks: the bright crosses of the shader's crossed-sine sheen, clipped to the
    // sheet and to its live cells.
    let (x0, y0, x1, y1) = area;
    match cells {
        Some(ic) => terrain_ice_sheen::draw_clipped(sh, &loops, (x0, y0, x1, y1), ic),
        None => terrain_ice_sheen::draw(sh, &loops, (x0, y0, x1, y1)),
    }
    // Cracks: the net's edges, each cell showing by its own roll against the crack level
    // where it lies, or the sheet's mean when the row carries no per-cell channel.
    if sheet.crack > 0.0 || cells.is_some() {
        let key = MaskKey::of(brush, t.pos, quad, ICE_CELL);
        for (roll, edge) in voronoi_edges_cached(key, &loops, ICE_CELL).iter() {
            let level = cells.map_or(sheet.crack, |ic| edge_crack(ic, edge));
            if *roll <= level * ICE_SHOW {
                line(sh, edge, 1.0, alpha(CRACK_INK, 0.85));
            }
        }
    }
    if rim && let Some(outer) = loops.first() {
        // The bundle's rim at 0.75 over its near-white land vanished with the land; at this
        // tint a heavier line keeps the edge at 720p.
        line(sh, outer, 1.75, alpha(RIM, 0.85));
    }
}

/// Depth bands the lake underlay is batched to: one fill per run of like cells.
pub const ICE_TINT_BANDS: u32 = 8;

/// The lake tint per cell: the water's softened deep mask under the sheet, each run filled at
/// the shader's `smoothstep(0.2, 0.8, mask)` so the blue follows the deep water instead of
/// covering the whole sheet.
fn lake_tint(
    sh: &mut Shape,
    t: &SnapTerrain,
    under: &WaterCells,
    wear: f32,
    cells: Option<&IceCells>,
) {
    if under.is_empty() {
        return;
    }
    let lat = Lattice::of(under, t.pos, t.radius);
    let mut rs = match cells {
        Some(ic) => runs_with(
            &lat,
            |i| {
                let p = [
                    lat.left(i % lat.cols) + lat.cell * 0.5,
                    lat.top(i / lat.cols) + lat.cell * 0.5,
                ];
                mask_at(ic, p) > MASK_CUT
            },
            |i| depth_key(under, i, ICE_TINT_BANDS),
        ),
        None => runs(under, &lat, ICE_TINT_BANDS),
    };
    rs.sort_by_key(|r| r.key());
    let lake = mix(
        ICE_LAKE,
        (ICE_LAKE.0 * 0.82, ICE_LAKE.1 * 0.9, ICE_LAKE.2 * 0.95),
        wear,
    );
    let mut i = 0;
    while i < rs.len() {
        let band = rs[i];
        let a = smoothstep(0.2, 0.8, band.depth(ICE_TINT_BANDS));
        let mut path = rune::shape::Path::new();
        while i < rs.len() && rs[i].key() == band.key() {
            let [x0, y0, x1, y1] = rs[i].rect;
            path = path.polygon(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
            i += 1;
        }
        if a > 0.0 {
            *sh = std::mem::take(sh).fill_path_with(
                &path,
                rune::shape::FillRule::NonZero,
                alpha(lake, a),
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

#[cfg(test)]
#[path = "terrain_ice_mix_tests.rs"]
mod mix_tests;

#[path = "terrain_ice_cells.rs"]
pub(super) mod cells;

#[cfg(test)]
#[path = "terrain_ice_cells_tests.rs"]
mod cells_tests;
