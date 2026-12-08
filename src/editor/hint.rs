//! The hint line under the top bar, in the reference's own words.
//!
//! `#hint` reads `Drag to draw · Right-drag to erase · Scroll to resize · Tab for more · Space to
//! pause · M to mute · C to clear` (`1ba73cf.js`), 12 pt `--muted`, centred, 46 pt from the top.
//! Nothing else goes in it: no undo hint (the reference has none) and no save hint.

use crate::ui::layout;
use crate::ui::theme as t;
use rune::{El, row, text};

/// The reference's hint text, verbatim.
pub const HINT: &str = "Drag to draw \u{00B7} Right-drag to erase \u{00B7} Scroll to resize \u{00B7} Tab for more \u{00B7} Space to pause \u{00B7} M to mute \u{00B7} C to clear";

/// The hint line: one muted centred line at the reference's 46 pt offset.
///
/// It is centred on the canvas (the drawing area), not left at the window's edge: a full-width
/// row justifies its text child, so the text sits at the canvas's centre whatever the font
/// resolves its width to. The text keeps its own key, so a dump reads the line itself.
pub fn hint_bar(viewport: (f32, f32)) -> El {
    let p = t::palette();
    let content = layout::content_rect(viewport);
    row()
        .key("hint-bar")
        .w(content[2])
        .h(t::HINT_H)
        .absolute(content[0], t::HINT_Y)
        .justify_center()
        .child(
            text(HINT)
                .key("hint")
                .role("status")
                .label(HINT)
                .h(t::HINT_H)
                .font(t::display(t::HINT_SIZE, 500.0))
                .color(p.ink_muted),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hint_names_exactly_the_reference_keys() {
        for want in [
            "Drag to draw",
            "Right-drag to erase",
            "Scroll to resize",
            "Tab for more",
            "Space to pause",
            "M to mute",
            "C to clear",
        ] {
            assert!(HINT.contains(want), "hint is missing {want:?}: {HINT}");
        }
        assert_eq!(HINT.matches('\u{00B7}').count(), 6, "seven parts, six dots");
    }

    #[test]
    fn the_hint_carries_nothing_the_reference_lacks() {
        for gone in ["Undo", "Save", "erase mode", "Erase (E)", "brush"] {
            assert!(!HINT.contains(gone), "hint invented {gone:?}: {HINT}");
        }
    }

    #[test]
    fn the_drawn_hint_is_centred_on_the_canvas() {
        let size = (t::CANVAS_W, t::CANVAS_H);
        let rows = crate::ui::dump::dump(crate::app::AppState::new(), size);
        let hint = crate::ui::dump::row_with_key(&rows, "hint").expect("no hint line drawn");
        let [x, y, w, _] = crate::ui::dump::rect_of(hint);
        let canvas = crate::ui::layout::content_rect(size);
        let centre = canvas[0] + canvas[2] * 0.5;
        assert!(
            (x + w * 0.5 - centre).abs() <= 1.0,
            "hint centre {} is not the canvas centre {centre}",
            x + w * 0.5
        );
        assert!(
            (y - t::HINT_Y).abs() <= 1.0,
            "hint sits at {y}, not at its own y"
        );
    }
}
