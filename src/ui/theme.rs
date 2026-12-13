//! Named constants for the battle-draw look. Every magic number lives here.
//!
//! Colours are declared as the sRGB hex the reference shows and converted to linear on first
//! use, because the renderer encodes linear to sRGB on output: a token typed as `0.07` paints
//! `#4b4b50`, not `#060606`.

use rune::{Color, Family};

mod palette;
pub use palette::*;

// Canvas / window
pub const CANVAS_W: f32 = 1280.0;
pub const CANVAS_H: f32 = 720.0;

// The reference frame and its drawing area, measured from the capture.
pub const REF_W: f32 = 1424.0;
pub const REF_H: f32 = 794.0;
pub const REF_CONTENT_W: f32 = 1238.0;
pub const REF_CONTENT_H: f32 = 764.0;
/// The drawing area's aspect, 1.6204 at the reference size.
pub const CONTENT_ASPECT: f32 = REF_CONTENT_W / REF_CONTENT_H;
/// Margins as fractions of the reference frame, so they scale with the window. Right and
/// bottom are derived from the stated content box: `1424 - 10 - 176 = 1238`, `794 - 10 - 20 = 764`.
pub const MARGIN_L_FRAC: f32 = 10.0 / REF_W;
pub const MARGIN_T_FRAC: f32 = 10.0 / REF_H;
pub const MARGIN_R_FRAC: f32 = 176.0 / REF_W;
pub const MARGIN_B_FRAC: f32 = 20.0 / REF_H;

// Type
pub const TITLE_SIZE: f32 = 24.0;
pub const TITLE_TRACKING: f32 = 3.0;
pub const TITLE_STROKE: f32 = 1.4;
pub const TAB_SIZE: f32 = 14.0;
pub const LABEL_SIZE: f32 = 13.0;
pub const BUTTON_SIZE: f32 = 13.0;

/// The hint line under the top bar: `#hint{font-size:12px;top:46px}` (`1ba73cf.js`).
pub const HINT_SIZE: f32 = 12.0;
pub const HINT_Y: f32 = 46.0;
pub const HINT_H: f32 = 18.0;

/// The result banner's winner text: `#result-text{font:56px/1 "Luckiest Guy";
/// -webkit-text-stroke:7px #1d1a22;text-shadow:0 5px 0 #1d1a22}` (`1ba73cf.js`).
pub const RESULT_TEXT_SIZE: f32 = 56.0;
pub const RESULT_TEXT_STROKE: f32 = 7.0;
/// The banner's hard drop shadow offset, `0 5px 0`.
pub const RESULT_TEXT_SHADOW_Y: f32 = 5.0;
/// The ink the reference strokes and shadows the banner with.
pub const RESULT_INK: &str = "#1d1a22";

/// The banner's stroke and shadow colour, `#1d1a22`.
pub fn result_ink() -> Color {
    rune::color::hex(RESULT_INK).unwrap_or(Color::BLACK)
}

/// The erase ring's red, `#brush.erasing{border-color:#d04a3a}` (`1ba73cf.js`).
pub fn erase_ring() -> Color {
    rune::color::hex(palette::hex::ERASE_RING).unwrap_or(palette().chip_selected_border)
}

/// Body faces, tried in order: the platform's own UI face (`System Font`, the name rune
/// resolves to the system UI face on every platform) leads, then the reference's fallbacks.
/// Roboto stays a fallback, never the lead; SF is reached by name, never bundled.
pub const DISPLAY: Family = Family::Named(
    "System Font, Segoe UI, Roboto, Ubuntu, Cantarell, Noto Sans, sans-serif, \"Segoe UI\"",
);

/// The display face: the reference's headings are **Luckiest Guy** (`.big-button`,
/// `#result-text`, `.report-title`), bundled under `assets/fonts/`. The body stays on the
/// grotesque, so this list only leads with Luckiest Guy and falls back to it.
pub const TITLE_FACE: Family =
    Family::Named("Luckiest Guy, Switzer Variable, General Sans Variable, Inter");

/// The bundled faces' bytes, registered at startup (`main.rs` `AppSpec::fonts`).
pub const TITLE_FONT: &[u8] = include_bytes!("../../assets/fonts/LuckiestGuy-Regular.ttf");

