//! Shared contract for battle-draw. Later lanes (sim, battle) code against these types.

/// A point in canvas space. Coordinates are device pixels within the view box (0..W, 0..H).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

/// A single freehand stroke. `points` are in canvas (device) pixels; `width` is the brush
/// diameter in the same units.
#[derive(Clone, Debug, Default)]
pub struct Stroke {
    pub points: Vec<Vec2>,
    pub width: f32,
    pub brush: u32,
}

/// Brush kind: a unit stamps units along the stroke; terrain stamps props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushKind {
    Unit,
    Terrain,
}

/// Brush category (tab).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushCategory {
    Army,
    Animals,
    Mythical,
    Terrain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BrushId(pub u32);
impl Default for BrushId {
    fn default() -> Self {
        BrushId(0)
    }
}

#[derive(Clone, Debug)]
pub struct Brush {
    pub id: BrushId,
    pub name: &'static str,
    pub category: BrushCategory,
    pub kind: BrushKind,
    /// RGB in 0..1.
    pub color: (f32, f32, f32),
    pub sprite_ref: Option<&'static str>,
}

#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub strokes: Vec<Stroke>,
}

#[derive(Clone, Debug)]
pub struct BudgetCheck {
    pub ok: bool,
    pub used: f32,
    pub cap: f32,
    pub reason: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Editor,
    Battle,
    Result,
}

/// Stroke geometry helpers.
pub fn stroke_length(stroke: &Stroke) -> f32 {
    if stroke.points.len() < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    for w in stroke.points.windows(2) {
        let dx = w[1].x - w[0].x;
        let dy = w[1].y - w[0].y;
        total += (dx * dx + dy * dy).sqrt();
    }
    total
}

pub fn stroke_bounds(stroke: &Stroke) -> (f32, f32, f32, f32) {
    if stroke.points.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    for p in &stroke.points {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    (min_x, min_y, max_x - min_x, max_y - min_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stroke_length_empty() {
        let s = Stroke {
            points: vec![],
            width: 4.0,
            brush: 0,
        };
        assert_eq!(stroke_length(&s), 0.0);
    }

    #[test]
    fn stroke_length_single_point() {
        let s = Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }],
            width: 4.0,
            brush: 0,
        };
        assert_eq!(stroke_length(&s), 0.0);
    }

    #[test]
    fn stroke_length_axis() {
        let s = Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 3.0, y: 4.0 }],
            width: 4.0,
            brush: 0,
        };
        assert!((stroke_length(&s) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn stroke_bounds_empty() {
        let s = Stroke {
            points: vec![],
            width: 4.0,
            brush: 0,
        };
        assert_eq!(stroke_bounds(&s), (0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn stroke_bounds_rect() {
        let s = Stroke {
            points: vec![Vec2 { x: 1.0, y: 2.0 }, Vec2 { x: 5.0, y: 9.0 }],
            width: 4.0,
            brush: 0,
        };
        assert_eq!(stroke_bounds(&s), (1.0, 2.0, 4.0, 7.0));
    }
}
