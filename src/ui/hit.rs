//! Hit testing against editor chrome rects, separated so the maths and the test stay short.

use super::layout::{Rect, center};

/// Whether `(x, y)` is inside `rect`. Half-open on the trailing edges, so no point is in two.
pub fn contains(rect: Rect, x: f32, y: f32) -> bool {
    x >= rect[0] && x < rect[0] + rect[2] && y >= rect[1] && y < rect[1] + rect[3]
}

/// The tab under `(x, y)`, if any.
pub fn hit_tab(rects: &[Rect], x: f32, y: f32) -> Option<usize> {
    rects.iter().position(|r| contains(*r, x, y))
}

/// The chip under `(x, y)`, if any.
pub fn hit_chip(rects: &[Rect], x: f32, y: f32) -> Option<usize> {
    rects.iter().position(|r| contains(*r, x, y))
}

/// The index whose centre `(x, y)` nearest lands on, for a control whose rect the caller drew.
pub fn hit_center(rects: &[Rect], x: f32, y: f32) -> Option<usize> {
    hit_tab(rects, x, y).or_else(|| {
        rects
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let (ax, ay) = center(**a);
                let (bx, by) = center(**b);
                let da = (ax - x).abs() + (ay - y).abs();
                let db = (bx - x).abs() + (by - y).abs();
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Rect = [0.0, 0.0, 10.0, 10.0];
    const B: Rect = [10.0, 0.0, 10.0, 10.0];

    #[test]
    fn edges_are_half_open() {
        assert!(contains(A, 0.0, 0.0));
        assert!(contains(A, 9.999, 9.999));
        assert!(
            !contains(A, 10.0, 5.0),
            "trailing edge belongs to the next rect"
        );
        assert!(contains(B, 10.0, 5.0));
    }

    #[test]
    fn a_point_between_rects_matches_one() {
        let rects = [A, B];
        assert_eq!(hit_tab(&rects, 5.0, 5.0), Some(0));
        assert_eq!(hit_tab(&rects, 15.0, 5.0), Some(1));
        assert_eq!(hit_tab(&rects, 25.0, 5.0), None);
    }

    #[test]
    fn nearest_center_falls_back_outside_every_rect() {
        let rects = [A, B];
        assert_eq!(hit_center(&rects, 19.0, 9.0), Some(1));
        assert_eq!(hit_center(&rects, 1.0, 1.0), Some(0));
    }
}
