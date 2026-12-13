//! The wall's three edges: the ridge's top, the top/face front edge and the foot at the
//! ground, inked along the sampled ridge so the slab reads as a top over a face standing
//! on the field, not as one flat bar. Split from `terrain_wall.rs` by subject; the sampled
//! runs come from `terrain_wall_courses.rs`, which owns the ridge geometry.

use super::terrain_detail::{Poly, alpha, line, mix, rgba, spans_y};
use super::terrain_wall::WALL_FACE_PX;
use super::terrain_wall_courses::{ridge_bottom, sampled_runs};
use rune::Shape;

/// The wall's two edges: the ridge's top, where the top surface starts, and its underside,
/// where the top meets the face. Both are inked so the slab reads as a top over a face
/// standing up, not as one flat bar.
pub(crate) fn edges(sh: &mut Shape, loops: &[Poly], top: (f32, f32, f32), face: (f32, f32, f32)) {
    let ink = (0.114, 0.102, 0.133);
    let top_interior = sampled_runs(loops, |x| spans_y(loops, x).first().map(|s| s.0));
    for seg in &top_interior {
        line(sh, seg, 1.2, rgba(mix(top, ink, 0.55)));
    }
    let front = alpha((face.0 * 0.55, face.1 * 0.55, face.2 * 0.55), 1.0);
    for seg in sampled_runs(loops, |x| ridge_bottom(loops, x)) {
        line(sh, &seg, 1.0, front);
    }
    // The foot line, at the face's bottom edge: the contact line where the wall meets the ground
    // and its shadow, so the base reads planted instead of ending mid-air above the shadow. Each
    // stamp draws the same line along its own foot, so a run's line stays continuous.
    for seg in sampled_runs(loops, |x| ridge_bottom(loops, x).map(|b| b + WALL_FACE_PX)) {
        line(sh, &seg, 1.0, front);
    }
}