/// Roboto's Regular, Medium and Bold cuts, Apache-2.0 (`assets/fonts/Roboto-LICENSE.txt`).
/// The classic family has no 600 cut, so a SemiBold request resolves to the nearest face.
pub const BODY_FONT_REGULAR: &[u8] = include_bytes!("../../assets/fonts/Roboto-Regular.ttf");
pub const BODY_FONT_MEDIUM: &[u8] = include_bytes!("../../assets/fonts/Roboto-Medium.ttf");
pub const BODY_FONT_BOLD: &[u8] = include_bytes!("../../assets/fonts/Roboto-Bold.ttf");

/// Every bundled face, in registration order.
pub const FONTS: &[&[u8]] = &[
    TITLE_FONT,
    BODY_FONT_REGULAR,
    BODY_FONT_MEDIUM,
    BODY_FONT_BOLD,
];

// Top bar
pub const TOPBAR_H: f32 = 56.0;
pub const TITLE_Y: f32 = 14.0;
pub const TITLE_H: f32 = 34.0;
pub const ICON_BTN: f32 = 36.0;
pub const ICON_BTN_GAP: f32 = 8.0;
pub const ICON_BTN_COUNT: usize = 4;
pub const ICON_BTN_Y: f32 = 10.0;
pub const ICON_SIZE: f32 = 16.0;
/// The last icon button is flush with the drawing area's right edge.
pub const ICON_INSET: f32 = 0.0;

// Palette panel: 406 x 83, bottom flush to the drawing area.
pub const PANEL_W: f32 = 406.0;
pub const PANEL_PAD_X: f32 = 7.0;
pub const PANEL_PAD_Y: f32 = 8.0;
pub const PANEL_RADIUS: f32 = 14.0;
pub const PANEL_BOTTOM: f32 = 0.0;
pub const TAB_H: f32 = 20.0;
pub const TAB_GAP: f32 = 9.0;
pub const TAB_PAD_X: f32 = 7.0;
pub const TAB_GAP_X: f32 = 7.0;
pub const TAB_CHAR_W: f32 = 7.4;
pub const CHIP_W: f32 = 42.0;
pub const CHIP_H: f32 = 38.0;
/// 8 pt of gap on a 42 pt tile: a 50 pt pitch.
pub const CHIP_GAP: f32 = 8.0;
pub const CHIP_RADIUS: f32 = 9.0;
/// The silhouette inside a chip, inset from the tile. 4 pt lands the drawn ink at the
/// reference's ~16% coverage; see `ui::chip::coverage`.
pub const CHIP_INSET: f32 = 4.0;
/// The undo/redo pair in the palette header: two round buttons on the tab row's centre line,
/// at its right end, inside the panel's existing padding so the panel rect never grows.
pub const HISTORY_BTN_SIZE: f32 = 24.0;
pub const HISTORY_BTN_GAP: f32 = 4.0;
/// The undo/redo glyph's view box.
pub const HISTORY_ICON_SIZE: f32 = 16.0;

/// Panel height is derived, never typed twice: padding, tab row, gap, chips.
pub const PANEL_H: f32 = PANEL_PAD_Y * 2.0 + TAB_H + TAB_GAP + CHIP_H;

// Bottom pills
pub const PILL_H: f32 = 36.0;
pub const PILL_PAD_X: f32 = 12.0;
pub const PILL_GAP: f32 = 8.0;
pub const PILL_RADIUS: f32 = 18.0;
pub const UNIT_PILL_MIN_W: f32 = 120.0;
pub const TOGGLE_W: f32 = 121.0;
pub const TOGGLE_H: f32 = 28.0;
pub const TOGGLE_TRACK_W: f32 = 34.0;
pub const TOGGLE_TRACK_H: f32 = 18.0;
pub const TOGGLE_KNOB: f32 = 14.0;

// Brush
pub const DEFAULT_BRUSH_SIZE: f32 = 14.0;
pub const MIN_BRUSH_SIZE: f32 = 4.0;
pub const MAX_BRUSH_SIZE: f32 = 160.0;
/// Walls paint and show at this fraction of the brush size.
pub const WALL_BRUSH_FACTOR: f32 = 0.75;

