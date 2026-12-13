//! Palette hover tooltip: the hovered chip's name, plus the digit that selects its slot.

use crate::types::Brush;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, El, el, row, text};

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
    let line = p.hairline;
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
    Some(tooltip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::palette::brushes_for_tab;

    #[test]
    fn hovering_a_chip_shows_its_name_and_digit() {
        use crate::app::AppState;
        use crate::ui::layout;
        use crate::ui::theme as t;
        use rune::{Env, Pick, Runtime};
        let size = (t::CANVAS_W, t::CANVAS_H);
        let mut rt = Runtime::new(AppState::headless(), crate::app::view, size, Env::default());
        rt.frame(0.0);
        let panel = layout::panel_rect(size);
        let chips = layout::chip_rects(panel, brushes_for_tab(0).len());
        let (x, y) = (
            chips[0][0] + chips[0][2] * 0.5,
            chips[0][1] + chips[0][3] * 0.5,
        );
        rt.pointer_move(x, y);
        for _ in 0..5 {
            rt.frame(1.0 / 60.0);
        }
        let els = rt.elements();
        assert!(
            els.iter().any(|e| e.key.as_deref() == Some("tool-tip")),
            "no tooltip"
        );
        assert!(
            els.iter().any(|e| e.text.as_deref() == Some("Soldier")),
            "name missing"
        );
        assert!(
            els.iter()
                .any(|e| e.text.as_deref().map(|s| s.contains('1')).unwrap_or(false)),
            "digit missing"
        );
        // tooltip takes no pointer
        let tip = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tool-tip"))
            .unwrap();
        let (cx, cy) = (
            tip.rect[0] + tip.rect[2] * 0.5,
            tip.rect[1] + tip.rect[3] * 0.5,
        );
        let hit = rt.element_at_with(cx, cy, Pick::new().interactive(true));
        assert!(
            hit.is_none() || hit.unwrap().key().map(|k| k != "tool-tip").unwrap_or(true),
            "tooltip takes pointer"
        );
    }

    #[test]
    fn leaving_a_chip_hides_its_tooltip() {
        use crate::app::AppState;
        use crate::ui::layout;
        use crate::ui::theme as t;
        use rune::{Env, Runtime};
        let size = (t::CANVAS_W, t::CANVAS_H);
        let mut rt = Runtime::new(AppState::headless(), crate::app::view, size, Env::default());
        rt.frame(0.0);
        let panel = layout::panel_rect(size);
        let chips = layout::chip_rects(panel, brushes_for_tab(0).len());
        let (x, y) = (
            chips[0][0] + chips[0][2] * 0.5,
            chips[0][1] + chips[0][3] * 0.5,
        );
        rt.pointer_move(x, y);
        for _ in 0..5 {
            rt.frame(1.0 / 60.0);
        }
        // move away
        rt.pointer_move(1000.0, 10.0);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        let els = rt.elements();
        assert!(
            !els.iter()
                .any(|e| e.key.as_deref() == Some("tool-tip") && !e.exiting),
            "tooltip stayed"
        );
    }
}
