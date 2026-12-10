//! How many units a drawing would spawn, using the same rule the sim stamps with.
//!
//! The number on the pill must be the real one, so this mirrors
//! [`crate::sim::spawn::spawn_units`] step for step: floor the stroke's area over the brush's
//! unit cell, then walk the stroke at `brush_spacing` and stop at whichever runs out first.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::terrain;
use crate::types::{Drawing, Stroke};

/// Area of the triangle packing the sim uses for one unit's cell.
const UNIT_AREA_FACTOR: f32 = 0.866_025_4;

/// Spacing between stamps for `brush`, from the sim's own table.
pub fn spacing_for(brush: u32) -> Option<f32> {
    if let Some(kind) = terrain::kind_for_brush(brush) {
        let s = terrain::stamp_spacing(kind);
        return if s > 0.0 { Some(s) } else { None };
    }
    UNIT_DEFS
        .get(brush as usize)
        .map(|d| d.brush_spacing)
        .filter(|s| *s > 0.0)
}

/// The area the sim measures for one stroke: a disc at the first point plus a band per segment.
pub fn stroke_area(stroke: &Stroke) -> f32 {
    if stroke.points.is_empty() {
        return 0.0;
    }
    let mut area = std::f32::consts::PI * stroke.width * stroke.width;
    for w in stroke.points.windows(2) {
        let dx = w[1].x - w[0].x;
        let dy = w[1].y - w[0].y;
        area += 2.0 * stroke.width * (dx * dx + dy * dy).sqrt();
    }
    area
}

/// Units one stroke spawns.
pub fn stroke_units(stroke: &Stroke) -> u32 {
    let Some(spacing) = spacing_for(stroke.brush) else {
        return 0;
    };
    let cell = spacing * spacing * UNIT_AREA_FACTOR;
    if cell <= 0.0 || stroke.points.is_empty() {
        return 0;
    }
    let budget = (stroke_area(stroke) / cell).floor().max(0.0) as usize;
    if budget == 0 {
        return 0;
    }
    let total_len = crate::types::stroke_length(stroke);
    if total_len <= 0.0 {
        // A dot still stamps once when its area covered a cell, matching
        // `spawn::stamp_points`.
        return if budget > 0 { 1 } else { 0 };
    }
    // The sim starts half a spacing in and stops when either limit is reached.
    let mut stamped = 0usize;
    let mut at = spacing * 0.5;
    while at < total_len && stamped < budget {
        stamped += 1;
        at += spacing;
    }
    stamped as u32
}

/// Units the whole drawing spawns.
pub fn drawing_unit_count(drawing: &Drawing) -> u32 {
    drawing.strokes.iter().map(stroke_units).sum()
}

/// Per-brush unit counts the drawing would spawn, sorted heaviest first (ties by brush id),
/// matching the battle counts panel's order.
pub fn drawing_unit_counts(drawing: &Drawing) -> Vec<(u32, u32)> {
    let mut per: Vec<(u32, u32)> = Vec::new();
    for stroke in &drawing.strokes {
        let n = stroke_units(stroke);
        if n == 0 {
            continue;
        }
        let id = stroke.brush;
        match per.iter_mut().find(|(b, _)| *b == id) {
            Some((_, c)) => *c += n,
            None => per.push((id, n)),
        }
    }
    per.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    per
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spawn::spawn_units;
    use crate::types::Vec2;

    fn stroke(brush: u32, width: f32, len: f32) -> Stroke {
        Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: len, y: 0.0 }],
            width,
            brush,
        }
    }

    #[test]
    fn empty_drawing_spawns_nothing() {
        assert_eq!(drawing_unit_count(&Drawing::default()), 0);
    }

    #[test]
    fn count_matches_what_the_sim_actually_spawns() {
        for (brush, width, len) in [
            (0u32, 12.0f32, 400.0f32),
            (8, 20.0, 200.0),
            (16, 30.0, 900.0),
        ] {
            let d = Drawing {
                strokes: vec![stroke(brush, width, len)],
            };
            let spawned = spawn_units(&d, 0).len() as u32;
            assert_eq!(
                drawing_unit_count(&d),
                spawned,
                "brush {brush} width {width} len {len}"
            );
        }
    }

    #[test]
    fn a_longer_stroke_spawns_more() {
        let short = drawing_unit_count(&Drawing {
            strokes: vec![stroke(0, 12.0, 100.0)],
        });
        let long = drawing_unit_count(&Drawing {
            strokes: vec![stroke(0, 12.0, 400.0)],
        });
        assert!(short > 0);
        assert!(long > short, "short {short} long {long}");
    }

    #[test]
    fn spacing_matches_the_sim_for_a_known_brush() {
        // Soldier's spacing is 21.12 in the sim's table.
        let s = spacing_for(0).unwrap();
        assert!((s - 21.12).abs() < 1e-3, "got {s}");
    }
}
