//! Tokens for the result screen, exact to the reference's report card.
//!
//! Every hex is the reference's own: `.report-card`, `.report-title`, `.report-sub`,
//! `.report-panel`, `.report-plot` and `#result-text` in `docs/research/assets/1ba73cf.js`. They
//! are declared as sRGB hex and converted to linear, because the renderer encodes linear to
//! sRGB on output: a token typed as a raw float paints a different byte.

use crate::ui::theme;
use rune::Color;

fn lin(hex: &str) -> Color {
    rune::color::hex(hex).unwrap_or(Color::BLACK)
}

/// The card's headings: `.report-title` is Luckiest Guy, so the title face.
pub fn title(size: f32) -> rune::TextStyle {
    theme::title(size)
}

/// The card's body: `.report-card` and its labels are the system grotesque.
pub fn display(size: f32, weight: f32) -> rune::TextStyle {
    theme::display(size, weight)
}

// The card: `max-width:580px; border-radius:16px; padding:20px 22px 22px`.
pub const CARD_W: f32 = 580.0;
pub const CARD_RADIUS: f32 = 16.0;
pub const CARD_PAD_X: f32 = 22.0;
pub const CARD_PAD_T: f32 = 20.0;
pub const CARD_PAD_B: f32 = 22.0;
/// `.report{padding:16px}`: the page inset around the card, and the space the
/// action row keeps from the window's bottom edge.
pub const PAGE_PAD: f32 = 16.0;
/// `#result{gap:14px}` trimmed to 10: between the banner, the card and the actions,
/// and the 4 each gap gives back keeps the card's last tile inside it at 1280x720.
pub const RESULT_GAP: f32 = 10.0;
/// `.report-panel{padding:14px 16px;border-radius:10px}`.
pub const PANEL_PAD_X: f32 = 16.0;
pub const PANEL_PAD_Y: f32 = 14.0;
pub const PANEL_RADIUS: f32 = 10.0;
/// The plot's cap when the card must fit a 720 page: the reference's wide plot is
/// 180 and its narrow one 160, and the plot is the tallest flexible row, so it
/// gives up the extra first.
pub const CHART_MAX_H: f32 = 160.0;
/// `.report-highlight`'s own vertical padding: `.report-panel` is 14, and the tile
/// row is the card's last, so its padding is the next thing to give after the plot.
pub const TILE_PAD_Y: f32 = 10.0;
/// `.report-head{gap:12px}` and `.report-teams{gap:10px}`.
pub const HEAD_GAP: f32 = 12.0;
pub const TEAMS_GAP: f32 = 10.0;
/// `.report-close` is a 34 pt circle.
pub const CLOSE_BTN: f32 = 34.0;

// Type: `.report-title{font:34px/1.05}`, `.report-sub{14px}`, `.report-card{13px}`,
// `.report-*-label/title/name{11px;700}`, `.report-badge{10px;700}`, `.tick{11px}`,
// `.end-label{12px;700}`.
pub const TITLE_SIZE: f32 = 34.0;
pub const TITLE_STROKE: f32 = 5.0;
pub const TITLE_SHADOW_Y: f32 = 3.0;
pub const SUB_SIZE: f32 = 14.0;
pub const BODY_SIZE: f32 = 13.0;
pub const SECTION_SIZE: f32 = 11.0;
pub const BADGE_SIZE: f32 = 10.0;
pub const TICK_SIZE: f32 = 11.0;
pub const END_LABEL_SIZE: f32 = 12.0;
/// `.report-units{gap:4px}` and `.report-highlights{gap:10px}`, the latter trimmed
/// to 8 for the same 720 fit (it is also the chart panel's head-to-plot gap).
pub const UNITS_GAP: f32 = 4.0;
pub const HIGHLIGHTS_GAP: f32 = 8.0;

// Colours, by role.
pub fn ink() -> Color {
    lin("#2b2b2b") // `--ink`
}

pub fn ink_2() -> Color {
    lin("#4a4a4a") // `--report-text-2`, the sub line
}

pub fn ink_3() -> Color {
    lin("#666666") // `--report-text-3`, ticks and counts
}

pub fn line() -> Color {
    lin("#e7e7e7") // `--line`, panel borders
}

pub fn axis() -> Color {
    lin("#d5d5d5") // `.report-plot .axis`
}

pub fn grid() -> Color {
    lin("#f0f0f0") // `.report-plot .grid`
}

pub fn cross() -> Color {
    lin("#bdbdbd") // `.report-plot .cross`
}

pub fn card() -> Color {
    lin("#ffffff") // `.report-card` background
}

/// The page behind the card: the game's own white canvas, sampled `#ffffff` from
/// `docs/research/screens/05-battle-drawing.png`. `.report` only tints it
/// (`rgba(20,18,24,.45)`), so the card sits on the light surface, never on black.
pub fn page() -> Color {
    theme::palette().canvas
}

/// `.report{background:rgba(20,18,24,.45)}` (`1b` module 2201): the full-viewport scrim
/// between the last battle frame and the card. Declared in sRGB like every token here.
pub fn scrim() -> Color {
    Color {
        a: 0.45,
        ..lin("#141218")
    }
}

pub fn red() -> Color {
    lin("#f74444") // `TEAM_COLORS[0]`, `.report-title.left`
}

pub fn blue() -> Color {
    lin("#4580f7") // `TEAM_COLORS[1]`, `.report-title.right`
}

pub fn banner_ink() -> Color {
    lin("#1d1a22") // the banner's stroke and shadow
}

pub fn banner_text() -> Color {
    lin("#ffffff") // `#result-text{color:#fff}`, and its draw case
}

pub fn card_shadow() -> Color {
    Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.25, // `0 12px 40px rgba(0,0,0,.25)`
    }
}

pub fn panel_shadow() -> Color {
    Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.04, // `0 2px 10px rgba(0,0,0,.04)`
    }
}

pub fn tip_shadow() -> Color {
    Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.1, // `.report-tip` `0 4px 14px rgba(0,0,0,.1)`
    }
}

/// The team colour the reference's `TEAM_COLORS` picks for a side.
pub fn team(team: usize) -> Color {
    if team == 0 { red() } else { blue() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_tokens_paint_the_reference_bytes() {
        for (token, want) in [
            (ink(), "#2b2b2bff"),
            (ink_2(), "#4a4a4aff"),
            (ink_3(), "#666666ff"),
            (line(), "#e7e7e7ff"),
            (axis(), "#d5d5d5ff"),
            (grid(), "#f0f0f0ff"),
            (cross(), "#bdbdbdff"),
            (card(), "#ffffffff"),
            (red(), "#f74444ff"),
            (blue(), "#4580f7ff"),
            (banner_ink(), "#1d1a22ff"),
        ] {
            assert_eq!(token.hex(), want, "declared {want}");
        }
    }

    #[test]
    fn the_white_banner_text_is_opaque_white() {
        assert_eq!(banner_text().hex(), "#ffffffff");
        assert!((CARD_PAD_X - 22.0).abs() < 1e-6);
        assert!((CARD_W - 580.0).abs() < 1e-6);
    }
}
