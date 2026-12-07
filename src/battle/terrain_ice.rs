//! Ice: the frost sheet, its lake tint, the Voronoi crack net and the glossy sheen.
//!
//! `ice.frag` (`c3e6031.pretty.js:22224`) mixes a land frost to a lake blue by the water under it,
//! lays long diagonal sheens over that, and draws the edges of a jittered Voronoi net as thin dark
//! lines, more of them the more cracked the sheet is. The net is a real polygon net, so it is
//! rebuilt exactly (`terrain_net.rs`); the sheen is a sine product, drawn as its bright diagonals;
//! the per-cell crack roll is a hash, kept as the net's own edge hash.

use super::terrain_detail::{alpha, bbox, clip_segment, line, mask};
use super::terrain_net::voronoi_edges;
use crate::sim::snapshot::SnapTerrain;
use crate::types::{BrushId, Vec2};
use crate::visuals;
use rune::Shape;

/// `ice.frag` (`:22224`): pale frost on land, bluer and glassier over water.
pub const ICE_LAND: (f32, f32, f32) = (0.87, 0.94, 0.98);
pub const ICE_LAKE: (f32, f32, f32) = (0.66, 0.84, 0.94);
/// The crack net's cell, px (`ice.frag:36` `px / 16.0`), its line colour and how much of it shows.
pub const ICE_CELL: f32 = 16.0;
const CRACK_INK: (f32, f32, f32) = (0.42, 0.6, 0.72);
/// How cracked the sheet draws: the shader reads the mask's green channel, which this port has no
/// source for (the sim publishes no crack level), so a sheet shows the net as a mostly-cracked one.
const CRACK_LEVEL: f32 = 0.6;
/// The thin bluer line along the sheet's edge, `vec3(0.5, 0.7, 0.84)` at 0.75.
const RIM: (f32, f32, f32) = (0.5, 0.7, 0.84);

fn rgb(c: (f32, f32, f32), k: f32) -> rune::Color {
    rune::Color {
        r: (c.0 * k).min(1.0),
        g: (c.1 * k).min(1.0),
        b: (c.2 * k).min(1.0),
        a: 1.0,
    }
}

/// The shader's sheen field, `ice.frag:30`: two crossed sines along the diagonals.
pub fn sheen(x: f32, y: f32) -> f32 {
    ((x - y * 0.6) * 0.045).sin() * ((x * 0.4 + y) * 0.013).sin()
}

/// Draw one ice sheet: frost, lake tint, sheen streaks, crack net and edge line.
pub fn draw(sh: &mut Shape, brush: BrushId, t: &SnapTerrain, quad: f32) {
    let loops = mask(brush, t.pos, quad);
    // The sheet carries its own chip as a hole in the mask, so one fill is the shape.
    visuals::draw_terrain(sh, brush, t.pos, quad, rgb(ICE_LAND, 1.0));
    // Over water it reads bluer: the snapshot has no water underlay, so the lake tint is a
    // smaller sheet inside the same outline.
    visuals::draw_terrain(
        sh,
        brush,
        Vec2 {
            x: t.pos.x,
            y: t.pos.y + quad * 0.03,
        },
        quad * 0.8,
        rgb(ICE_LAKE, 1.0),
    );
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
    // Cracks: the net's edges, each showing by its own roll.
    for (roll, edge) in voronoi_edges(&loops, ICE_CELL) {
        if roll <= CRACK_LEVEL {
            line(sh, &edge, 1.0, alpha(CRACK_INK, 0.85));
        }
    }
    if let Some(outer) = loops.first() {
        line(sh, outer, 1.0, alpha(RIM, 0.75));
    }
}

#[cfg(test)]
#[path = "terrain_ice_tests.rs"]
mod tests;
