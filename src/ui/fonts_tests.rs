//! The bundled body face must really resolve to Roboto, not to a fallback.

use super::theme as t;
use rune::{Family, TextStyle};

/// Mixed Latin body text: letters, digits, a space and punctuation.
const SAMPLE: &str = "Battle Draw 0123456789!";

fn width(style: TextStyle) -> f32 {
    rune::text::measure(SAMPLE, &[], style, None).0
}

#[test]
fn body_text_resolves_to_the_bundled_roboto_at_every_named_weight() {
    // The sans slot is a bundled face, so a machine without Switzer falls back to
    // Luckiest Guy instead of to a system font that could itself be Roboto.
    let _fonts = rune::text::with_fonts(t::FONTS, ("Luckiest Guy", "ui-monospace"));
    for weight in [400.0, 500.0, 600.0, 700.0] {
        let body = width(t::display(16.0, weight));
        let roboto = width(TextStyle::new(16.0, weight).family(Family::Named("Roboto")));
        let fallback = width(TextStyle::new(16.0, weight).family(Family::Named(
            "Switzer Variable, General Sans Variable, Inter",
        )));
        assert!(
            (body - roboto).abs() < 1e-3,
            "{weight}: body text measures {body}, Roboto {roboto}"
        );
        assert!(
            (body - fallback).abs() > 1.0,
            "{weight}: Roboto {body} and the Switzer fallback {fallback} measure alike, \
             so the bundled face is not in use"
        );
    }
}
