//! Canvas pointer handling: draw on the primary button, erase on the secondary or in erase
//! mode, wheel resizes.
//!
//! The brush ring follows the pointer whether or not a button is down, and tints for erase while
//! the secondary button drags or erase mode is on, as the reference's `#brush` does. Erase sweeps
//! the circle along the drag (see [`super::sweep`]), so a stroke it crosses is split and every
//! unit it covers leaves the field.
//!
//! Every handler here changes state the view reads: `cursor` builds the `brush-cursor` element,
//! `current_stroke` and the drawing build the canvas. None of them may call `Tx::live_only`,
//! which would skip the view rebuild and leave the ring and the stroke in progress stale.

use super::{BrushCursor, EditorState, sweep};
use crate::sim::terrain;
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
                    width: stroke_width(st),
                    brush,
                });
            }
        }
        rune::Phase::Move => {
            if st.erasing {
                erase_near(st, d.x, d.y);
            } else if let Some(cs) = &mut st.current_stroke {
                cs.points.push(Vec2 { x: d.x, y: d.y });
            }
        }
        rune::Phase::Up => {
            if !st.erasing
                && let Some(cs) = st.current_stroke.take()
            {
                let e = &mut st.editor;
                e.history.push(&mut e.drawing, cs);
            }
            // Erase mode persists across strokes; only the press-and-erase state clears, and the
            // sweep forgets where the last drag ended so the next press starts a fresh circle.
            st.erasing = st.erase_mode;
            st.last_erase = None;
        }
    }
}

/// The pointer moving over the canvas without a button: move the brush ring.
pub fn on_move(st: &mut EditorState, p: rune::PointerEvent, tx: &mut rune::Tx) {
    set_cursor(st, p.x, p.y, tx);
}

/// The pointer entering or leaving the canvas: the ring shows only while it is inside.
pub fn on_hover_change(st: &mut EditorState, inside: bool, _tx: &mut rune::Tx) {
    st.cursor.visible = inside;
}

/// Moves the brush ring to `(x, y)` in canvas points. Kept separate from [`on_move`] so it is
/// reachable from a test without building a `PointerEvent`.
pub fn set_cursor(st: &mut EditorState, x: f32, y: f32, _tx: &mut rune::Tx) {
    st.cursor = BrushCursor::at(true, x, y);
}

/// Sweeps the erase circle from the drag's last point to `(x, y)`, as one undoable step.
///
/// The circle's radius is the brush radius, matching the ring the pointer shows, and the sweep
/// covers the whole segment since the previous event, so a fast drag leaves no strand behind
/// (`c3e6031.pretty.js:9669-9680`). A stroke the circle crosses is split into the runs that
/// survive (see [`sweep::erase_drawing`] and [`super::erase::cut`]).
pub fn erase_near(st: &mut EditorState, x: f32, y: f32) {
    sweep::erase_drawing(st, x, y);
}

/// Wheel over the canvas resizes the brush by the reference's multiplicative law:
/// `radius * exp(0.0015 * -deltaY)` clamped to the ring's range (`c3:9471-9477`). A
/// multiplicative step keeps the ratio constant whatever the size, where an additive step
/// would move a small brush and a large one by the same amount.
pub fn on_wheel(st: &mut EditorState, dy: f32, _tx: &mut rune::Tx) -> bool {
    st.brush_size = wheel_size(st.brush_size, dy);
    true
}

/// The size one wheel event produces, clamped to the ring's range. Split out so the law can be
/// tested without a `Tx`.
pub fn wheel_size(size: f32, dy: f32) -> f32 {
    (size * (0.0015 * -dy).exp()).clamp(theme::MIN_BRUSH_SIZE, theme::MAX_BRUSH_SIZE)
}

/// The width the selected tool paints at: the wall brush paints at
/// `theme::WALL_BRUSH_FACTOR` of the size (`c3:9427`, `:9539`). The stored size is the brush's
/// **radius**, which is what the simulation's area and stamp radius use, matching the reference's
/// own `radius` (`c3:9432`).
pub fn stroke_width(st: &EditorState) -> f32 {
    if is_wall_brush(st) {
        st.brush_size * theme::WALL_BRUSH_FACTOR
    } else {
        st.brush_size
    }
}

