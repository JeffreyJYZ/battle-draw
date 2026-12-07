//! Canvas pointer handling: draw on the primary button, erase on the secondary or in erase
//! mode, wheel resizes.
//!
//! The brush ring follows the pointer whether or not a button is down, and tints for erase while
//! the secondary button drags or erase mode is on, as the reference's `#brush` does. Erase cuts
//! a circle out of the drawn field (see [`super::erase`]), so a stroke it crosses is split.

use super::{BrushCursor, EditorState, erase};
use crate::types::{Stroke, Vec2};
use crate::ui::theme;

/// A drag in progress: begin, extend, or commit-and-clear.
pub fn on_drag(st: &mut EditorState, d: &mut rune::Drag, tx: &mut rune::Tx) {
    st.cursor = BrushCursor::at(true, d.x, d.y);
    match d.phase {
        rune::Phase::Down => {
            if tx.button() == rune::PointerButton::Secondary || st.erasing {
                st.erasing = true;
                erase_near(st, d.x, d.y);
            } else {
                st.erasing = false;
                let brush = st.selected_brush as u32;
                st.current_stroke = Some(Stroke {
                    points: vec![Vec2 { x: d.x, y: d.y }],
                    width: st.brush_size,
                    brush,
                });
            }
            tx.live_only();
        }
        rune::Phase::Move => {
            if st.erasing {
                erase_near(st, d.x, d.y);
            } else if let Some(cs) = &mut st.current_stroke {
                cs.points.push(Vec2 { x: d.x, y: d.y });
            }
            tx.live_only();
        }
        rune::Phase::Up => {
            if !st.erasing
                && let Some(cs) = st.current_stroke.take()
            {
                st.history.push(&mut st.drawing, cs);
            }
            // Erase mode persists across strokes; only the press-and-erase state clears.
            st.erasing = st.erase_mode;
            tx.live_only();
        }
    }
}

/// The pointer moving over the canvas without a button: move the brush ring.
pub fn on_move(st: &mut EditorState, p: rune::PointerEvent, tx: &mut rune::Tx) {
    set_cursor(st, p.x, p.y, tx);
}

/// The pointer entering or leaving the canvas: the ring shows only while it is inside.
pub fn on_hover_change(st: &mut EditorState, inside: bool, tx: &mut rune::Tx) {
    st.cursor.visible = inside;
    tx.live_only();
}

/// Moves the brush ring to `(x, y)` in canvas points. Kept separate from [`on_move`] so it is
/// reachable from a test without building a `PointerEvent`.
pub fn set_cursor(st: &mut EditorState, x: f32, y: f32, tx: &mut rune::Tx) {
    st.cursor = BrushCursor::at(true, x, y);
    tx.live_only();
}

/// Cuts the erase circle at `(x, y)` out of every stroke, as one undoable step.
///
/// The circle's radius is the brush radius, matching the ring the pointer shows, so the erase
/// removes exactly what fills the visible circle. A stroke the circle crosses is split into the
/// runs that survive (see [`erase::cut`]); a miss records nothing.
pub fn erase_near(st: &mut EditorState, x: f32, y: f32) {
    let reach = st.brush_size * 0.5;
    if !st
        .drawing
        .strokes
        .iter()
        .any(|s| erase::touches(s, x, y, reach))
    {
        return;
    }
    let mut next: Vec<Stroke> = Vec::with_capacity(st.drawing.strokes.len());
    for stroke in &st.drawing.strokes {
        next.extend(erase::cut(stroke, x, y, reach));
    }
    st.history.replace(&mut st.drawing, next);
}

/// Wheel over the canvas resizes the brush by one step.
pub fn on_wheel(st: &mut EditorState, dy: f32, tx: &mut rune::Tx) -> bool {
    let delta = if dy > 0.0 {
        -theme::BRUSH_SCROLL_STEP
    } else {
        theme::BRUSH_SCROLL_STEP
    };
    st.brush_size = (st.brush_size + delta).clamp(theme::MIN_BRUSH_SIZE, theme::MAX_BRUSH_SIZE);
    tx.live_only();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with(points: Vec<Vec2>) -> EditorState {
        let mut s = EditorState::new();
        s.drawing.strokes.push(Stroke {
            points,
            width: 10.0,
            brush: 0,
        });
        s
    }

    fn line(x0: f32, x1: f32) -> Vec<Vec2> {
        vec![Vec2 { x: x0, y: 100.0 }, Vec2 { x: x1, y: 100.0 }]
    }

    #[test]
    fn erasing_through_the_middle_splits_the_stroke() {
        let mut s = state_with(line(100.0, 300.0));
        s.brush_size = theme::DEFAULT_BRUSH_SIZE;
        erase_near(&mut s, 200.0, 100.0);
        assert_eq!(s.drawing.strokes.len(), 2, "a cut must split, not delete");
        assert!(s.drawing.strokes[0].points.last().unwrap().x < 200.0);
        assert!(s.drawing.strokes[1].points.first().unwrap().x > 200.0);
    }

    #[test]
    fn erasing_away_from_the_stroke_changes_nothing() {
        let mut s = state_with(line(100.0, 300.0));
        erase_near(&mut s, 100.0, 500.0);
        assert_eq!(s.drawing.strokes.len(), 1);
    }

    #[test]
    fn the_circle_covers_what_the_ring_shows() {
        let mut s = state_with(vec![Vec2 { x: 100.0, y: 100.0 }]);
        s.brush_size = theme::MAX_BRUSH_SIZE;
        // Brush radius is half the size; just outside it the stroke survives, inside it goes.
        let edge = theme::MAX_BRUSH_SIZE * 0.5;
        let mut outside = state_with(vec![Vec2 {
            x: 100.0 + edge + 4.0,
            y: 100.0,
        }]);
        outside.brush_size = theme::MAX_BRUSH_SIZE;
        erase_near(&mut outside, 100.0, 100.0);
        assert_eq!(outside.drawing.strokes.len(), 1, "outside the radius");
        erase_near(&mut s, 100.0, 100.0);
        assert!(s.drawing.strokes.is_empty(), "inside the radius");
    }

    #[test]
    fn an_erase_can_be_undone_in_one_step() {
        let mut s = state_with(line(100.0, 300.0));
        erase_near(&mut s, 200.0, 100.0);
        assert_eq!(s.drawing.strokes.len(), 2);
        assert!(s.undo());
        assert_eq!(s.drawing.strokes.len(), 1, "undo restores the whole stroke");
    }

    #[test]
    fn the_pointer_move_shows_the_ring_at_the_pointer() {
        let mut s = EditorState::new();
        let mut tx = rune::Tx::default();
        set_cursor(&mut s, 42.0, 84.0, &mut tx);
        assert!(s.cursor.visible);
        assert_eq!((s.cursor.x, s.cursor.y), (42.0, 84.0));
    }
}
