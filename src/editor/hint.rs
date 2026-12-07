//! The hint line under the top bar, in the reference's own words.
//!
//! `#hint` reads `Drag to draw · Right-drag to erase · Scroll to resize · Tab for more · Space to
//! pause · M to mute · C to clear` (`1ba73cf.js`), 12 pt `--muted`, centred, 46 pt from the top.
//! Nothing else goes in it: no undo hint (the reference has none) and no save hint.

use crate::ui::theme as t;
use rune::{El, text};

/// The reference's hint text, verbatim.
pub const HINT: &str = "Drag to draw \u{00B7} Right-drag to erase \u{00B7} Scroll to resize \u{00B7} Tab for more \u{00B7} Space to pause \u{00B7} M to mute \u{00B7} C to clear";

/// The hint line: one muted centred line at the reference's 46 pt offset.
pub fn hint_bar(viewport: (f32, f32)) -> El {
    let p = t::palette();
    text(HINT)
        .key("hint")
        .role("status")
        .label(HINT)
        .w(viewport.0)
        .h(t::HINT_H)
        .absolute(0.0, t::HINT_Y)
        .font(t::display(t::HINT_SIZE, 500.0))
        .color(p.ink_muted)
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
}
