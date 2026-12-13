//! Undo/redo buttons in the palette header: present on the editor, live state follows the
//! history stacks, and a press drives the same `undo`/`redo` the keys drive.

use crate::app::AppState;
use crate::ui::dump::{dump, rect_of, row_with_key};
use crate::ui::{layout, palette, theme as t};
use rune::{Env, Runtime};

const V: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

fn runtime(state: AppState) -> Runtime<AppState> {
    let mut rt = Runtime::new(state, crate::app::view, V, Env::default());
    rt.frame(0.0);
    rt
}

fn rect(rt: &Runtime<AppState>, key: &str) -> [f32; 4] {
    rt.elements()
        .iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
        .rect
}

fn centre(r: [f32; 4]) -> (f32, f32) {
    (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)
}

fn click(rt: &mut Runtime<AppState>, key: &str) {
    let (x, y) = centre(rect(rt, key));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

/// Dump rects are printed to one decimal, so equality means within rounding distance.
fn close(a: [f32; 4], b: [f32; 4]) -> bool {
    (0..4).all(|i| (a[i] - b[i]).abs() <= 0.05)
}

fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// A state with one recorded stroke: the real drag-commit path, so history is non-empty.
fn state_with_history() -> AppState {
    let mut s = AppState::headless();
    s.editor
        .plan_push(crate::app::stroke(0, 200.0, 420.0, 320.0));
    s
}

#[test]
fn both_buttons_sit_in_the_panel_header_and_the_panel_rect_is_unchanged() {
    let rows = dump(AppState::headless(), V);
    let panel = layout::panel_rect(V);
    let painted = rect_of(row_with_key(&rows, "palette").expect("no palette panel"));
    assert!(
        close(painted, panel),
        "the panel's outer rect moved at 1280x720: {painted:?} vs {panel:?}"
    );

    let rects = palette::history_rects(panel);
    for (key, want) in [("history-undo", rects[0]), ("history-redo", rects[1])] {
        let row = row_with_key(&rows, key).unwrap_or_else(|| panic!("no {key}"));
        assert!(
            close(rect_of(row), want),
            "{key} is not where history_rects puts it: {:?} vs {want:?}",
            rect_of(row)
        );
        assert!(
            want[0] >= panel[0] && want[1] >= panel[1] && want[0] + want[2] <= panel[0] + panel[2],
            "{key} escapes the panel"
        );
    }
    // The pair clears every tab and chip on every tab, so it steals neither target.
    for tab in 0..4 {
        for tab_r in layout::tab_rects(panel, &palette::TAB_LABELS) {
            for h in rects {
                assert!(
                    !overlaps(h, tab_r),
                    "history button covers a tab on tab {tab}"
                );
            }
        }
        let n = palette::brushes_for_tab(tab).len();
        for chip_r in layout::chip_rects(panel, n) {
            for h in rects {
                assert!(
                    !overlaps(h, chip_r),
                    "history button covers a chip on tab {tab}"
                );
            }
        }
    }
    // Editor only: a battle draws no palette, so it draws no history buttons either.
    let mut battle = state_with_history();
    battle.start_battle();
    let rows = dump(battle, V);
    assert!(
        row_with_key(&rows, "history-undo").is_none(),
        "undo leaked into battle"
    );
    assert!(
        row_with_key(&rows, "history-redo").is_none(),
        "redo leaked into battle"
    );
    // The top strip keeps its four reference icons; history did not join it.
    let rows = dump(AppState::headless(), V);
    for name in ["erase", "clear", "bars", "sound"] {
        assert!(row_with_key(&rows, &format!("icon-{name}")).is_some());
    }
    assert_eq!(
        palette::history_rects(panel).len(),
        2,
        "exactly the undo/redo pair"
    );
}

#[test]
fn the_disabled_look_is_the_muted_ink_and_both_glyphs_draw() {
    let p = t::palette();
    assert_eq!(palette::history_ink(true), p.icon);
    assert_eq!(palette::history_ink(false), p.ink_muted);
    assert_ne!(palette::history_ink(true), palette::history_ink(false));
    for redo in [false, true] {
        for enabled in [false, true] {
            assert!(
                !palette::history_shape(redo, palette::history_ink(enabled)).is_empty(),
                "redraws nothing (redo={redo} enabled={enabled})"
            );
        }
    }
}

#[test]
fn presses_drive_the_same_history_the_keys_drive() {
    let mut rt = runtime(state_with_history());
    assert!(rt.state.editor.history.can_undo());
    assert!(!rt.state.editor.history.can_redo());
    assert_eq!(rt.state.editor.drawing.strokes.len(), 1);

    // Redo with nothing to redo is disabled: a press changes nothing and moves nothing.
    click(&mut rt, "history-redo");
    assert_eq!(rt.state.editor.drawing.strokes.len(), 1);
    assert!(
        rt.state.editor.palette_pos.is_none(),
        "a redo press moved the panel"
    );

    // A drag that starts on undo never moves the panel: the button owns its drag.
    let (x, y) = centre(rect(&rt, "history-undo"));
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(x + 40.0, y + 10.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x + 40.0, y + 10.0);
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state.editor.palette_pos.is_none(),
        "a drag starting on undo moved the panel"
    );
    assert_eq!(rt.state.editor.drawing.strokes.len(), 1);

    // Undo removes the recorded stroke, exactly as the U key path does.
    click(&mut rt, "history-undo");
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        0,
        "undo press did not undo"
    );
    assert!(!rt.state.editor.history.can_undo());
    assert!(rt.state.editor.history.can_redo());

    // Undo again while disabled: still nothing, and the stack is untouched.
    click(&mut rt, "history-undo");
    assert_eq!(rt.state.editor.drawing.strokes.len(), 0);
    assert!(rt.state.editor.history.can_redo());

    // Redo puts the stroke back, exactly as the R key path does.
    click(&mut rt, "history-redo");
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        1,
        "redo press did not redo"
    );
    assert!(rt.state.editor.history.can_undo());
    assert!(!rt.state.editor.history.can_redo());
    assert_eq!(
        rt.state.editor.selected_brush,
        state_with_history().editor.selected_brush,
        "a history press changed the brush selection"
    );
}
