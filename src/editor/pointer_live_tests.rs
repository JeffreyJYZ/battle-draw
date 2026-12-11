//! The brush ring must follow the pointer in the real view, not only in the editor model.
//!
//! The canvas hides the OS cursor (`editor/mod.rs` `Cursor::Hidden`), so if these fail the
//! player has no pointer at all over the drawing: no ring, no system cursor, nothing to aim.
//!
//! These tests assert the drawn shape, not only the model: `editor::view` builds the ring from
//! `cursor`/`ring_diameter` and the canvas from the drawing plus `current_stroke`, so the tests
//! build exactly those two shapes from the state the frame committed. `live_only` skips the
//! commit, which is why each test also asserts that the pointer event did not take that path
//! (`Runtime::live_only_events`) and that a commit ran (`FrameStats::commits`).

use super::{canvas, cursor, pointer};
use crate::app::AppState;
use crate::types::Screen;
use rune::{Env, Pick, Runtime, Shape};

const W: f32 = 1280.0;
const H: f32 = 720.0;
const DT: f64 = 1.0 / 60.0;

fn editor_runtime(size: (f32, f32)) -> Runtime<AppState> {
    let mut s = AppState::new();
    s.screen = Screen::Editor;
    let mut rt = Runtime::new(s, crate::app::view, size, Env::default());
    rt.frame(0.0);
    rt
}

/// The `brush-cursor` element's shape as `editor::view` builds it (`editor/mod.rs:207-208`).
fn drawn_ring(rt: &Runtime<AppState>) -> Shape {
    cursor::cursor_shape(
        rt.state.cursor,
        pointer::ring_diameter(&rt.state),
        rt.state.shows_erase_ring(),
        rt.state.brush_rgb(),
    )
}

/// The `canvas` element's shape as `editor::view` builds it (`editor/mod.rs:206`).
fn drawn_canvas(rt: &Runtime<AppState>, current: Option<&crate::types::Stroke>) -> Shape {
    canvas::canvas_shape(&rt.state.editor.drawing.strokes, current, W, H)
}

#[test]
fn moving_over_the_canvas_shows_the_ring() {
    let mut rt = editor_runtime((W, H));
    let committed = rt.stats.commits;
    let live = rt.live_only_events();
    rt.pointer_move(640.0, 400.0);
    rt.frame(DT);
    let all = rt
        .element_at_with(640.0, 400.0, Pick::new())
        .and_then(|p| p.key().map(str::to_string));
    let interactive = rt
        .element_at_with(640.0, 400.0, Pick::new().interactive(true))
        .and_then(|p| p.key().map(str::to_string));
    let ring = drawn_ring(&rt);
    println!(
        "hit all={all:?} interactive={interactive:?} visible={} at=({:.1},{:.1}) ring_ops={}",
        rt.state.cursor.visible,
        rt.state.cursor.x,
        rt.state.cursor.y,
        ring.ops.len()
    );
    assert_eq!(
        rt.live_only_events(),
        live,
        "the pointer move took the live-only path, so the screen stays stale until the next commit"
    );
    assert!(
        rt.stats.commits > committed,
        "the pointer move rebuilt nothing: the brush ring is already stale"
    );
    assert!(
        rt.state.cursor.visible,
        "the ring is hidden after a move over the canvas (topmost element {all:?})"
    );
    assert!((rt.state.cursor.x - 640.0).abs() < 1.0 && (rt.state.cursor.y - 400.0).abs() < 1.0);
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("brush-cursor") && !e.exiting),
        "the brush-cursor element is not mounted"
    );
    assert!(
        !ring.is_empty() && ring.ops.len() >= 2,
        "the brush-cursor element's shape is empty after a move (ops {})",
        ring.ops.len()
    );
}

#[test]
fn the_stroke_being_drawn_shows_its_sprites_before_release() {
    let mut rt = editor_runtime((W, H));
    rt.pointer_move(500.0, 360.0);
    rt.frame(DT);
    rt.pointer_down(500.0, 360.0);
    rt.frame(DT);
    let committed = rt.stats.commits;
    let live = rt.live_only_events();
    rt.pointer_move(560.0, 360.0);
    rt.frame(DT);

    let current = rt
        .state
        .current_stroke
        .as_ref()
        .map(|st| (st.points.len(), canvas::stroke_sprites(st), st.brush));
    println!("mid-drag stroke: points/sprites/brush = {current:?}");
    let (_, sprites, _) = current.expect("no stroke in progress mid-drag");

    let st = rt
        .state
        .current_stroke
        .clone()
        .expect("no stroke in progress mid-drag");
    let with = drawn_canvas(&rt, Some(&st));
    let without = drawn_canvas(&rt, None);
    let stroke_ops = canvas::canvas_shape(&[], Some(&st), W, H).ops.len() - 1;
    println!(
        "mid-drag canvas ops: with={} without={} stroke={stroke_ops}",
        with.ops.len(),
        without.ops.len()
    );

    assert_eq!(
        rt.live_only_events(),
        live,
        "the drag move took the live-only path, so the stroke in progress is not drawn until release"
    );
    assert!(
        rt.stats.commits > committed,
        "the drag move rebuilt nothing: the in-progress stroke never reached the canvas"
    );
    assert!(sprites > 0, "the stroke being drawn paints no sprites");
    assert!(
        with.ops.len() > without.ops.len(),
        "the canvas element's shape does not contain the stroke in progress"
    );
    assert_eq!(
        with.ops.len() - without.ops.len(),
        stroke_ops,
        "the canvas draws a different number of ops for the stroke in progress than its stamps need"
    );
    assert!(
        stroke_ops >= sprites,
        "the canvas shape has {stroke_ops} ops for {sprites} stamp sprites"
    );
}

#[test]
fn a_drag_over_the_canvas_draws_a_stroke() {
    let mut rt = editor_runtime((W, H));
    rt.pointer_move(500.0, 360.0);
    rt.pointer_down(500.0, 360.0);
    rt.pointer_move(600.0, 360.0);
    rt.pointer_up(600.0, 360.0);
    rt.frame(DT);
    let strokes = rt.state.editor.drawing.strokes.len();
    println!("strokes after a drag: {strokes}");
    assert_eq!(strokes, 1, "a drag over the canvas drew nothing");
}
