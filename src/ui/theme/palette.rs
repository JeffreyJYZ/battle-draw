//! The palette: every colour token, declared as sRGB hex and held linear for the renderer.
//!
//! The renderer encodes linear to sRGB on output, so a token typed as `0.07` paints `#4b4b50`.
//! Declaring the reference's hex and converting on load is what makes the painted bytes match.

use rune::Color;
use std::sync::LazyLock;

/// Every colour the editor surfaces use, by role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub canvas: Color,
    pub ink: Color,
    pub ink_muted: Color,
    pub tab_active: Color,
    pub hairline: Color,
    /// The tool-tip's 1 px border, kept separate from the general hairline so the
    /// tooltip can follow the reference's `--line` without repainting every panel.
    pub tooltip_border: Color,
    pub panel: Color,
    pub panel_shadow: Color,
    pub chip: Color,
    pub chip_selected: Color,
    pub chip_selected_border: Color,
    pub track_off: Color,
    pub track_on: Color,
    pub knob: Color,
    pub icon: Color,
}

/// The sRGB hex the reference shows for each role. This is the declaration; [`Palette`] holds
/// the linear values the renderer wants.
pub mod hex {
    pub const CANVAS: &str = "#ffffff";
    /// The `NEAL.FUN` wordmark, sampled from the capture.
    pub const INK: &str = "#060606";
    /// The active tab's label.
    pub const TAB_ACTIVE: &str = "#2f2f2f";
    pub const INK_MUTED: &str = "#8c8c8c";
    pub const HAIRLINE: &str = "#dddddd";
    /// `.tool-tip{border:1px solid var(--line)}` and its arrow, `--line:#e7e7e7` (`1ba73cf.js`).
    pub const TOOLTIP_BORDER: &str = "#e7e7e7";
    /// Dark counterpart: the reference declares only the light line, so this is a
    /// lighter-than-hairline grey chosen to stay visible on the `#292c33` dark panel.
    pub const TOOLTIP_BORDER_DARK: &str = "#4a4f57";
    pub const PANEL: &str = "#ffffff";
    /// The chip tile: white, as the reference's own chip interiors sample.
    pub const CHIP: &str = "#ffffff";
    pub const CHIP_SELECTED: &str = "#e6f0ff";
    pub const CHIP_SELECTED_BORDER: &str = "#3378f5";
    /// The erase ring's red, `#brush.erasing{border-color:#d04a3a}` (`1ba73cf.js`).
    pub const ERASE_RING: &str = "#d04a3a";
    pub const TRACK_OFF: &str = "#d1d3d5";
    pub const TRACK_ON: &str = "#3378f5";
    pub const KNOB: &str = "#ffffff";
    pub const ICON: &str = "#3f4247";
}

/// sRGB hex to the linear [`Color`] the renderer expects, panicking on a malformed token.
fn lin(s: &str) -> Color {
    rune::color::hex(s)
        .unwrap_or_else(|| panic!("palette token {s} is not #rgb, #rrggbb or #rrggbbaa"))
}

fn shadow(a: f32) -> Color {
    Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a,
    }
}

/// The reference appearance: white drawing area, `#060606` ink.
pub static LIGHT: LazyLock<Palette> = LazyLock::new(|| Palette {
    canvas: lin(hex::CANVAS),
    ink: lin(hex::INK),
    ink_muted: lin(hex::INK_MUTED),
    tab_active: lin(hex::TAB_ACTIVE),
    hairline: lin(hex::HAIRLINE),
    tooltip_border: lin(hex::TOOLTIP_BORDER),
    panel: lin(hex::PANEL),
    panel_shadow: shadow(0.14),
    chip: lin(hex::CHIP),
    chip_selected: lin(hex::CHIP_SELECTED),
    chip_selected_border: lin(hex::CHIP_SELECTED_BORDER),
    track_off: lin(hex::TRACK_OFF),
    track_on: lin(hex::TRACK_ON),
    knob: lin(hex::KNOB),
    icon: lin(hex::ICON),
});

