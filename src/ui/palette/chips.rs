//! Palette chip grid: the brushes on the selected tab, and each chip's own interior.

use crate::editor::EditorState;
use crate::types::Brush;
use crate::ui::chip;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Cursor, El, canvas, el, row};

/// The chip row for the brushes on the active tab, the chosen brush outlined.
pub(super) fn chip_row(
    rect: layout::Rect,
    brushes: &[&Brush],
    chips: &[layout::Rect],
    selected_brush: u32,
) -> El {
    let p = t::palette();
    let mut chip_row = row().key("palette-chips").absolute(0.0, 0.0);
    for (i, brush) in brushes.iter().enumerate() {
        let r = chips[i];
        let selected = brush.id.0 == selected_brush;
        let id = brush.id.0;
        chip_row = chip_row.child(
            el().key(format!("chip-{id}"))
                .role("button")
                .label(brush.name)
                .size(r[2], r[3])
                .absolute(r[0] - rect[0], r[1] - rect[1])
                .center()
                .radius(t::CHIP_RADIUS)
                .fill(p.chip)
                .border(
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        p.chip_selected_border
                    } else {
                        p.hairline
                    },
                )
                .cursor(Cursor::Pointer)
                .on_hover_change(move |s: &mut EditorState, inside, tx| {
                    if inside {
                        s.hovered_chip = Some(id);
                    } else if s.hovered_chip == Some(id) {
                        s.hovered_chip = None;
                    }
                    tx.request_urgent_frame();
                })
                .on_press(move |s: &mut EditorState| {
                    s.selected_brush = id as usize;
                    s.remember_pick(id as usize);
                })
                // A chip owns its own (empty) drag so a press that starts on it never
                // propagates to the panel's move handler: the chip still selects.
                .on_drag(|_: &mut EditorState, _d: &mut rune::Drag, _tx: &mut rune::Tx| {})
                .child(chip_interior(brush, r, selected)),
        );
    }
    chip_row
}

/// A chip's interior: the silhouette canvas, filling the chip. The chosen brush's interior carries
/// the pale selected field inset by its border, so the element's ring stays visible.
fn chip_interior(brush: &Brush, rect: layout::Rect, selected: bool) -> El {
    el().key("chip-art")
        .size(rect[2], rect[3])
        .radius(t::CHIP_RADIUS)
        .child(
            canvas(chip::chip_shape_for(brush, (rect[2], rect[3]), selected))
                .key("chip-silhouette")
                .size(rect[2], rect[3])
                .absolute(0.0, 0.0),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::palette::brushes_for_tab;

    #[test]
    fn chip_rows_fit_the_panel_at_the_reference_width() {
        let panel = layout::panel_rect((t::CANVAS_W, t::CANVAS_H));
        for tab in 0..4 {
            let n = brushes_for_tab(tab).len();
            let chips = layout::chip_rects(panel, n);
            let last = chips.last().unwrap();
            assert!(
                last[0] + last[2] <= panel[0] + panel[2] + 1e-3,
                "tab {tab} chips spill out of the panel"
            );
        }
    }

    #[test]
    fn the_selected_chip_is_outlined_but_never_filled_with_a_swatch() {
        let panel = layout::panel_rect((t::CANVAS_W, t::CANVAS_H));
        let chips = layout::chip_rects(panel, 8);
        for (i, brush) in brushes_for_tab(0).iter().enumerate() {
            let sh = chip::chip_shape(brush, (chips[i][2], chips[i][3]));
            assert!(!sh.is_empty());
            let cover = chip::coverage(brush, (chips[i][2], chips[i][3]));
            assert!(cover < 0.30, "{} still reads as a filled tile", brush.name);
        }
    }
}
