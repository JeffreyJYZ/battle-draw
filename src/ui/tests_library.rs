//! Editor affordances in the rendered tree: the brush ring and the saved-drawings panel.

use crate::app::AppState;
use crate::ui::dump::{dump, keys_of, row_with_key};
use crate::ui::theme as t;

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

fn app_with_saved_slots() -> AppState {
    let mut state = AppState::new();
    state.editor.library.names = vec!["Drawing 1".into(), "Drawing 2".into()];
    state.editor.library.open = true;
    state.editor.library.sel = Some(1);
    state
}

#[test]
fn the_brush_cursor_layer_is_always_in_the_tree() {
    let rows = dump(AppState::new(), SIZE);
    assert!(
        row_with_key(&rows, "brush-cursor").is_some(),
        "the ring must exist even before the pointer arrives: {rows:#?}"
    );
    assert!(
        row_with_key(&rows, "brush-cursor")
            .unwrap()
            .contains("role=image"),
        "the ring is drawn by a canvas"
    );
}

#[test]
fn a_closed_library_draws_no_panel() {
    let rows = dump(AppState::new(), SIZE);
    assert!(row_with_key(&rows, "library").is_none());
}

#[test]
fn an_open_library_draws_one_row_per_slot_plus_its_buttons() {
    let rows = dump(app_with_saved_slots(), SIZE);
    assert!(row_with_key(&rows, "library").is_some(), "{rows:#?}");
    for i in 0..2 {
        assert!(
            row_with_key(&rows, &format!("library-slot-{i}")).is_some(),
            "missing slot {i}"
        );
    }
    let keys = keys_of(&rows);
    for want in ["library-save", "library-delete", "library-close"] {
        assert!(keys.iter().any(|k| k == want), "missing {want}");
    }
}

#[test]
fn the_selected_slot_is_marked_and_labelled() {
    let rows = dump(app_with_saved_slots(), SIZE);
    let row = row_with_key(&rows, "library-slot-1").unwrap();
    assert!(row.contains("label=Drawing 2"), "{row}");
    assert!(row.contains("role=button"), "{row}");
}

#[test]
fn the_menu_icon_opens_the_picker() {
    // The panel is state-driven: the same view draws it once the state says open.
    let mut state = AppState::new();
    state.editor.library.base =
        Some(std::env::temp_dir().join(format!("battle-draw-ui-lib-{}", std::process::id())));
    let closed = dump(state, SIZE);
    assert!(row_with_key(&closed, "library").is_none());
    let mut state = AppState::new();
    state.editor.library.base =
        Some(std::env::temp_dir().join(format!("battle-draw-ui-lib-{}", std::process::id())));
    state.editor.toggle_library();
    let open = dump(state, SIZE);
    assert!(row_with_key(&open, "library").is_some());
}

#[test]
fn the_panel_sits_on_the_drawing_area_and_clear_of_the_palette() {
    let rows = dump(app_with_saved_slots(), SIZE);
    let r = crate::ui::dump::rect_of(row_with_key(&rows, "library").unwrap());
    let c = crate::ui::layout::content_rect(SIZE);
    let palette = crate::ui::layout::panel_rect(SIZE);
    assert!(
        r[0] >= c[0] - 1.0 && r[1] >= c[1] - 1.0,
        "outside the canvas"
    );
    assert!(r[0] + r[2] <= palette[0], "panel overlaps the palette");
}
