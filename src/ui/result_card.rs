//! The report card: header, chart panel, and the two team panels.
//!
//! Split from [`super::result`] so each file stays small. Structure is the reference's own:
//! `.report-card` > `.report-head`, `figure.report-chart`, `.report-teams`
//! (`1ba73cf.js`, module 2201's render function).

use crate::ui::chart;
use crate::ui::chart_scale;
use crate::ui::result_copy as copy;
use crate::ui::result_state::{Outcome, Report};
use crate::ui::result_theme as rt;
use rune::{El, TextCase, col, el, row, text};

/// `.report-card`: white, 580 wide, 16 pt radius, its own header.
pub fn card(outcome: &Outcome, report: &Report) -> El {
    card_at(
        outcome,
        report,
        (crate::ui::theme::CANVAS_W, crate::ui::theme::CANVAS_H),
    )
}

/// The same card, measured against an explicit viewport so the chart gives up
/// height before the highlight tiles leave the card at a small window size.
pub fn card_at(outcome: &Outcome, report: &Report, viewport: (f32, f32)) -> El {
    let card_h = (viewport.1
        - 2.0 * rt::PAGE_PAD
        - 2.0 * rt::RESULT_GAP
        - crate::ui::theme::RESULT_TEXT_SIZE * 1.25
        - crate::ui::theme::START_BTN_H)
        .max(0.0);
    const FIXED: f32 = 390.0;
    let plot_w = rt::CARD_W - 2.0 * (rt::CARD_PAD_X + rt::PANEL_PAD_X);
    let plot_h =
        (chart_scale::height_for(plot_w).min(rt::CHART_MAX_H)).min((card_h - FIXED).max(0.0));
    let mut card = col()
        .key("report-card")
        .role("dialog")
        .label(super::result::title_text(outcome.winner))
        .w(rt::CARD_W)
        .pt(rt::CARD_PAD_T)
        .pb(rt::CARD_PAD_B)
        .px(rt::CARD_PAD_X)
        .radius(rt::CARD_RADIUS)
        .fill(rt::card())
        .shadow(12.0, 40.0, rt::card_shadow())
        // `.report-card{max-height:100%;overflow-y:auto}`: the card gives up height
        // before the banner or the actions leave the page, and its rows scroll.
        .shrink()
        .min_h(0.0)
        .scroll(rune::ScrollSpec::default())
        .child(head(outcome))
        .child(chart_panel(outcome, plot_h))
        .child(super::result_teams::team_panels(outcome, report));
    // `.report-highlights` comes after the team panels (`1ba73cf.js`, module 2201).
    if let Some(tiles) = super::result_highlight_view::tiles(outcome, report) {
        card = card.child(tiles);
    }
    card
}

/// `.report-head`: the title, and the band-plus-clock sub line under it.
fn head(outcome: &Outcome) -> El {
    col()
        .key("report-head")
        .pb(rt::HEAD_GAP)
        .child(
            text(super::result::title_text(outcome.winner))
                .key("report-title")
                .role("heading")
                .font(rt::title(rt::TITLE_SIZE).tracking(0.02))
                .text_case(TextCase::Uppercase)
                .color(match outcome.winner {
                    Some(team) => rt::team(team.index()),
                    None => rt::ink(),
                })
                .text_stroke(rt::TITLE_STROKE, rt::banner_ink())
                .text_shadow(0.0, rt::TITLE_SHADOW_Y, 0.0, rt::banner_ink()),
        )
        .child(
            text(super::result::sub_text(outcome.band, outcome.duration))
                .key("report-sub")
                .font(rt::display(rt::SUB_SIZE, 400.0))
                .color(rt::ink_2()),
        )
}