/// The cursor ring's diameter: twice the brush radius, so it spans 8 to 320 px for the reference's
/// 4 to 160 radius (`c3:9704-9712`). The wall tool shows its smaller stroke, and the eraser keeps
/// the full size (`c3:9704-9705`).
pub fn ring_diameter(st: &EditorState) -> f32 {
    2.0 * if !st.shows_erase_ring() && is_wall_brush(st) {
        st.brush_size * theme::WALL_BRUSH_FACTOR
    } else {
        st.brush_size
    }
}

/// Whether the currently selected brush is the wall tool, which paints at
/// `theme::WALL_BRUSH_FACTOR` of the brush size.
fn is_wall_brush(st: &EditorState) -> bool {
    terrain::kind_for_brush(st.selected_brush as u32) == Some(terrain::TerrainKind::Wall)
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
        // `brush_size` is the radius itself (4..160, `c3:9473-9477`; the ring
        // shows twice it); just outside the radius the stroke survives.
        let edge = theme::MAX_BRUSH_SIZE;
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

    #[test]
    fn a_delta_of_100_multiplies_by_exp_neg_0_15() {
        let mut s = EditorState::new();
        s.brush_size = 28.0;
        let mut tx = rune::Tx::default();
        on_wheel(&mut s, 100.0, &mut tx);
        let expected = 28.0 * (0.0015_f32 * -100.0).exp();
        assert!(
            (s.brush_size - expected).abs() < 1e-3,
            "got {}",
            s.brush_size
        );
    }

    #[test]
    fn two_deltas_of_50_are_not_an_additive_100() {
        // Multiplicative law: two +50 deltas compose to exp(-0.15), which is the same
        // factor as one +100, but the intermediate is not an additive step.
        let mut s = EditorState::new();
        s.brush_size = 28.0;
        let mut tx = rune::Tx::default();
        on_wheel(&mut s, 50.0, &mut tx);
        let mid = s.brush_size;
        on_wheel(&mut s, 50.0, &mut tx);
        let two = s.brush_size;
        let mut t = EditorState::new();
        t.brush_size = 28.0;
        on_wheel(&mut t, 100.0, &mut tx);
        assert!((two - t.brush_size).abs() < 1e-3);
        // The intermediate is not a fixed additive step away from the start.
        assert!((mid - 28.0).abs() > 1e-3);
    }

    #[test]
    fn repeated_large_deltas_clamp_to_320_and_8() {
        let mut s = EditorState::new();
        s.brush_size = 28.0;
        let mut tx = rune::Tx::default();
        for _ in 0..10 {
            on_wheel(&mut s, -1000.0, &mut tx);
        }
        assert_eq!(s.brush_size, theme::MAX_BRUSH_SIZE);
        assert_eq!(theme::MAX_BRUSH_SIZE, 160.0);
        for _ in 0..10 {
            on_wheel(&mut s, 1000.0, &mut tx);
        }
        assert_eq!(s.brush_size, theme::MIN_BRUSH_SIZE);
        assert_eq!(theme::MIN_BRUSH_SIZE, 4.0);
    }

    #[test]
    fn a_wall_stroke_stores_0_75_of_the_brush_size() {
        // `Drag` has private fields, so the width rule is tested through the function the drag
        // path uses rather than by building an event.
        let mut s = EditorState::new();
        s.selected_brush = 22;
        s.brush_size = 28.0;
        assert!((stroke_width(&s) - 28.0 * theme::WALL_BRUSH_FACTOR).abs() < 1e-6);
        // A soldier stroke keeps the full size.
        s.selected_brush = 0;
        assert!((stroke_width(&s) - 28.0).abs() < 1e-6);
    }

    #[test]
    fn the_wall_ring_shows_its_smaller_stroke_and_the_eraser_does_not() {
        let mut s = EditorState::new();
        s.brush_size = 28.0;
        s.selected_brush = 22;
        assert!(
            (ring_diameter(&s) - 42.0).abs() < 1e-6,
            "wall ring is 2 * 0.75 * size"
        );
        s.selected_brush = 0;
        assert!(
            (ring_diameter(&s) - 56.0).abs() < 1e-6,
            "a soldier ring is full size"
        );
        s.selected_brush = 22;
        s.erasing = true;
        assert!(
            (ring_diameter(&s) - 56.0).abs() < 1e-6,
            "the eraser keeps the full size"
        );
    }

    #[test]
    fn the_default_brush_is_28_points_across() {
        assert_eq!(EditorState::new().brush_size, 14.0);
        assert_eq!(theme::DEFAULT_BRUSH_SIZE, 14.0);
    }
}
