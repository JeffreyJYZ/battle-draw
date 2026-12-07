//! Canvas pointer handling: draw on the primary button, erase on the secondary, wheel resizes.
//!
//! The brush ring follows the pointer whether or not a button is down, and tints for erase while
//! the secondary button drags, as the reference's `#brush` does.

use super::{BrushCursor, EditorState};
use crate::types::{Stroke, Vec2};
use crate::ui::theme;

/// A drag in progress: begin, extend, or commit-and-clear.
pub fn on_drag(st: &mut EditorState, d: &mut rune::Drag, tx: &mut rune::Tx) {
    st.cursor = BrushCursor::at(true, d.x, d.y);
    match d.phase {
        rune::Phase::Down => {
            if tx.button() == rune::PointerButton::Secondary {
                st.erasing = true;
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
            st.erasing = false;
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

/// Drops any stroke with a point within twice the brush size of the pointer, as one undoable
/// erase. A sweep removes several strokes; each removal is its own undo step, so undo peels them
/// back one at a time — the same granularity as the eraser's own reach.
pub fn erase_near(st: &mut EditorState, x: f32, y: f32) {
    let reach = st.brush_size * 2.0;
    let mut hit: Vec<usize> = st
        .drawing
        .strokes
        .iter()
        .enumerate()
        .filter(|(_, stroke)| {
            stroke.points.iter().any(|p| {
                let dx = p.x - x;
                let dy = p.y - y;
                (dx * dx + dy * dy).sqrt() < reach
            })
        })
        .map(|(i, _)| i)
        .collect();
    hit.reverse();
    for index in hit {
        st.history.remove_at(&mut st.drawing, index);
    }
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

    #[test]
    fn erasing_near_a_point_removes_its_stroke() {
        let mut s = state_with(vec![Vec2 { x: 100.0, y: 100.0 }]);
        erase_near(&mut s, 101.0, 101.0);
        assert!(s.drawing.strokes.is_empty());
    }

    #[test]
    fn erasing_far_away_leaves_the_stroke() {
        let mut s = state_with(vec![Vec2 { x: 100.0, y: 100.0 }]);
        erase_near(&mut s, 400.0, 400.0);
        assert_eq!(s.drawing.strokes.len(), 1);
    }

    #[test]
    fn a_wider_brush_erases_from_further_away() {
        let mut thin = state_with(vec![Vec2 { x: 100.0, y: 100.0 }]);
        thin.brush_size = theme::MIN_BRUSH_SIZE;
        erase_near(&mut thin, 100.0 + theme::MIN_BRUSH_SIZE * 2.5, 100.0);
        assert_eq!(thin.drawing.strokes.len(), 1, "a thin brush must not reach");

        let mut thick = state_with(vec![Vec2 { x: 100.0, y: 100.0 }]);
        thick.brush_size = theme::MAX_BRUSH_SIZE;
        erase_near(&mut thick, 100.0 + theme::MIN_BRUSH_SIZE * 2.5, 100.0);
        assert!(thick.drawing.strokes.is_empty(), "a thick brush must reach");
    }

    #[test]
    fn an_erase_can_be_undone() {
        let mut s = state_with(vec![Vec2 { x: 100.0, y: 100.0 }]);
        erase_near(&mut s, 101.0, 101.0);
        assert!(s.drawing.strokes.is_empty());
        assert!(s.undo());
        assert_eq!(
            s.drawing.strokes.len(),
            1,
            "undo must restore the erased stroke"
        );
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
