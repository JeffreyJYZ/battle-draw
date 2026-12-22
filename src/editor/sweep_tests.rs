//! The sweep's two halves: the circles the reference walks, and the units they take out.

use super::*;
use crate::types::Stroke;

fn line(x0: f32, x1: f32, y: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
        width: 12.0,
        brush: 0,
    }
}

fn state_with(stroke: Stroke) -> EditorState {
    let mut s = EditorState::new();
    s.brush_size = 12.0;
    s.editor.history.push(&mut s.editor.drawing, stroke);
    s
}

#[test]
fn the_sweep_walks_the_drag_in_half_radius_steps() {
    let c = circles(Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 100.0, y: 0.0 }, 20.0);
    assert_eq!(c.len(), 10, "100 px at a 10 px step is ten circles");
    assert!((c[0].x - 10.0).abs() < 1e-4, "first centre is one step in");
    assert!(
        (c.last().unwrap().x - 100.0).abs() < 1e-4,
        "the last centre is the pointer"
    );
}

#[test]
fn a_standstill_press_still_sweeps_once() {
    let p = Vec2 { x: 40.0, y: 40.0 };
    let c = circles(p, p, 20.0);
    assert_eq!(c.len(), 1, "a click erases one circle");
    assert_eq!(c[0], p);
}

#[test]
fn the_step_never_shrinks_below_two_pixels() {
    // A hair-thin brush would otherwise ask for thousands of circles per event.
    let c = circles(Vec2::default(), Vec2 { x: 20.0, y: 0.0 }, 1.0);
    assert_eq!(c.len(), 10, "a 2 px floor gives ten circles over 20 px");
}

#[test]
fn a_fast_drag_leaves_no_strand_between_two_events() {
    // The reference interpolates the circle along the drag (`:9669-9680`), so a drag that
    // reports only its two ends must still be cut the whole way through: no piece may have a
    // point inside the swept span.
    let mut s = state_with(line(100.0, 500.0, 100.0));
    erase_drawing(&mut s, 140.0, 100.0);
    erase_drawing(&mut s, 460.0, 100.0);
    assert_eq!(s.drawing.strokes.len(), 2, "the sweep must split the line");
    for stroke in &s.drawing.strokes {
        assert!(
            stroke.points.iter().all(|p| p.x <= 140.5 || p.x >= 459.5),
            "a point survived inside the sweep"
        );
    }
}

#[test]
fn an_erase_through_the_middle_keeps_both_ends() {
    let mut s = state_with(line(100.0, 500.0, 100.0));
    erase_drawing(&mut s, 300.0, 100.0);
    assert_eq!(s.drawing.strokes.len(), 2, "one cut, two pieces");
    assert!(s.drawing.strokes[0].points[0].x <= 100.0);
    assert!(s.drawing.strokes[1].points.last().unwrap().x >= 500.0);
}

#[test]
fn a_sweep_is_one_undo_step_per_call() {
    let mut s = state_with(line(100.0, 500.0, 100.0));
    erase_drawing(&mut s, 300.0, 100.0);
    assert_eq!(s.drawing.strokes.len(), 2);
    assert!(s.undo());
    assert_eq!(s.drawing.strokes.len(), 1, "undo restores the whole stroke");
}

#[test]
fn a_sweep_that_misses_the_ink_records_nothing_and_keeps_the_bytes() {
    let mut s = state_with(line(100.0, 500.0, 100.0));
    let before = s.drawing.strokes[0].clone();
    let steps = s.editor.history.undo_len();
    let circles = erase_drawing(&mut s, 300.0, 400.0);
    assert!(!circles.is_empty(), "the drag still sweeps its circles");
    assert_eq!(
        s.editor.history.undo_len(),
        steps,
        "a miss records no history step"
    );
    assert_eq!(
        s.drawing.strokes[0], before,
        "a miss must not resample or clone the ink away"
    );
}

#[test]
fn only_the_strokes_a_circle_reaches_are_rewritten() {
    let mut s = EditorState::new();
    s.brush_size = 12.0;
    s.editor
        .history
        .push(&mut s.editor.drawing, line(100.0, 300.0, 100.0));
    s.editor
        .history
        .push(&mut s.editor.drawing, line(100.0, 300.0, 600.0));
    let far = s.drawing.strokes[1].clone();
    erase_drawing(&mut s, 200.0, 100.0);
    assert_eq!(
        s.drawing.strokes.len(),
        3,
        "one cut, two pieces, one intact"
    );
    assert_eq!(
        s.drawing.strokes[2], far,
        "the stroke out of reach keeps its exact points"
    );
}

#[test]
fn undo_after_a_cut_restores_the_exact_prior_strokes() {
    let mut s = state_with(line(100.0, 500.0, 100.0));
    let before = s.drawing.strokes[0].clone();
    erase_drawing(&mut s, 300.0, 100.0);
    assert_eq!(s.drawing.strokes.len(), 2);
    assert!(s.undo());
    assert_eq!(s.drawing.strokes.len(), 1);
    assert_eq!(
        s.drawing.strokes[0], before,
        "undo restores the exact pre-cut stroke"
    );
    assert!(s.redo());
    assert_eq!(s.drawing.strokes.len(), 2, "redo reapplies the cut");
}

#[test]
fn only_the_units_inside_the_circle_are_freed() {
    use crate::sim::battle::Battle;
    use crate::types::Drawing;
    let d = Drawing {
        strokes: vec![line(100.0, 400.0, 100.0)],
    };
    let mut b = Battle::new_normal(&d, &Drawing::default(), 7);
    assert!(
        b.world.units.len() > 3,
        "need neighbours to test the radius"
    );
    let before = b.world.units.iter().filter(|u| u.alive).count();
    let target = b.world.units[0].pos;
    let freed = erase_units(&mut b.world.units, target, 1.0);
    assert_eq!(freed, 1, "a 1 px circle holds one unit centre");
    let after = b.world.units.iter().filter(|u| u.alive).count();
    assert_eq!(after, before - 1);
    assert!(!b.world.units[0].alive, "the unit under the circle is gone");
}

#[test]
fn a_unit_whose_body_overlaps_but_centre_does_not_survives() {
    use crate::sim::battle::Battle;
    use crate::types::Drawing;
    let d = Drawing {
        strokes: vec![line(100.0, 400.0, 100.0)],
    };
    let mut b = Battle::new_normal(&d, &Drawing::default(), 7);
    let neighbour = b.world.units[1].pos;
    // Halfway to the neighbour, well inside its body and outside the next centre.
    let midpoint = Vec2 {
        x: (b.world.units[0].pos.x + neighbour.x) * 0.5,
        y: (b.world.units[0].pos.y + neighbour.y) * 0.5,
    };
    assert_eq!(
        erase_units(&mut b.world.units, midpoint, 1.0),
        0,
        "the test is the centre, as `queryRadius` measures it"
    );
}
