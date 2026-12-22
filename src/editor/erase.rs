//! Radius-based erase: a circle removes whatever fills it and splits a stroke it cuts through.
//!
//! The reference does not erase a whole stroke: `erase` walks the swept circle along the drag
//! and calls `sim.eraseCircle(x, y, radius)` at each step (`c3e6031.pretty.js:9663-9681`), which
//! removes the units and terrain cells inside that circle (`:6959-6969`). Erasing through the
//! middle of a line therefore leaves the two ends, not nothing.
//!
//! Ours has no cell field to cut, so the same rule is applied to the stroke geometry: the
//! polyline is resampled finely enough that a circle of `reach` cannot pass between samples, and
//! each run of samples outside the circle becomes its own stroke.

use crate::types::{Stroke, Vec2};

/// How finely a segment is resampled: a fraction of the erase reach, so a circle of that radius
/// always contains several samples and a crossing is never skipped.
const SAMPLE_FRACTION: f32 = 0.25;

/// Whether `p` lies inside the erase circle.
fn inside(p: Vec2, x: f32, y: f32, reach: f32) -> bool {
    let dx = p.x - x;
    let dy = p.y - y;
    dx * dx + dy * dy < reach * reach
}

fn dist2(p: Vec2, q: Vec2) -> f32 {
    let (dx, dy) = (p.x - q.x, p.y - q.y);
    dx * dx + dy * dy
}

/// Squared distance from `p` to the segment `a..b`.
fn segment_dist2(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    let (abx, aby) = (b.x - a.x, b.y - a.y);
    let len2 = abx * abx + aby * aby;
    if len2 <= f32::EPSILON {
        return dist2(a, p);
    }
    let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / len2).clamp(0.0, 1.0);
    dist2(
        Vec2 {
            x: a.x + abx * t,
            y: a.y + aby * t,
        },
        p,
    )
}

/// Whether the erase circle can remove any sample of `stroke`.
///
/// Conservative: true when the circle is within `reach` of the polyline. `cut` resamples at
/// most a quarter of `reach` apart, so every sample of a segment farther than `reach` lies
/// outside the circle and `cut` would only resample the stroke. A caller uses this to skip the
/// cut (and its clone) entirely for a stroke the drag cannot touch.
pub fn hits(stroke: &Stroke, x: f32, y: f32, reach: f32) -> bool {
    let r2 = reach.max(0.5).powi(2);
    let c = Vec2 { x, y };
    match stroke.points.as_slice() {
        [] => false,
        [p] => dist2(*p, c) <= r2,
        pts => pts.windows(2).any(|w| segment_dist2(w[0], w[1], c) <= r2),
    }
}

/// The stroke's points with every segment subdivided at most `step` apart.
fn resample(points: &[Vec2], step: f32) -> Vec<Vec2> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let step = step.max(0.5);
    let mut out = Vec::with_capacity(points.len() * 2);
    out.push(points[0]);
    for w in points.windows(2) {
        let dx = w[1].x - w[0].x;
        let dy = w[1].y - w[0].y;
        let len = (dx * dx + dy * dy).sqrt();
        let n = (len / step).ceil().max(1.0) as usize;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            out.push(Vec2 {
                x: w[0].x + dx * t,
                y: w[0].y + dy * t,
            });
        }
    }
    out
}

/// `stroke` with the part inside the erase circle removed.
///
/// Returns the surviving runs in order: empty when the circle covers the whole stroke, one
/// stroke when it misses or only trims an end, two or more when it cuts through the middle.
/// A run of a single sample is kept, so a dot the eraser misses survives.
pub fn cut(stroke: &Stroke, x: f32, y: f32, reach: f32) -> Vec<Stroke> {
    let reach = reach.max(0.5);
    let path = resample(&stroke.points, reach * SAMPLE_FRACTION);
    let mut pieces: Vec<Stroke> = Vec::new();
    let mut run: Vec<Vec2> = Vec::new();
    for p in path {
        if inside(p, x, y, reach) {
            if !run.is_empty() {
                pieces.push(Stroke {
                    points: std::mem::take(&mut run),
                    width: stroke.width,
                    brush: stroke.brush,
                });
            }
        } else {
            run.push(p);
        }
    }
    if !run.is_empty() {
        pieces.push(Stroke {
            points: run,
            width: stroke.width,
            brush: stroke.brush,
        });
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(x0: f32, x1: f32) -> Stroke {
        Stroke {
            points: vec![Vec2 { x: x0, y: 0.0 }, Vec2 { x: x1, y: 0.0 }],
            width: 10.0,
            brush: 3,
        }
    }

    #[test]
    fn a_circle_through_the_middle_splits_the_stroke() {
        let pieces = cut(&line(0.0, 300.0), 150.0, 0.0, 20.0);
        assert_eq!(pieces.len(), 2, "a cut through the middle must split");
        let left = pieces[0].points.last().unwrap().x;
        let right = pieces[1].points.first().unwrap().x;
        assert!(left <= 130.0, "left piece reaches {left}, past the circle");
        assert!(right >= 170.0, "right piece starts at {right}, inside");
        assert_eq!(pieces[0].width, 10.0, "the width survives");
        assert_eq!(pieces[0].brush, 3, "the brush survives");
    }

    #[test]
    fn a_circle_past_the_end_leaves_one_stroke() {
        assert_eq!(cut(&line(0.0, 300.0), 400.0, 0.0, 20.0).len(), 1);
    }

    #[test]
    fn a_circle_covering_the_middle_of_three_points_splits_once() {
        let s = Stroke {
            points: vec![
                Vec2 { x: 0.0, y: 0.0 },
                Vec2 { x: 150.0, y: 0.0 },
                Vec2 { x: 300.0, y: 0.0 },
            ],
            width: 10.0,
            brush: 0,
        };
        assert_eq!(cut(&s, 150.0, 0.0, 20.0).len(), 2);
    }

    #[test]
    fn a_circle_over_the_whole_stroke_leaves_nothing() {
        assert!(cut(&line(0.0, 10.0), 5.0, 0.0, 100.0).is_empty());
    }

    #[test]
    fn a_circle_far_from_the_line_hits_nothing() {
        assert!(!hits(&line(0.0, 300.0), 150.0, 100.0, 20.0));
        assert!(hits(&line(0.0, 300.0), 150.0, 0.0, 20.0));
        assert!(
            hits(&line(0.0, 300.0), -10.0, 0.0, 20.0),
            "near an end hits"
        );
    }

    #[test]
    fn a_dot_is_hit_only_when_the_circle_covers_it() {
        let dot = Stroke {
            points: vec![Vec2 { x: 5.0, y: 5.0 }],
            width: 4.0,
            brush: 0,
        };
        assert!(hits(&dot, 5.0, 5.0, 10.0));
        assert!(!hits(&dot, 50.0, 5.0, 10.0));
    }

    #[test]
    fn a_single_point_dot_is_erased_when_covered() {
        let dot = Stroke {
            points: vec![Vec2 { x: 5.0, y: 5.0 }],
            width: 4.0,
            brush: 0,
        };
        assert!(cut(&dot, 5.0, 5.0, 10.0).is_empty());
        assert_eq!(cut(&dot, 200.0, 200.0, 10.0).len(), 1);
    }
}