/// `.report-chart`: the `Units standing` caption, its legend, and the plot.
fn chart_panel(outcome: &Outcome, plot_h: f32) -> El {
    let plot_w = rt::CARD_W - 2.0 * (rt::CARD_PAD_X + rt::PANEL_PAD_X);
    col()
        .key("report-chart")
        .w_full()
        .gap(rt::HIGHLIGHTS_GAP)
        .py(rt::PANEL_PAD_Y)
        .px(rt::PANEL_PAD_X)
        .radius(rt::PANEL_RADIUS)
        .fill(rt::card())
        .border(1.0, rt::line())
        .shadow(2.0, 10.0, rt::panel_shadow())
        .child(chart_head())
        .child(plot(outcome, plot_w, plot_h))
}

/// The plot itself, or an empty placeholder when nothing has been sampled yet.
fn plot(outcome: &Outcome, plot_w: f32, plot_h: f32) -> El {
    let host = col().key("report-plot").w(plot_w);
    let plot_h = plot_h.min(rt::CHART_MAX_H).max(0.0);
    let Some(layout) = chart::layout(&outcome.series, plot_w, plot_h) else {
        return host.h(chart_scale::H_NARROW);
    };
    host.h(layout.height)
        .child(
            rune::canvas(chart::draw(&layout))
                .key("report-chart-svg")
                .role("image")
                .label(copy::CHART_ARIA)
                .size(layout.width, layout.height)
                .absolute(0.0, 0.0),
        )
        .children(grid_labels(&layout))
        .children(time_labels(&layout))
        .children(end_labels(&layout))
}

/// `figcaption.report-chart-head`: the section title and a swatch per team.
fn chart_head() -> El {
    row()
        .key("report-chart-head")
        .w_full()
        .justify_between()
        .center_y()
        .child(
            text(copy::UNITS_STANDING)
                .key("report-section-title")
                .font(rt::display(rt::SECTION_SIZE, 700.0))
                .text_case(TextCase::Uppercase)
                .color(rt::ink()),
        )
        .child(
            row()
                .key("report-legend")
                .gap(14.0)
                .center_y()
                .children((0..2).map(legend_key)),
        )
}

/// One legend entry: a 14 x 3 swatch, then the team's name (`.report-key`).
fn legend_key(side: usize) -> El {
    row()
        .key(format!("report-key-{side}"))
        .gap(6.0)
        .center_y()
        .child(
            el().key(format!("report-key-swatch-{side}"))
                .size(14.0, 3.0)
                .radius(2.0)
                .fill(rt::team(side)),
        )
        .child(
            text(copy::TEAM_NAMES[side])
                .key(format!("report-key-name-{side}"))
                .font(rt::display(12.0, 400.0))
                .color(rt::ink_2()),
        )
}

/// Every value gridline's label, beside the plot's left padding (`:10015-10017`).
fn grid_labels(layout: &chart::Layout) -> Vec<El> {
    layout
        .rows
        .iter()
        .enumerate()
        .map(|(i, line)| {
            text(line.label.clone())
                .key(format!("report-tick-y{i}"))
                .font(rt::display(rt::TICK_SIZE, 400.0))
                .color(rt::ink_3())
                .absolute(0.0, line.y - rt::TICK_SIZE * 0.5)
        })
        .collect()
}

/// Every time tick's label, centred under its x (`:10019-10021`).
fn time_labels(layout: &chart::Layout) -> Vec<El> {
    layout
        .ticks
        .iter()
        .enumerate()
        .map(|(i, tick)| {
            text(tick.label.clone())
                .key(format!("report-tick-x{i}"))
                .font(rt::display(rt::TICK_SIZE, 400.0))
                .color(rt::ink_3())
                .absolute(tick.x - 8.0, layout.height - 14.0)
        })
        .collect()
}

/// Each line's final count beside its end dot (`:10005-10023`).
fn end_labels(layout: &chart::Layout) -> Vec<El> {
    layout
        .ends
        .iter()
        .enumerate()
        .map(|(side, end)| {
            text(end.count.to_string())
                .key(format!("report-end-{side}"))
                .font(rt::display(rt::END_LABEL_SIZE, 700.0))
                .color(rt::ink())
                .absolute(end.x + 9.0, end.label_y - rt::END_LABEL_SIZE * 0.5)
        })
        .collect()
}
