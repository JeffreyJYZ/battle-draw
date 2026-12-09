//! A wall: its shadow, its face and its top, then the stone the shader lays on them.
//!
//! `walls.frag` (`c3e6031.pretty.js:22228`) hangs a `WALL_HEIGHT` face under the ridge, darkens it
//! to the foot, and lays the face in block courses and the top in flagstones, then cracks and
//! chips a damaged one. The face and top are the mask dropped by the shader's px offsets; the
//! courses and the flagstone joints are rebuilt here as geometry from the same constants, and the
//! chips are cut out of the fills as even-odd holes (`terrain_chips.rs`).
//!
//! Approximated, in the shader's own terms: the face's darkening to the foot and each stone's
//! `STONE_TONE` are colour ramps, drawn as one flat face colour; the Voronoi joints are exact nets
//! but clipped to the mask by sampling; and a joint can cross a chip, because the stone is stroked
//! after the chipped fills where the shader computes the chips first.

use super::terrain_chips::chips;
use super::terrain_detail::{Poly, alpha, bbox, inside, line, mask, mix, rgba, spans_y};
#[cfg(test)]
use super::terrain_net::voronoi_edges;
use super::terrain_net::{MaskKey, voronoi_edges_cached};
use crate::sim::snapshot::SnapTerrain;
use crate::types::{BrushId, Vec2};
use crate::visuals;
use rune::Shape;

/// Extracted wall fill, the terrain toolbar's own `look.color` (`c3e6031.pretty.js:678905`,
/// module 614's `k`): `rgb(102, 100, 98)`.
pub const WALL_FILL: (f32, f32, f32) = (102.0 / 255.0, 100.0 / 255.0, 98.0 / 255.0);
/// `walls.frag` (`:22228`): the top is its colour lifted this much, the face this much darker.
const TOP_LIGHT: f32 = 1.21;
const FACE_DARK: f32 = 0.68;
/// `WALL_HEIGHT` px: the face hangs this far below the ridge's top.
pub const WALL_FACE_PX: f32 = 7.0;
/// `WALL_SHADOW` px and `SHADOW` alpha: the soft shadow on the ground below.
const WALL_SHADOW_PX: f32 = 4.0;
const SHADOW: f32 = 0.144;
/// `BLOCK` / `FLAG` px: the face's blocks and the top's flagstones.
pub const BLOCK: f32 = 13.0;
pub const FLAG: f32 = 18.0;
/// `MORTAR` and `FLAG_JOINT`: how much darker a joint is than the stone.
const MORTAR: f32 = 0.8;
const FLAG_JOINT: f32 = 0.92;
/// `CRACK` px and `CRACK_MOST`: the crack net's cell and the most of it that shows.
pub const CRACK: f32 = 11.0;
const CRACK_MOST: f32 = 0.5;

/// The mask's damage, 0 intact .. 1 ruined: the shader's green channel. A wall has no HP of its
/// own in this port (`sim::terrain::max_hp` is 0 for it), so a painted wall is intact; a caller
/// that carries one publishes the remaining fraction in `hp`, and 0 still means intact.
pub fn damage(t: &SnapTerrain) -> f32 {
    if t.hp <= 0.0 {
        0.0
    } else {
        (1.0 - t.hp).clamp(0.0, 1.0)
    }
}

/// The ridge's underside at column `x`: the bottom of its lowest inside span.
fn ridge_bottom(loops: &[Poly], x: f32) -> Option<f32> {
    spans_y(loops, x).last().map(|s| s.1)
}

/// Draw one wall: shadow, face, top, then courses, flagstones and cracks.
pub fn draw(sh: &mut Shape, brush: BrushId, t: &SnapTerrain, quad: f32) {
    let loops = mask(brush, t.pos, quad);
    let d = damage(t);
    // The shadow first, under everything the wall stands on. It follows the solid mask, not the
    // chips: the shader's `solid()` sample is the ridge, and a chip is a hole in the paint.
    visuals::draw_terrain(
        sh,
        brush,
        Vec2 {
            x: t.pos.x - 1.5,
            y: t.pos.y + WALL_FACE_PX + WALL_SHADOW_PX,
        },
        quad,
        alpha((0.0, 0.0, 0.0), SHADOW),
    );
    let face = (
        WALL_FILL.0 * FACE_DARK,
        WALL_FILL.1 * FACE_DARK,
        WALL_FILL.2 * FACE_DARK,
    );
    let top = (
        WALL_FILL.0 * TOP_LIGHT,
        WALL_FILL.1 * TOP_LIGHT,
        WALL_FILL.2 * TOP_LIGHT,
    );
    // Chips are holes in the paint: the top's at its own edge, the face's the same cut dropped by
    // the face's offset (`chips(px - (0, drop))` in the shader).
    let bites = chips(&loops, d);
    let face_bites: Vec<Poly> = bites
        .iter()
        .map(|c| c.iter().map(|p| [p[0], p[1] + WALL_FACE_PX]).collect())
        .collect();
    visuals::draw_terrain_cut(
        sh,
        brush,
        Vec2 {
            x: t.pos.x,
            y: t.pos.y + WALL_FACE_PX,
        },
        quad,
        rgba(face),
        &face_bites,
    );
    visuals::draw_terrain_cut(sh, brush, t.pos, quad, rgba(top), &bites);
    courses(sh, &loops, face);
    flagstones(sh, &loops, top, MaskKey::of(brush, t.pos, quad, FLAG));
    cracks(sh, &loops, d, top, MaskKey::of(brush, t.pos, quad, CRACK));
}

