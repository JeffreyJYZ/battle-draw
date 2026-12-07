//! Editor chrome layout maths, independent of the renderer so it can be tested headless.
//!
//! Every rect is `[x, y, w, h]` in window points. The chrome positions against the drawing
//! area, not the window: that is what makes the aspect match the reference.

use crate::ui::theme as t;

/// One rect as `[x, y, w, h]`.
pub type Rect = [f32; 4];

/// The drawing area: the window inset by the reference margins, at the reference aspect.
///
/// The margins are the outer bound; the box that fits inside them at [`CONTENT_ASPECT`] is the
/// drawing area, centred so the leftover splits evenly. At 1424×794 that is exactly the
/// reference's 1238×764.
pub fn content_rect(viewport: (f32, f32)) -> Rect {
    let (w, h) = viewport;
    let l = t::MARGIN_L_FRAC * w;
    let top = t::MARGIN_T_FRAC * h;
    let r = t::MARGIN_R_FRAC * w;
    let b = t::MARGIN_B_FRAC * h;
    let avail_w = (w - l - r).max(1.0);
    let avail_h = (h - top - b).max(1.0);
    // Aspect-fit inside the available box, then centre the remainder.
    let (cw, ch) = if avail_w / avail_h > t::CONTENT_ASPECT {
        (avail_h * t::CONTENT_ASPECT, avail_h)
    } else {
        (avail_w, avail_w / t::CONTENT_ASPECT)
    };
    [l + (avail_w - cw) * 0.5, top + (avail_h - ch) * 0.5, cw, ch]
}

/// The floating palette panel: 406 × 83, centred on the drawing area, bottom flush to it.
pub fn panel_rect(viewport: (f32, f32)) -> Rect {
    let c = content_rect(viewport);
    let x = c[0] + (c[2] - t::PANEL_W) * 0.5;
    let y = c[1] + c[3] - t::PANEL_BOTTOM - t::PANEL_H;
    [x, y, t::PANEL_W, t::PANEL_H]
}

/// The bottom-left unit-count pill, flush to the drawing area's bottom-left corner.
pub fn unit_pill_rect(viewport: (f32, f32), width: f32) -> Rect {
    let c = content_rect(viewport);
    [
        c[0],
        c[1] + c[3] - t::PANEL_BOTTOM - t::PILL_H,
        width,
        t::PILL_H,
    ]
}

/// The bottom-right team-battle toggle, 121 × 28, flush to the drawing area's bottom-right.
pub fn toggle_rect(viewport: (f32, f32)) -> Rect {
    let c = content_rect(viewport);
    [
        c[0] + c[2] - t::TOGGLE_W,
        c[1] + c[3] - t::PANEL_BOTTOM - t::TOGGLE_H,
        t::TOGGLE_W,
        t::TOGGLE_H,
    ]
}

/// The four icon buttons in the top-right corner, the last flush with the drawing area's edge.
pub fn icon_rects(viewport: (f32, f32)) -> Vec<Rect> {
    let c = content_rect(viewport);
    let mut out = Vec::with_capacity(t::ICON_BTN_COUNT);
    let mut x = c[0] + c[2] - t::ICON_INSET - t::ICON_BTN;
    for _ in 0..t::ICON_BTN_COUNT {
        out.push([x, t::ICON_BTN_Y, t::ICON_BTN, t::ICON_BTN]);
        x -= t::ICON_BTN + t::ICON_BTN_GAP;
    }
    out.reverse();
    out
}

/// Width a tab label needs: its glyphs at `TAB_CHAR_W` plus the horizontal padding.
pub fn tab_width(label: &str) -> f32 {
    label.chars().count() as f32 * t::TAB_CHAR_W + 2.0 * t::TAB_PAD_X
}

/// Tab rects inside the panel, centred as one row, in window points.
pub fn tab_rects(panel: Rect, labels: &[&str]) -> Vec<Rect> {
    let widths: Vec<f32> = labels.iter().map(|l| tab_width(l)).collect();
    let total: f32 = widths.iter().sum::<f32>() + t::TAB_GAP_X * (widths.len() as f32 - 1.0);
    let mut x = panel[0] + (panel[2] - total) * 0.5;
    let y = panel[1] + t::PANEL_PAD_Y;
    let mut out = Vec::with_capacity(labels.len());
    for w in widths {
        out.push([x, y, w, t::TAB_H]);
        x += w + t::TAB_GAP_X;
    }
    out
}

/// The width of the whole tab row, as [`tab_rects`] lays it out.
pub fn tab_row_width(labels: &[&str]) -> f32 {
    let text: f32 = labels.iter().map(|l| tab_width(l)).sum();
    text + t::TAB_GAP_X * (labels.len() as f32 - 1.0)
}

/// Chip rects for `count` chips in the chip row, left aligned inside the panel padding.
pub fn chip_rects(panel: Rect, count: usize) -> Vec<Rect> {
    let y = panel[1] + t::PANEL_PAD_Y + t::TAB_H + t::TAB_GAP;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let x = panel[0] + t::PANEL_PAD_X + i as f32 * (t::CHIP_W + t::CHIP_GAP);
        out.push([x, y, t::CHIP_W, t::CHIP_H]);
    }
    out
}

/// Width the unit pill needs for an icon, a count and a brush name.
pub fn pill_width(text: &str) -> f32 {
    let content = 20.0 + t::PILL_GAP + 14.0 + t::PILL_GAP + text.chars().count() as f32 * 7.0;
    (content + 2.0 * t::PILL_PAD_X).max(t::UNIT_PILL_MIN_W)
}

/// Centre of a rect, for hit tests that must land inside.
pub fn center(rect: Rect) -> (f32, f32) {
    (rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5)
}

/// The saved-drawings panel: pinned to the drawing area's top-left corner, under the wordmark.
///
/// It is not in the reference (which has no save/load), so it is placed on the drawing area's
/// own margin, where nothing the reference draws can collide with it.
pub fn library_rect(viewport: (f32, f32)) -> Rect {
    let c = content_rect(viewport);
    [c[0], c[1], t::LIBRARY_W, t::LIBRARY_H]
}

/// One row of the saved-drawings panel: slot `i` of `count`, top-aligned under the header.
pub fn library_row_rect(panel: Rect, i: usize, count: usize) -> Rect {
    let list_h = (panel[3] - t::LIBRARY_HEADER_H - t::LIBRARY_FOOTER_H).max(0.0);
    let row_h = if count == 0 {
        0.0
    } else {
        (list_h / count as f32).min(t::LIBRARY_ROW_H)
    };
    [
        panel[0] + t::LIBRARY_PAD,
        panel[1] + t::LIBRARY_HEADER_H + i as f32 * row_h,
        panel[2] - 2.0 * t::LIBRARY_PAD,
        row_h,
    ]
}

#[cfg(test)]
#[path = "layout_controls_tests.rs"]
mod controls_tests;
#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
