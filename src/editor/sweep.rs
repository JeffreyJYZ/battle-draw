//! The erase sweep: the reference takes units out of the field, not just ink off the drawing.
//!
//! `erase()` walks the drag in `max(1, ceil(len / max(2, 0.5 * radius)))` steps and calls
//! `sim.eraseCircle(x, y, radius)` at each (`c3e6031.pretty.js:9663-9681`), which frees every
//! live unit whose centre is inside that circle (`:6959-6969`). The drawn field and the units are
//! one object there; here the drawing is the field, so the same circles cut the ink **and** free
//! the units of a held round, and the round that starts afterwards fights exactly the survivors.

use super::EditorState;
use super::erase;
use crate::sim::world::Unit;
use crate::types::{Stroke, Vec2};

/// The circle centres the reference erases along the segment `from` → `to`.
///
/// Extracted `:9669-9680`: the step is `max(2, radius / 2)`, at least one step, and the last
/// centre is the current pointer position, never the previous one.
pub fn circles(from: Vec2, to: Vec2, radius: f32) -> Vec<Vec2> {
    let len = ((to.x - from.x).powi(2) + (to.y - from.y).powi(2)).sqrt();
    let step = (radius * 0.5).max(2.0);
    let n = (len / step).ceil().max(1.0) as usize;
    (1..=n)
        .map(|c| {
            let t = c as f32 / n as f32;
            Vec2 {
                x: from.x + (to.x - from.x) * t,
                y: from.y + (to.y - from.y) * t,
            }
        })
        .collect()
}

/// Frees every live unit whose centre is inside the circle; the number it took out.
///
/// Extracted `eraseCircle` (`:6959-6969`): the test is the unit's **centre** against the radius,
/// so a body that only overlaps the circle survives, exactly as `queryRadius` finds it.
pub fn erase_units(units: &mut [Unit], centre: Vec2, radius: f32) -> usize {
    let mut freed = 0;
    for u in units.iter_mut() {
        if !u.alive {
            continue;
        }
        let (dx, dy) = (u.pos.x - centre.x, u.pos.y - centre.y);
        if dx * dx + dy * dy <= radius * radius {
            u.alive = false;
            freed += 1;
        }
    }
    freed
}

/// Cuts the drawing along the drag and hands back the circles the caller applies to a field.
///
/// One call is one undo step, however many circles the drag covered, and the sweep starts where
/// the previous call ended so a fast drag leaves no gap between two pointer events.
pub fn erase_drawing(s: &mut EditorState, x: f32, y: f32) -> Vec<Vec2> {
    // `brush_size` is a radius (pointer.rs:103-114), and the bundle erases with
    // the full `this.radius` (`c3e6031.pretty.js:9679` eraseCircle(x, y, radius)).
    // Halving it let a jittered stamp's circle miss the ink line entirely.
    let reach = s.brush_size;
    let to = Vec2 { x, y };
    let from = s.last_erase.unwrap_or(to);
    s.last_erase = Some(to);
    let circles = circles(from, to, reach);
    // A stroke no circle can reach keeps its exact bytes: skipping the cut here means a drag
    // over empty space neither resamples the ink nor records an undo step.
    let reaches = |st: &Stroke| circles.iter().any(|c| erase::hits(st, c.x, c.y, reach));
    if !s.drawing.strokes.iter().any(reaches) {
        return circles;
    }
    let mut next: Vec<Stroke> = Vec::with_capacity(s.drawing.strokes.len());
    for stroke in &s.drawing.strokes {
        if !reaches(stroke) {
            next.push(stroke.clone());
            continue;
        }
        let mut pieces = vec![stroke.clone()];
        for c in &circles {
            pieces = pieces
                .iter()
                .flat_map(|p| erase::cut(p, c.x, c.y, reach))
                .collect();
        }
        next.extend(pieces);
    }
    let e = &mut s.editor;
    e.history.replace(&mut e.drawing, next);
    circles
}

#[cfg(test)]
#[path = "sweep_tests.rs"]
mod tests;
