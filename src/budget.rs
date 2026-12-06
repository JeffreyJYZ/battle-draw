//! Budget hook. Real rule unknown (see REPORT.md Unknowns); placeholder that compiles + is tested.

use crate::types::{BudgetCheck, Drawing, Stroke};

/// Placeholder cap; a later lane fills in the real constant.
pub const BUDGET_CAP: f32 = 10_000.0;

/// Area contribution of a stroke: circle area for first point + 2*d*distance for segments.
pub fn stroke_area(stroke: &Stroke) -> f32 {
    if stroke.points.is_empty() {
        return 0.0;
    }
    let d = stroke.width;
    if stroke.points.len() == 1 {
        return std::f32::consts::PI * d * d;
    }
    let mut area = std::f32::consts::PI * d * d;
    for w in stroke.points.windows(2) {
        let dx = w[1].x - w[0].x;
        let dy = w[1].y - w[0].y;
        let dist = (dx * dx + dy * dy).sqrt();
        area += 2.0 * d * dist;
    }
    area
}

pub fn drawing_area(drawing: &Drawing) -> f32 {
    drawing.strokes.iter().map(stroke_area).sum()
}

pub fn check_budget(drawing: &Drawing) -> BudgetCheck {
    let used = drawing_area(drawing);
    let ok = used <= BUDGET_CAP;
    BudgetCheck {
        ok,
        used,
        cap: BUDGET_CAP,
        reason: if ok {
            None
        } else {
            Some("over budget (placeholder)".to_string())
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Stroke, Vec2};

    #[test]
    fn empty_drawing_ok() {
        let d = Drawing::default();
        let b = check_budget(&d);
        assert!(b.ok);
        assert_eq!(b.used, 0.0);
    }

    #[test]
    fn stroke_area_single_point() {
        let s = Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }],
            width: 4.0,
            brush: 0,
        };
        let a = stroke_area(&s);
        assert!((a - std::f32::consts::PI * 16.0).abs() < 1e-4);
    }

    #[test]
    fn over_budget_flagged() {
        let mut d = Drawing::default();
        d.strokes.push(Stroke {
            points: vec![
                Vec2 { x: 0.0, y: 0.0 },
                Vec2 {
                    x: 100000.0,
                    y: 0.0,
                },
            ],
            width: 10.0,
            brush: 0,
        });
        let b = check_budget(&d);
        assert!(!b.ok);
        assert!(b.reason.is_some());
    }
}
