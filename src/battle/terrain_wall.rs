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
//!
//! Split by subject: the face's course geometry is `terrain_wall_courses.rs`, the top/front
//! edge inking is `terrain_wall_edges.rs`; this module owns the fills, flagstones and cracks.

use super::terrain_chips::chips;
use super::terrain_detail::{Poly, alpha, bbox, line, mask, mix, rgba};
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
/// `WALL_HEIGHT` px in the shader, deepened here from 7 to 10: at a stamp's size three
/// brick courses in 7 px read as one tick row along the foot, which is the defect this
/// fixes; 10 px lets the courses read as courses. Decided, not extracted.
pub const WALL_FACE_PX: f32 = 10.0;
/// `WALL_SHADOW` px and `SHADOW` alpha: the soft shadow on the ground below. The shader reaches
/// 4 px past the foot with its sample shifted (-1.5, +11) (`walls.frag:22228`); here the visible
/// strip is condensed to 3 px and centred on the base, because the shifted slab read as a second
/// bar lying beside the wall rather than as its contact shadow.
const WALL_SHADOW_PX: f32 = 3.0;
const SHADOW: f32 = 0.144;
/// How much of the ridge height the end taper cuts from each outer corner, as a fraction: the
/// mask's own corner round is only 0.1 units (`tools/geom/masks.ts:28`), too small to read at a
/// stamp's size, so the run ends are tapered into a squared pier instead of ending square-cut.
pub(crate) const END_TAPER_FRAC: f32 = 0.18;
/// `BLOCK` / `FLAG` px: the face's blocks and the top's flagstones.
pub const BLOCK: f32 = 13.0;
pub const FLAG: f32 = 18.0;
/// `FLAG_JOINT`: how much darker a flagstone joint is than the stone. The face's mortar
/// tone lives with the courses (`terrain_wall_courses.rs`).
const FLAG_JOINT: f32 = 0.8;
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

/// Draw one wall: shadow, face, top, then courses, flagstones and cracks.
pub fn draw(sh: &mut Shape, brush: BrushId, t: &SnapTerrain, quad: f32) {
    let loops = mask(brush, t.pos, quad);
    let d = damage(t);
    // The shadow first, under everything the wall stands on. It follows the solid mask, not the
    // chips: the shader's `solid()` sample is the ridge, and a chip is a hole in the paint. It is
    // centred on the base (no x shift), so the strip showing below the foot reads as ground
    // contact under the wall, not as a slab offset beside it.
    visuals::draw_terrain(
        sh,
        brush,
        Vec2 {
            x: t.pos.x,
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
    let mut face_bites: Vec<Poly> = bites
        .iter()
        .map(|c| c.iter().map(|p| [p[0], p[1] + WALL_FACE_PX]).collect())
        .collect();
    // Tapered ends: cut the outer corners (the top's upper pair, the face's foot pair) so a run
    // ends as a squared pier. Interior stamps lose the same corner to the background and show the
    // previous stamp's identical fill beneath, so the taper only reads at a run's true ends.
    let mut top_bites = bites.clone();
    top_bites.extend(corner_cuts(&loops, 0.0, true));
    face_bites.extend(corner_cuts(&loops, WALL_FACE_PX, false));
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
    visuals::draw_terrain_cut(sh, brush, t.pos, quad, rgba(top), &top_bites);
    super::terrain_wall_courses::draw_courses(sh, &loops, face);
    super::terrain_wall_edges::edges(sh, &loops, top, face);
    flagstones(sh, &loops, top, MaskKey::of(brush, t.pos, quad, FLAG));
    cracks(sh, &loops, d, top, MaskKey::of(brush, t.pos, quad, CRACK));
}

/// Triangle cuts for one pair of outer corners of the mask shifted down `dy`: the top pair when
/// `top`, the foot pair otherwise. Each triangle reaches 1 px past the bbox so the even-odd cut
/// takes the whole corner.
fn corner_cuts(loops: &[Poly], dy: f32, top: bool) -> Vec<Poly> {
    let (x0, y0, x1, y1) = bbox(loops);
    let t = (y1 - y0) * END_TAPER_FRAC;
    let (y0, y1) = (y0 + dy, y1 + dy);
    if top {
        vec![
            vec![[x0 - 1.0, y0 - 1.0], [x0 + t, y0 - 1.0], [x0 - 1.0, y0 + t]],
            vec![[x1 + 1.0, y0 - 1.0], [x1 - t, y0 - 1.0], [x1 + 1.0, y0 + t]],
        ]
    } else {
        vec![
            vec![[x0 - 1.0, y1 + 1.0], [x0 + t, y1 + 1.0], [x0 - 1.0, y1 - t]],
            vec![[x1 + 1.0, y1 + 1.0], [x1 - t, y1 + 1.0], [x1 + 1.0, y1 - t]],
        ]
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

#[cfg(test)]
#[path = "terrain_wall_ground_tests.rs"]
mod ground_tests;
