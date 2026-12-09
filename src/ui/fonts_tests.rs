//! Body text resolves through the platform UI face; display strings stay Luckiest Guy.

use super::theme as t;
use rune::{Family, TextStyle};

/// Mixed Latin body text: letters, digits, a space and punctuation.
const SAMPLE: &str = "Battle Draw 0123456789!";

fn width(style: TextStyle) -> f32 {
    rune::text::measure(SAMPLE, &[], style, None).0
}

#[test]
fn body_text_leads_with_the_system_font_face() {
    let Family::Named(list) = t::DISPLAY else {
        panic!("the display face must be a named list");
    };
    assert!(list.starts_with("System Font"), "body list is {list}");
}

#[test]
#[cfg(target_os = "macos")]
fn body_text_resolves_to_the_system_face_not_a_fallback() {
    // `System Font` is the name rune resolves to the platform UI face. The comma list must
    // resolve to the same face, otherwise the fallback list swallowed the lead.
    //
    // macOS only: the assertion is about the face this app ships on. A CI host without the
    // platform UI font resolves both names to the same fallback, which proves nothing either
    // way, so the widths are not compared there.
    let _fonts = rune::text::with_fonts(t::FONTS, ("Luckiest Guy", "ui-monospace"));
    let system = width(TextStyle::new(16.0, 400.0).family(Family::Named("System Font")));
    let list = width(t::display(16.0, 400.0));
    let junk = width(TextStyle::new(16.0, 400.0).family(Family::Named("No Such Family Xyz 42")));
    let roboto = width(TextStyle::new(16.0, 400.0).family(Family::Named("Roboto")));
    // The system face and the list must agree.
    assert!(
        (system - list).abs() < 1e-3,
        "list ({list}) does not resolve to System Font ({system})"
    );
    // The list must NOT be the junk fallback: otherwise nothing resolves.
    assert!(
        (list - junk).abs() > 1e-3,
        "list ({list}) matches the junk fallback ({junk}): no face resolves"
    );
    // And it must differ from the old Roboto lead.
    assert!(
        (list - roboto).abs() > 1e-3,
        "body still measures the old Roboto width: {list}"
    );
}

#[test]
fn display_strings_are_metrically_unchanged() {
    let _fonts = rune::text::with_fonts(t::FONTS, ("Luckiest Guy", "ui-monospace"));
    let w28 = width(t::title(28.0));
    let w24 = width(t::title(24.0));
    let rb = width(TextStyle::new(56.0, 400.0).family(t::TITLE_FACE));
    println!("TITLE_WIDTH_28 = {}", w28);
    println!("TITLE_WIDTH_24 = {}", w24);
    println!("RESULT_BANNER_WIDTH = {}", rb);
    assert!((w28 - 334.60938).abs() < 1e-2, "title 28 changed: {w28}");
    assert!((w24 - 286.8125).abs() < 1e-2, "title 24 changed: {w24}");
    assert!((rb - 669.21875).abs() < 1e-2, "banner changed: {rb}");
}