// Start / result buttons
pub const START_BTN_H: f32 = 44.0;

// Result screen / chart
pub const TEAM_RED: (f32, f32, f32) = (0.97, 0.27, 0.27);
pub const TEAM_BLUE: (f32, f32, f32) = (0.27, 0.50, 0.97);
pub const CHART_AXIS: (f32, f32, f32) = (0.40, 0.42, 0.50);
pub const CHART_BG: (f32, f32, f32) = (0.10, 0.11, 0.15);

/// Display type in the reference's grotesque, at `size`/`weight`.
pub fn display(size: f32, weight: f32) -> rune::TextStyle {
    rune::TextStyle::new(size, weight).family(DISPLAY)
}

/// A heading in the reference's Luckiest Guy, at `size`.
pub fn title(size: f32) -> rune::TextStyle {
    rune::TextStyle::new(size, 400.0).family(TITLE_FACE)
}

pub fn color(rgb: (f32, f32, f32)) -> Color {
    Color {
        r: rgb.0,
        g: rgb.1,
        b: rgb.2,
        a: 1.0,
    }
}

pub fn color_a(rgb: (f32, f32, f32), a: f32) -> Color {
    Color {
        r: rgb.0,
        g: rgb.1,
        b: rgb.2,
        a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_height_is_the_reference_83() {
        assert!((PANEL_H - 83.0).abs() < 1e-6, "PANEL_H is {PANEL_H}");
    }

    #[test]
    fn eight_chips_at_the_reference_pitch_fit_the_panel() {
        let row = 8.0 * CHIP_W + 7.0 * CHIP_GAP;
        assert!((row - 392.0).abs() < 1e-6, "chip row is {row}");
        assert!((row + 2.0 * PANEL_PAD_X - PANEL_W).abs() < 1e-6);
        assert!((CHIP_W + CHIP_GAP - 50.0).abs() < 1e-6, "pitch must be 50");
    }

    #[test]
    fn the_content_margins_reproduce_the_reference_box() {
        let w = REF_W * (1.0 - MARGIN_L_FRAC - MARGIN_R_FRAC);
        let h = REF_H * (1.0 - MARGIN_T_FRAC - MARGIN_B_FRAC);
        assert!((w - REF_CONTENT_W).abs() < 1e-3, "content width {w}");
        assert!((h - REF_CONTENT_H).abs() < 1e-3, "content height {h}");
        assert!((CONTENT_ASPECT - 1.6204).abs() < 1e-3);
    }

    #[test]
    fn tokens_are_there_for_the_chrome_to_read() {
        // A non-empty palette, and the greys in order.
        let p = palette();
        assert!(p.ink.r < p.ink_muted.r);
        assert!(p.ink_muted.r < p.hairline.r);
    }

    #[test]
    fn the_title_face_leads_with_the_bundled_luckiest_guy() {
        let Family::Named(list) = TITLE_FACE else {
            panic!("the title face must be a named list");
        };
        assert!(list.starts_with("Luckiest Guy"), "title list is {list}");
        assert!(
            list.contains("Inter"),
            "the body fallback must stay reachable: {list}"
        );
        assert!(!TITLE_FONT.is_empty(), "the bundled face has no bytes");
    }

    #[test]
    fn body_text_stays_on_the_grotesque() {
        // `display` must not reach for Luckiest Guy: the reference's UI is system/Roboto.
        let Family::Named(list) = DISPLAY else {
            panic!("the display face must be a named list");
        };
        assert!(!list.contains("Luckiest Guy"), "body picked the title face");
    }

    #[test]
    fn the_result_banner_is_56_with_a_7_stroke() {
        assert!((RESULT_TEXT_SIZE - 56.0).abs() < 1e-6);
        assert!((RESULT_TEXT_STROKE - 7.0).abs() < 1e-6);
        assert!((RESULT_TEXT_SHADOW_Y - 5.0).abs() < 1e-6);
        assert_eq!(result_ink().hex(), "#1d1a22ff");
    }
}