/// A dark variant, kept so the theme is a value rather than a rewrite.
pub static DARK: LazyLock<Palette> = LazyLock::new(|| Palette {
    canvas: lin("#1a1c21"),
    ink: lin("#f2f2f5"),
    ink_muted: lin("#9e9fa6"),
    tab_active: lin("#d6d7dc"),
    hairline: lin("#2f3238"),
    tooltip_border: lin(hex::TOOLTIP_BORDER_DARK),
    panel: lin("#292c33"),
    panel_shadow: shadow(0.45),
    chip: lin("#3d414a"),
    chip_selected: lin("#264170"),
    chip_selected_border: lin("#73a6ff"),
    track_off: lin("#525660"),
    track_on: lin("#5996ff"),
    knob: lin("#ffffff"),
    icon: lin("#e0e1e8"),
});

/// The appearance in use. One call site to change for a dark build.
pub fn palette() -> &'static Palette {
    &LIGHT
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::color::srgb_encode;

    /// The rendered byte for a linear channel, the way the renderer writes it.
    fn byte(lin: f32) -> u8 {
        (srgb_encode(lin) * 255.0).round() as u8
    }

    fn assert_paints(token: Color, want: &str) {
        assert_eq!(
            token.hex(),
            format!("{want}ff"),
            "declared {want} but paints {}",
            token.hex()
        );
    }

    #[test]
    fn ink_paints_the_reference_byte() {
        assert_paints(palette().ink, hex::INK);
        assert_eq!(byte(palette().ink.r), 0x06);
    }

    #[test]
    fn the_active_tab_paints_the_reference_byte() {
        assert_paints(palette().tab_active, hex::TAB_ACTIVE);
        assert_eq!(byte(palette().tab_active.r), 0x2f);
    }

    #[test]
    fn every_light_token_paints_its_declared_hex() {
        let p = palette();
        for (token, want) in [
            (p.canvas, hex::CANVAS),
            (p.ink, hex::INK),
            (p.ink_muted, hex::INK_MUTED),
            (p.tab_active, hex::TAB_ACTIVE),
            (p.hairline, hex::HAIRLINE),
            (p.tooltip_border, hex::TOOLTIP_BORDER),
            (p.panel, hex::PANEL),
            (p.chip, hex::CHIP),
            (p.chip_selected, hex::CHIP_SELECTED),
            (p.chip_selected_border, hex::CHIP_SELECTED_BORDER),
            (p.track_off, hex::TRACK_OFF),
            (p.track_on, hex::TRACK_ON),
            (p.knob, hex::KNOB),
            (p.icon, hex::ICON),
        ] {
            assert_paints(token, want);
        }
    }

    #[test]
    fn tooltip_border_paints_the_references_line_in_both_themes() {
        assert_eq!(hex::TOOLTIP_BORDER, "#e7e7e7");
        assert_paints(palette().tooltip_border, hex::TOOLTIP_BORDER);
        assert_paints(DARK.tooltip_border, hex::TOOLTIP_BORDER_DARK);
        let luma = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        assert!(luma(DARK.tooltip_border) > luma(DARK.hairline));
    }

    #[test]
    fn the_old_linear_token_painted_five_times_too_light() {
        // Proves the defect the tokens now avoid: 0.07 linear paints 0x4b, not 0x06.
        let was = Color {
            r: 0.07,
            g: 0.07,
            b: 0.08,
            a: 1.0,
        };
        assert_eq!(byte(was.r), 0x4b);
        assert!(byte(was.r) > 5 * byte(palette().ink.r).max(1));
    }

    #[test]
    fn dark_still_reads_as_light_on_dark() {
        let luma = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let d = &DARK;
        assert!(luma(d.ink) > luma(d.canvas) + 0.5);
        assert_eq!(rune::color::hex("#060606").unwrap(), LIGHT.ink);
    }
}
