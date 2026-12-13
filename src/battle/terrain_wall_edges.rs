//! The wall's two edges: the ridge's top and the top/face front edge, inked along the
//! sampled ridge so the slab reads as a top over a face standing up, not as one flat
//! bar. Split from `terrain_wall.rs` by subject; the sampled runs come from
//! `terrain_wall_courses.rs`, which owns the ridge geometry.

use super::terrain_detail::{Poly, alpha, line, mix, rgba, spans_y};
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
}
