//! Shared counts chrome: the fold state, one brush row, and the `+N more` control
//! both panels use.

use crate::data::BRUSHES;
use crate::types::BrushId;
use crate::ui::chip;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, canvas, row, text};
use std::cell::Cell;

/// Rows the counts panel shows before folding the rest into `+N more` (reference: 7).
pub const MAX_ROWS: usize = 7;
// The reference keeps `expanded` as component data (`1ba73cf.js` `UnitCounts`:
// `data(){return{…,expanded:!1}}`, `computed:{listed(){return this.expanded?this.order:…}}`).
// The port builds its view from `AppState`, whose editor fields belong to another lane and
// whose `src/app.rs` is owned elsewhere, so the one transient flag these two surfaces need
// lives here, beside the only code that reads it. Thread-local, not process-wide: a test
// thread and the live window each get their own toggle, so parallel tests cannot flip each
// other's panel.
thread_local! {
    static EXPANDED: Cell<bool> = const { Cell::new(false) };
}

/// Whether the counts panel is showing every brush rather than the first [`MAX_ROWS`].
pub fn expanded() -> bool {
    EXPANDED.with(Cell::get)
}

/// Sets the expanded state. Scene builders call it to photograph the panel folded and
/// expanded; tests use it to start from a known collapse.
pub fn set_expanded(value: bool) {
    EXPANDED.with(|cell| cell.set(value));
}

fn toggle_expanded() {
    EXPANDED.with(|cell| cell.set(!cell.get()));
}
/// Distance the panel keeps from the window's left and bottom edges (reference: 14).
pub const PANEL_INSET: f32 = 14.0;
/// Side of the brush sprite drawn at the head of a count row.
const SPRITE: f32 = 18.0;
/// The `+N more` / `Show less` control (`button.count-more`, `1ba73cf.js`
/// `UnitCounts`): `click` flips `expanded`, the label reads `Show less` while
/// it is open, and `.count-more` carries `cursor:pointer`.
pub(super) fn more_button(open: bool, total: usize, muted: Color) -> El {
    let label = if open {
        "Show less".to_string()
    } else {
        format!("+{} more", total - MAX_ROWS)
    };
    text(label.clone())
        .key("count-more")
        .role("button")
        .label(label)
        .px(6.0)
        .py(2.0)
        .radius(6.0)
        .cursor(Cursor::Pointer)
        .font(t::display(12.0, 500.0))
        .color(muted)
        .on_press(|_: &mut crate::app::AppState| toggle_expanded())
}
pub(super) fn count_row(brush: u32, n: u32, ink: Color, muted: Color) -> El {
    count_row_keyed(format!("count-{brush}"), brush, n, ink, muted)
}

pub(super) fn count_row_keyed(key: String, brush: u32, n: u32, ink: Color, muted: Color) -> El {
    let mut r = row().key(key).center_y().gap(6.0);
    if let Some(b) = crate::data::brush_by_id(BrushId(brush)) {
        r = r.child(
            canvas(chip::sprite_shape(b, SPRITE))
                .key("count-sprite")
                .size(SPRITE, SPRITE),
        );
    }
    r.child(
        text(n.to_string())
            .key("count-n")
            .font(t::display(12.0, 700.0))
            .color(ink),
    )
    .child(
        text(brush_name(brush))
            .key("count-name")
            .font(t::display(12.0, 500.0))
            .color(muted),
    )
}
/// The sprite a count row draws for `brush`, if the brush is known. Exposed so a test can check
/// that a row carries its brush's art and that two brushes differ.
pub fn row_sprite(brush: u32) -> Option<rune::Shape> {
    crate::data::brush_by_id(BrushId(brush)).map(|b| chip::sprite_shape(b, SPRITE))
}

fn brush_name(id: u32) -> &'static str {
    BRUSHES.get(id as usize).map(|b| b.name).unwrap_or("unit")
}

#[cfg(test)]
#[path = "row_tests.rs"]
mod tests;
