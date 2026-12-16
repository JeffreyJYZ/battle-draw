//! A wall: its shadow, its face and its top, then the stone the shader lays on them.
//!
//! `walls.frag` (`c3e6031.pretty.js:22228`) hangs a `WALL_HEIGHT` face under the ridge, darkens it
//! to the foot, and lays the face in block courses and the top in flagstones, then cracks and
//! chips a damaged one. The face and top are the mask dropped by the shader's px offsets; the
//! courses and the flagstone joints are rebuilt here as geometry from the same constants, and the
//! chips are cut out of the fills as even-odd holes (`terrain_chips.rs`).
//!
//! Approximated, in the shader's own terms: the face's `FOOT_DARK` darkening is a vertical
//! gradient over the visible face strip, but each stone's `STONE_TONE` is still a neutral tone
//! (about +/-3.5 eight-bit levels at 1x, under the player-visible threshold); the Voronoi joints are
//! exact nets but clipped to the mask by sampling; and a joint can cross a chip, because the stone
//! is stroked after the chipped fills where the shader computes the chips first.
//!
//! Split by subject: the face's course geometry is `terrain_wall_courses.rs`, the top/front
//! edge inking is `terrain_wall_edges.rs`; this module owns the fills, flagstones and cracks.

use super::terrain_chips::chips;
use super::terrain_detail::{Poly, alpha, bbox, mask, rgba};
#[cfg(test)]
use super::terrain_net::voronoi_edges;
use super::terrain_wall_stone;
use super::terrain_wall_taper::corner_cuts;
use crate::sim::snapshot::SnapTerrain;
use crate::types::{BrushId, Vec2};
use crate::visuals;
use rune::Shape;
use rune::shape::Gradient;

/// Extracted wall fill, the terrain toolbar's own `look.color` (`c3e6031.pretty.js:678905`,
/// module 614's `k`): `rgb(102, 100, 98)`.
pub const WALL_FILL: (f32, f32, f32) = (102.0 / 255.0, 100.0 / 255.0, 98.0 / 255.0);
/// `walls.frag` (`:22228`): the top is its colour lifted this much, the face this much darker.
const TOP_LIGHT: f32 = 1.21;
const FACE_DARK: f32 = 0.68;
/// `walls.frag` (`:22228`): the face darkens to this multiplier at its foot, over `WALL_HEIGHT`.
pub const FOOT_DARK: f32 = 0.82;
/// The shader's face height, 7 px (`:22228`). Our face is drawn [`WALL_FACE_PX`] deep; the ramp
/// still reaches `FOOT_DARK` at the drawn foot, with the depth span recorded as the bundle's.
pub const WALL_HEIGHT: f32 = 7.0;
/// `STONE_TONE` (`:22228`): each block or flagstone is this much lighter or darker than its
/// neighbours. Expressed in [`face_colour`], drawn here at the neutral block so the per-block
/// texture stays an accepted sub-level approximation.
pub const STONE_TONE: f32 = 0.05;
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
/// `BLOCK` / `FLAG` px: the face's blocks and the top's flagstones.
pub const BLOCK: f32 = 13.0;
pub const FLAG: f32 = 18.0;
/// `FLAG_JOINT`: how much darker a flagstone joint is than the stone. The face's mortar
/// tone lives with the courses (`terrain_wall_courses.rs`).
pub(crate) const FLAG_JOINT: f32 = 0.8;
/// `CRACK` px and `CRACK_MOST`: the crack net's cell and the most of it that shows.
pub const CRACK: f32 = 11.0;
pub(crate) const CRACK_MOST: f32 = 0.5;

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

/// The face colour at `depth` px under the ridge for a stone whose tone roll is `block` (`0..1`):
/// the shader's `u_fill * FACE_DARK * mix(1, FOOT_DARK, depth/WALL_HEIGHT) * (1 + STONE_TONE *
/// (block*2 - 1))` (`walls.frag:154`). `block = 0.5` is the neutral tone used by the joints and
/// inking, and by the drawn ramp; the ±`STONE_TONE` per-block variation is expressed here and
/// pinned by test but not laid down as separate geometry.
pub fn face_colour(depth: f32, block: f32) -> (f32, f32, f32) {
    let down = (depth / WALL_HEIGHT).clamp(0.0, 1.0);
    let ramp = 1.0 + (FOOT_DARK - 1.0) * down;
    let tone = 1.0 + STONE_TONE * (block.clamp(0.0, 1.0) * 2.0 - 1.0);
    (
        WALL_FILL.0 * FACE_DARK * ramp * tone,
        WALL_FILL.1 * FACE_DARK * ramp * tone,
        WALL_FILL.2 * FACE_DARK * ramp * tone,
    )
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
    // The face's own tone at its head, used by the joints and inking. The fill itself ramps from
    // this to the foot tone across the drawn face strip (`:22228` line 154).
    let face = face_colour(0.0, 0.5);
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
    // The visible face is the strip between the ridge's bottom and the shifted mask's foot. Pin
    // the gradient's endpoints to those two rows so the whole `FOOT_DARK` ramp lands in it, rather
    // than spreading over the mask's full height beneath the top fill.
    let (_, _, _, ridge_y) = bbox(&loops);
    let face_ramp = Gradient::linear(
        [0.0, ridge_y],
        [0.0, ridge_y + WALL_FACE_PX],
        [
            (0.0, rgba(face_colour(0.0, 0.5))),
            (1.0, rgba(face_colour(WALL_HEIGHT, 0.5))),
        ],
    );
    visuals::draw_terrain_cut_gradient(
        sh,
        brush,
        Vec2 {
            x: t.pos.x,
            y: t.pos.y + WALL_FACE_PX,
        },
        quad,
        face_ramp,
        &face_bites,
    );
    visuals::draw_terrain_cut(sh, brush, t.pos, quad, rgba(top), &top_bites);
    super::terrain_wall_courses::draw_courses(sh, &loops, face);
    super::terrain_wall_edges::edges(sh, &loops, top, face);
    terrain_wall_stone::flagstones(
        sh,
        &loops,
        top,
        super::terrain_net::MaskKey::of(brush, t.pos, quad, FLAG),
    );
    terrain_wall_stone::cracks(
        sh,
        &loops,
        d,
        top,
        super::terrain_net::MaskKey::of(brush, t.pos, quad, CRACK),
    );
}

#[cfg(test)]
#[path = "terrain_wall_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "terrain_wall_ramp_tests.rs"]
mod ramp_tests;

#[cfg(test)]
#[path = "terrain_wall_ground_tests.rs"]
mod ground_tests;
