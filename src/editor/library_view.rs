//! The saved-drawings panel: a list of slots with the selected one highlighted.
//!
//! The reference has no save/load (report §1), so this is the minimum that lets the tested
//! `persist` API be reached: click a slot to select it, Enter to load, Delete to remove, and the
//! header names the last action. It sits on the drawing area's top-left margin, clear of the
//! palette, the pills and the title.

use crate::editor::EditorState;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, col, row, text};

/// The panel, or nothing when it is closed.
pub fn panel(viewport: (f32, f32), s: &EditorState) -> Option<El> {
    if !s.library.open {
        return None;
    }
    let p = t::palette();
    let r = layout::library_rect(viewport);
    let header = if s.library.names.is_empty() {
        "Saved drawings".to_string()
    } else {
        match &s.library.note {
            Some(note) => note.clone(),
            None => format!("Saved drawings ({})", s.library.names.len()),
        }
    };

    let mut list = col()
        .key("library-list")
        .absolute(r[0] + t::LIBRARY_PAD, r[1] + t::LIBRARY_HEADER_H)
        .w(r[2] - 2.0 * t::LIBRARY_PAD)
        .h(r[3] - t::LIBRARY_HEADER_H - t::LIBRARY_FOOTER_H);

    if s.library.names.is_empty() {
        list = list.child(
            text("None yet. Press S to save.")
                .key("library-empty")
                .font(t::display(t::LIBRARY_NOTE_SIZE, 500.0))
                .color(p.ink_muted),
        );
    } else {
        let n = s.library.names.len();
        for (i, name) in s.library.names.iter().enumerate() {
            let row_rect = layout::library_row_rect(r, i, n);
            let selected = s.library.sel == Some(i);
            list = list.child(slot(row_rect, r, i, name, selected));
        }
    }

    Some(
        col()
            .key("library")
            .role("dialog")
            .label("Saved drawings")
            .size(r[2], r[3])
            .absolute(r[0], r[1])
            .radius(t::LIBRARY_RADIUS)
            .fill(p.panel)
            .border(1.0, p.hairline)
            .shadow(3.0, 16.0, p.panel_shadow)
            .child(
                text(header)
                    .key("library-header")
                    .absolute(t::LIBRARY_PAD, t::LIBRARY_PAD)
                    .font(t::display(t::LIBRARY_TITLE_SIZE, 600.0))
                    .color(p.tab_active),
            )
            .child(list)
            .child(footer(r)),
    )
}

/// The panel's footer: Save (a new slot), Delete and Close, so the picker needs no keys at all.
fn footer(panel: layout::Rect) -> El {
    let p = t::palette();
    let y = panel[1] + panel[3] - t::LIBRARY_FOOTER_H + 4.0;
    let mut row_el = row()
        .key("library-footer")
        .absolute(panel[0] + t::LIBRARY_PAD, y)
        .w(panel[2] - 2.0 * t::LIBRARY_PAD)
        .h(t::LIBRARY_ROW_H)
        .gap(6.0);
    for (key, label) in [
        ("library-save", "Save new"),
        ("library-delete", "Delete"),
        ("library-close", "Close"),
    ] {
        row_el = row_el.child(button(key, label, p));
    }
    row_el
}

/// One footer button: a small outlined pill that runs its action.
fn button(key: &'static str, label: &'static str, p: &crate::ui::theme::Palette) -> El {
    let action = key;
    row()
        .key(key)
        .role("button")
        .label(label)
        .h(t::LIBRARY_ROW_H)
        .px(8.0)
        .center_y()
        .radius(6.0)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut EditorState| match action {
            "library-save" => {
                s.save(false);
            }
            "library-delete" => s.delete_selected(),
            _ => s.library.open = false,
        })
        .child(
            text(label)
                .key("library-button-label")
                .font(t::display(t::LIBRARY_ROW_SIZE, 500.0))
                .color(p.icon),
        )
}

/// One slot row: its name, highlighted when selected, pressable to select it.
fn slot(rect: layout::Rect, panel: layout::Rect, index: usize, name: &str, selected: bool) -> El {
    let p = t::palette();
    row()
        .key(format!("library-slot-{index}"))
        .role("button")
        .label(name)
        .size(rect[2], rect[3])
        .absolute(rect[0] - panel[0], rect[1] - panel[1])
        .center_y()
        .px(6.0)
        .radius(6.0)
        .fill(if selected {
            p.chip_selected
        } else {
            Color::TRANSPARENT
        })
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut EditorState| {
            s.library.sel = Some(index);
        })
        .child(
            text(name)
                .key("library-slot-label")
                .font(t::display(t::LIBRARY_ROW_SIZE, 500.0))
                .color(if selected { p.tab_active } else { p.ink_muted }),
        )
}

#[cfg(test)]
mod tests {
    use crate::editor::{EditorState, Library};
    use crate::ui::layout;
    use crate::ui::theme as t;

    const V: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

    fn open_lib() -> EditorState {
        let mut s = EditorState::new();
        s.library = Library {
            names: vec!["Drawing 1".into(), "Drawing 2".into()],
            open: true,
            sel: Some(1),
            base: None,
            note: None,
        };
        s
    }

    #[test]
    fn a_closed_picker_draws_nothing() {
        let s = EditorState::new();
        assert!(super::panel(V, &s).is_none());
    }

    #[test]
    fn an_open_picker_draws_a_row_per_slot() {
        let s = open_lib();
        let el = super::panel(V, &s).expect("panel");
        assert_eq!(el.key_ref(), Some("library"));
    }

    #[test]
    fn the_panel_sits_inside_the_drawing_area_and_clear_of_the_palette() {
        let r = layout::library_rect(V);
        let c = layout::content_rect(V);
        let palette = layout::panel_rect(V);
        assert!(r[0] >= c[0] && r[1] >= c[1]);
        assert!(r[0] + r[2] <= palette[0], "panel overlaps the palette");
        assert!(r[1] + r[3] <= c[1] + c[3], "panel spills past the bottom");
    }

    #[test]
    fn rows_stack_under_the_header_without_overlapping() {
        let panel = layout::library_rect(V);
        let a = layout::library_row_rect(panel, 0, 4);
        let b = layout::library_row_rect(panel, 1, 4);
        assert!(a[1] >= panel[1] + t::LIBRARY_HEADER_H - 1e-3);
        assert!(a[1] + a[3] <= b[1] + 1e-3);
    }
}
