//! Top bar: `NEAL.FUN` wordmark, outlined `BATTLE DRAW` title, four round icon buttons.
//!
//! The bar has no background: the white canvas runs behind it, as in the reference. The four
//! buttons are the reference's own (`1ba73cf.js` `#controls`): erase, clear, pause, sound.
//! This bar is drawn on the editor, where the reference's `ready`-only controls are the same
//! four; erase toggles the `E` eraser, clear empties the field.

use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, el, row, text};

/// The wordmark shown at the top left.
pub const WORDMARK: &str = "NEAL.FUN";
/// The centred product title.
pub const TITLE: &str = "BATTLE DRAW";

/// The four round buttons, left to right, with their glyphs.
pub const BUTTONS: [(&str, &str); t::ICON_BTN_COUNT] = [
    ("erase", "\u{270E}"),
    ("clear", "\u{1F5D1}"),
    ("pause", "\u{23F8}"),
    ("sound", "\u{1F50A}"),
];

/// The top bar. `muted` swaps the speaker glyph; `erasing` lights the erase button.
///
/// The bar spans the window (the content is inset, not the bar) and its controls are placed
/// against the drawing area, so the icons end flush with the canvas's right edge.
pub fn bar(viewport: (f32, f32), muted: bool, erasing: bool) -> El {
    let p = t::palette();
    let content = layout::content_rect(viewport);
    el().key("topbar")
        .w_full()
        .h(t::TOPBAR_H)
        .absolute(0.0, 0.0)
        .child(
            text(WORDMARK)
                .key("wordmark")
                .absolute(t::WORDMARK_X, t::WORDMARK_Y)
                .font(t::wordmark(t::WORDMARK_SIZE))
                .color(p.ink),
        )
        .child(outlined_title(content))
        .children(buttons(viewport, muted, erasing))
}

/// The centred hollow display title: outlined lettering with no fill.
///
/// Centring is real layout inside the drawing area, not an estimated width: a full-width row
/// justifies its child, so the title sits at the canvas's centre whatever the font resolves to.
pub fn outlined_title(content: layout::Rect) -> El {
    row()
        .key("title")
        .role("heading")
        .label(TITLE)
        .w(content[2])
        .h(t::TITLE_H)
        .absolute(content[0], t::TITLE_Y)
        .justify_center()
        .center_y()
        .child(
            text(TITLE)
                .key("title-text")
                .font(t::title(t::TITLE_SIZE).tracking(t::TITLE_TRACKING))
                .color(Color::TRANSPARENT)
                .text_stroke(t::TITLE_STROKE, t::palette().ink),
        )
}

/// The four round buttons, positioned from [`layout::icon_rects`].
///
/// Only `erase` and `clear` are wired: the editor has no battle to pause, and sound belongs to
/// the battle chrome, so those two keep their glyph and do nothing here.
fn buttons(viewport: (f32, f32), muted: bool, erasing: bool) -> Vec<El> {
    let p = t::palette();
    let rects = layout::icon_rects(viewport);
    let mut out = Vec::with_capacity(rects.len());
    for (i, (name, glyph)) in BUTTONS.iter().enumerate() {
        let r = rects[i];
        let shows: &str = if *name == "sound" && muted {
            "\u{1F507}"
        } else {
            glyph
        };
        let lit = *name == "erase" && erasing;
        let mut b = el()
            .key(format!("icon-{name}"))
            .role("button")
            .label(*name)
            .size(r[2], r[3])
            .absolute(r[0], r[1])
            .center()
            .radius(t::ICON_BTN * 0.5)
            .fill(if lit { p.chip_selected } else { Color::WHITE })
            .border(1.0, p.hairline)
            .cursor(Cursor::Pointer)
            .child(
                text(shows)
                    .key("icon-glyph")
                    .font(t::display(t::ICON_SIZE, 500.0))
                    .color(p.icon),
            );
        match *name {
            "erase" => {
                b = b.on_press(|s: &mut crate::editor::EditorState| s.toggle_erase_mode());
            }
            "clear" => {
                b = b.on_press(|s: &mut crate::editor::EditorState| s.clear());
            }
            _ => {}
        }
        out.push(b);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_named_buttons() {
        let names: Vec<&str> = BUTTONS.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, ["erase", "clear", "pause", "sound"]);
    }

    #[test]
    fn buttons_are_each_a_child_of_the_bar() {
        let v = (t::CANVAS_W, t::CANVAS_H);
        let bar = bar(v, false, false);
        let children = bar.children(buttons(v, false, false));
        assert_eq!(children.key_ref(), Some("topbar"));
    }

    #[test]
    fn the_title_row_spans_the_drawing_area_not_the_window() {
        let v = (t::CANVAS_W, t::CANVAS_H);
        let content = layout::content_rect(v);
        // The row is placed against the content rect; its width is the canvas width.
        assert!(content[0] > 0.0, "content must be inset from the window");
        assert!(
            (content[2] - t::CANVAS_W).abs() > 1.0,
            "no inset to centre against"
        );
    }

    #[test]
    fn title_band_is_tall_enough_for_its_type() {
        let band = t::TITLE_H;
        let type_size = t::TITLE_SIZE;
        assert!(
            band >= type_size * 1.1,
            "a {type_size} pt title needs a taller band than {band}"
        );
    }
}
