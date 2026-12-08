//! The highlight tiles row: `.report-highlights`, one `.report-highlight` per tile.
//!
//! The reference's card renders `summary.highlights` as a row of panels, each its unit
//! icon, an uppercase label and the text (`1ba73cf.js`, module 2201). The icon there is a
//! unit drawing; this port has no icon atlas, so the tile shows the brush's own silhouette
//! from [`super::chip`] instead: real geometry, same 42 x 33 box, nothing invented.

use crate::ui::chip;
use crate::ui::result_highlights::{Highlight, highlights};
use crate::ui::result_state::{Outcome, Report};
use crate::ui::result_theme as rt;
use rune::{El, TextCase, canvas, col, el, row, text};

/// `.report-highlight .unit-icon{height:33px;width:42px}`.
const ICON_W: f32 = 42.0;
const ICON_H: f32 = 33.0;

/// The tiles row, or nothing when the battle produced no highlight.
pub fn tiles(outcome: &Outcome, report: &Report) -> Option<El> {
    let list = highlights(outcome, report);
    if list.is_empty() {
        return None;
    }
    Some(
        row()
            .key("report-highlights")
            .w_full()
            .mt(rt::HIGHLIGHTS_GAP)
            .gap(rt::HIGHLIGHTS_GAP)
            .children(list.iter().enumerate().map(|(i, h)| tile(i, h))),
    )
}

/// One `.report-highlight.report-panel`: icon, label, text.
fn tile(i: usize, h: &Highlight) -> El {
    let mut tile = col()
        .key(format!("report-highlight-{i}"))
        .grow(1.0)
        // `.report-highlights{grid-auto-columns:1fr}`: every tile is one equal share
        // of the card's inner width, so a long label wraps instead of widening it.
        .shrink()
        .gap(6.0)
        .py(rt::TILE_PAD_Y)
        .px(rt::PANEL_PAD_X)
        .radius(rt::PANEL_RADIUS)
        .fill(rt::card())
        .border(1.0, rt::line())
        .shadow(2.0, 10.0, rt::panel_shadow());
    if let Some(art) = h.icon.and_then(|brush| icon(i, brush)) {
        tile = tile.child(art);
    }
    tile.child(
        col()
            .key(format!("report-highlight-body-{i}"))
            .child(
                text(h.label)
                    .key(format!("report-highlight-label-{i}"))
                    .wrap()
                    .font(rt::display(rt::SECTION_SIZE, 700.0))
                    .text_case(TextCase::Uppercase)
                    .color(rt::ink()),
            )
            .child(
                text(h.text.clone())
                    .key(format!("report-highlight-text-{i}"))
                    .mt(3.0)
                    .wrap()
                    .font(rt::display(rt::BODY_SIZE, 400.0))
                    .color(rt::ink()),
            ),
    )
}

/// The tile's icon box: the brush's silhouette on the chip's white field.
fn icon(i: usize, brush: u32) -> Option<El> {
    let b = crate::data::brush_by_id(crate::types::BrushId(brush))?;
    Some(
        el().key(format!("report-highlight-icon-{i}"))
            .size(ICON_W, ICON_H)
            // `.report-highlight .unit-icon{margin:-4px 0 -2px -6px}`: the icon's box is
            // 33 tall but overlaps its neighbours, so the tile pays 27 for it.
            .mt(-4.0)
            .mb(-2.0)
            .child(
                canvas(chip::chip_shape(b, (ICON_W, ICON_H)))
                    .key(format!("report-highlight-art-{i}"))
                    .size(ICON_W, ICON_H)
                    .absolute(0.0, 0.0),
            ),
    )
}
