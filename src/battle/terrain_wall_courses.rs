//! The wall face's brick courses: horizontal course lines and staggered block joints,
//! rebuilt as geometry from `walls.frag` (`c3e6031.pretty.js:22228`, `:151-156`) and
//! sampled along the ridge so they follow its underside stamp by stamp.
//!
//! Split from `terrain_wall.rs` by subject: this module owns the course geometry (and
//! the sampled-run helper the edge inking in `terrain_wall_edges.rs` shares); the wall
//! module owns the fills, flagstones and cracks.

use super::terrain_detail::{Poly, alpha, bbox, inside, line, spans_y};
use super::terrain_wall::{BLOCK, WALL_FACE_PX};
use rune::Shape;

/// Brick courses across the face's height: the staggered joints alternate row to row, so
/// no row's tick lines up with the next one's.
pub(crate) const COURSES: usize = 3;
/// `MORTAR`: how much darker a face joint is than the stone.
pub(crate) const MORTAR: f32 = 0.8;

/// The ridge's underside at column `x`: the bottom of its lowest inside span.
pub(crate) fn ridge_bottom(loops: &[Poly], x: f32) -> Option<f32> {
    spans_y(loops, x).last().map(|s| s.1)
}

/// One sampled run along the ridge at `pick(x)` for each column that has one: the course
/// lines and the wall's two edges are all this, at different depths under the ridge.
pub(crate) fn sampled_runs(loops: &[Poly], pick: impl Fn(f32) -> Option<f32>) -> Vec<Poly> {
    let (x0, _, x1, _) = bbox(loops);
    let mut out: Vec<Poly> = Vec::new();
    let mut run: Vec<[f32; 2]> = Vec::new();
    let mut x = x0;
    while x <= x1 {
        match pick(x) {
            Some(y) => run.push([x, y]),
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
    out
}

/// The face's courses: horizontal joints at each course boundary down the face, and block
/// joints every `BLOCK` px in every course, staggered half a block between courses
/// (`walls.frag:151-156`'s running bond, at three courses so the whole face reads as
/// brickwork and not one tick row along its foot).
pub(crate) fn course_lines(loops: &[Poly]) -> Vec<Poly> {
    let (x0, _, x1, _) = bbox(loops);
    let mut out: Vec<Poly> = Vec::new();
    for boundary in 1..COURSES {
        let depth = WALL_FACE_PX * boundary as f32 / COURSES as f32;
        out.extend(sampled_runs(loops, |x| {
            ridge_bottom(loops, x).map(|b| b + depth)
        }));
    }
    // One vertical joint per block per course, only where the face exists: the face is the mask
    // shifted down, so a face point is on the wall when the mask holds it `WALL_FACE_PX` up.
    // Joints sit on a global `BLOCK` lattice in x, offset half a block on alternate courses,
    // so a run's bond continues across stamps with no seam.
    let mut k = (x0 / BLOCK).ceil();
    while k * BLOCK <= x1 {
        for course in 0..COURSES {
            let cx = (k + (course % 2) as f32 * 0.5) * BLOCK;
            let Some(b) = ridge_bottom(loops, cx) else {
                continue;
            };
            let step = WALL_FACE_PX / COURSES as f32;
            // Inset by the stroke's cap radius, so a joint ends inside the face instead
            // of ticking past its foot into the shadow.
            let (y0, y1) = (
                b + course as f32 * step + 0.6,
                b + (course as f32 + 1.0) * step - 0.6,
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

/// Stroke the face's courses in the mortar tone, one line per joint.
pub(crate) fn draw_courses(sh: &mut Shape, loops: &[Poly], face: (f32, f32, f32)) {
    let joint = alpha((face.0 * MORTAR, face.1 * MORTAR, face.2 * MORTAR), 1.0);
    for seg in course_lines(loops) {
        line(sh, &seg, 1.0, joint);
    }
}

#[cfg(test)]
#[path = "terrain_wall_courses_tests.rs"]
mod tests;
