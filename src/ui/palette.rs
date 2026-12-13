//! Palette panel: four category tabs and one chip row, floating bottom-centre.
//!
//! Painted from the same rects [`crate::ui::layout`] hands a hit test, so a chip that draws is a
//! chip that presses.

mod chips;
mod drag;
mod history;
mod tabs;
mod tooltip;

pub use drag::on_palette_drag;
pub use history::{history_fill, history_ink, history_rects, history_ring, history_shape};
pub use tabs::{CATEGORIES, TAB_LABELS, TABS, Tab, brushes_for_tab};

use crate::editor::EditorState;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{El, col};

/// The panel for the editor's current tab and brush.
pub fn panel(
    viewport: (f32, f32),
    tab: usize,
    selected_brush: u32,
    hovered_brush: Option<u32>,
    can_undo: bool,
    can_redo: bool,
    pos: Option<(f32, f32)>,
) -> El {
    let p = t::palette();
    let rect = match pos {
        Some(p) => layout::panel_rect_at(layout::clamp_panel_pos(viewport, p)),
        None => layout::panel_rect(viewport),
    };
    let brushes = brushes_for_tab(tab);
    let chips = layout::chip_rects(rect, brushes.len());

    let mut root = col()
        .key("palette")
        .size(rect[2], rect[3])
        .absolute(rect[0], rect[1])
        .radius(t::PANEL_RADIUS)
        .fill(p.panel)
        .border(1.0, p.hairline)
        .shadow(3.0, 16.0, p.panel_shadow)
        // The panel is opaque, so a press on its background must stop here. Without a
        // handler the press falls through to the canvas under it and draws a stray stroke.
        .on_press(|_: &mut EditorState| {})
        // Dragging the panel's padding (or any other non-chip surface) moves it. Chips and the
        // history buttons carry their own `on_drag` (a no-op) so a press that starts on them
        // never moves the panel: a chip drag still selects the chip. The tab row does not — a
        // drag that starts on a tab moves the panel, which `palette_move_tests` asserts.
        .on_drag(on_palette_drag);

    root = root
        .child(tabs::tab_row(rect, tab))
        .child(history::history_button(rect, false, can_undo))
        .child(history::history_button(rect, true, can_redo))
        .child(chips::chip_row(rect, &brushes, &chips, selected_brush));

    if let Some(tooltip) = tooltip::tooltip(rect, &brushes, &chips, hovered_brush) {
        root = root.child(tooltip);
    }
    root
}

#[cfg(test)]
#[path = "palette_move_tests.rs"]
mod palette_move_tests;

#[cfg(test)]
#[path = "palette_history_tests.rs"]
mod palette_history_tests;

#[cfg(test)]
#[path = "palette_history_ink_tests.rs"]
mod palette_history_ink_tests;
