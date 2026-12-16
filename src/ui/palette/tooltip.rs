//! Palette hover tooltip: the hovered chip's name, plus the digit that selects its slot.

use crate::types::Brush;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, El, el, row, text};
use std::f32::consts::FRAC_PI_4;

/// The tooltip for the hovered brush, lifted above its chip, or nothing when no chip is hovered.
pub(super) fn tooltip(
    rect: layout::Rect,
    brushes: &[&Brush],
    chips: &[layout::Rect],
    hovered_brush: Option<u32>,
) -> Option<El> {
    let hb = hovered_brush?;
    let idx = brushes.iter().position(|b| b.id.0 == hb)?;
    let r = chips[idx];
    let digit = if idx + 1 <= 9 {
        Some((idx + 1).to_string())
    } else {
        None
    };
    let name = brushes[idx].name;
    let tooltip_h = 24.0;
    let chip_cx = r[0] + r[2] * 0.5;
    let chip_top = r[1];
    let p = t::palette();
    let muted = p.ink_muted;
    let ink = p.ink;
    // The reference's tool-tip border is `--line:#e7e7e7`, not the panel hairline.
    let line = p.tooltip_border;
    let shadow = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.08,
    };
    // Wrapper centres the tooltip on the chip's centre and lifts it 7 above the chip top.
    let mut tooltip = el()
        .key("tool-tip")
        .role("tooltip")
        .size(t::PANEL_W, tooltip_h)
        .absolute(
            chip_cx - rect[0] - t::PANEL_W * 0.5,
            chip_top - rect[1] - 7.0 - tooltip_h,
        )
        .items_center()
        .justify_center();
    let mut inner = el()
        .key("tool-tip-body")
        .h(tooltip_h)
        .radius(8.0)
        .fill(Color::WHITE)
        .border(1.0, line)
        .shadow(2.0, 8.0, shadow)
        .py(4.0)
        .px(9.0)
        .items_center()
        .justify_center();
    let mut row_el = row().items_center();
    row_el = row_el.child(text(name).font(t::display(13.0, 600.0)).color(ink));
    if let Some(d) = digit {
        row_el = row_el.child(
            text(format!("{d}"))
                .font(t::display(12.0, 500.0))
                .color(muted)
                .ml(6.0),
        );
    }
    inner = inner.child(row_el);
    tooltip = tooltip.child(inner);
    // `.tool-tip:after`: an 8x8 white square, bottom:-5px, centred on the tip,
    // turned 45 degrees with a 1 px line on its two lower-right sides. Rotating a
    // square about its centre gives the diamond; the two borders become its lower edges.
    let arrow = el()
        .key("tool-tip-arrow")
        .size(8.0, 8.0)
        .absolute(t::PANEL_W * 0.5 - 4.0, tooltip_h - 3.0)
        .fill(Color::WHITE)
        .border_sides([0.0, 1.0, 1.0, 0.0], line)
        .rotate(FRAC_PI_4);
    tooltip = tooltip.child(arrow);
    Some(tooltip)
}

#[cfg(test)]
#[path = "tooltip_tests.rs"]
mod tests;