/// The face's courses: one horizontal joint halfway down it, and block joints every `BLOCK` px,
/// the second course staggered half a block (`walls.frag:151-156`), as polylines.
pub(crate) fn course_lines(loops: &[Poly]) -> Vec<Poly> {
    let (x0, _, x1, _) = bbox(loops);
    let mut out: Vec<Poly> = Vec::new();
    // The course line follows the ridge's underside at half the face's depth.
    let mut run: Vec<[f32; 2]> = Vec::new();
    let mut x = x0;
    while x <= x1 {
        match ridge_bottom(loops, x) {
            Some(b) => run.push([x, b + WALL_FACE_PX * 0.5]),
            None => {
                if run.len() >= 2 {
                    out.push(std::mem::take(&mut run));
                } else {
                    run.clear();
                }
            }
        }
        x += 1.0;
    }
    if run.len() >= 2 {
        out.push(run);
    }
    // One vertical joint per block per course, only where the face exists: the face is the mask
    // shifted down, so a face point is on the wall when the mask holds it `WALL_FACE_PX` up.
    let mut k = (x0 / BLOCK).ceil();
    while k * BLOCK <= x1 {
        for course in 0..2 {
            let cx = (k + course as f32 * 0.5) * BLOCK;
            let Some(b) = ridge_bottom(loops, cx) else {
                continue;
            };
            let (y0, y1) = (
                b + course as f32 * WALL_FACE_PX * 0.5,
                b + (course as f32 + 1.0) * WALL_FACE_PX * 0.5,
            );
            let mut seg: Vec<[f32; 2]> = Vec::new();
            for s in 0..=6 {
                let y = y0 + (y1 - y0) * s as f32 / 6.0;
                if inside(loops, [cx, y - WALL_FACE_PX]) {
                    seg.push([cx, y]);
                }
            }
            if seg.len() >= 2 {
                out.push(seg);
            }
        }
        k += 1.0;
    }
    out
}

fn courses(sh: &mut Shape, loops: &[Poly], face: (f32, f32, f32)) {
    let joint = alpha((face.0 * MORTAR, face.1 * MORTAR, face.2 * MORTAR), 1.0);
    for seg in course_lines(loops) {
        line(sh, &seg, 1.0, joint);
    }
}

/// The top's flagstones: the Voronoi joint net at `FLAG` px, faint over the stone.
fn flagstones(sh: &mut Shape, loops: &[Poly], top: (f32, f32, f32), key: MaskKey) {
    let joint = alpha(
        (top.0 * FLAG_JOINT, top.1 * FLAG_JOINT, top.2 * FLAG_JOINT),
        1.0,
    );
    for (_, edge) in voronoi_edges_cached(key, loops, FLAG).iter() {
        line(sh, edge, 1.0, joint);
    }
}

/// The crack net: the same cells at `CRACK` px, each edge showing by its own roll, the worse the
/// wall is hurt the more of them (`walls.frag:162-168`).
fn cracks(sh: &mut Shape, loops: &[Poly], d: f32, top: (f32, f32, f32), key: MaskKey) {
    let shows = CRACK_MOST.min(d * 0.8 - 0.08);
    if shows <= 0.0 {
        return;
    }
    let ink = (0.114, 0.102, 0.133);
    let c = mix(top, ink, 0.85);
    for (roll, edge) in voronoi_edges_cached(key, loops, CRACK).iter() {
        if *roll <= shows {
            line(sh, edge, 1.2, rgba(c));
        }
    }
}

#[cfg(test)]
#[path = "terrain_wall_tests.rs"]
mod tests;
