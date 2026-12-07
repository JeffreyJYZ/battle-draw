//! The report card's two team panels: `.report-teams`, `.report-team`, its rows and badge.
//!
//! Split from [`super::result_card`] so each file stays small. Structure and classes are the
//! reference's own (`1ba73cf.js`, module 2201's render function).

use crate::ui::result_copy as copy;
use crate::ui::result_state::{Outcome, Report, TeamReport, UnitRow};
use crate::ui::result_theme as rt;
use rune::{Color, El, TextCase, col, el, row, text};

/// `from → to`, the reference's `<span class="report-unit-counts">` shape.
pub fn counts_text(fielded: u32, survived: u32) -> String {
    format!("{fielded} {} {survived}", copy::ARROW)
}

/// Both panels, red then blue.
pub fn team_panels(outcome: &Outcome, report: &Report) -> El {
    row()
        .key("report-teams")
        .w_full()
        .gap(rt::TEAMS_GAP)
        .children(report.teams.iter().map(|r| {
            let won = outcome.winner == Some(r.team);
            panel(r, won)
        }))
}

/// `.report-team`: its name, the `Winner` badge when it won, and one row per brush.
pub fn panel(report: &TeamReport, won: bool) -> El {
    let side = report.team.index();
    let ink = if won { Color::WHITE } else { rt::ink() };
    let mut col_panel = col()
        .key(format!("report-team-{side}"))
        .role("group")
        .label(report.team.name())
        .grow(1.0)
        .gap(rt::UNITS_GAP)
        .py(rt::PANEL_PAD_Y)
        .px(rt::PANEL_PAD_X)
        .radius(rt::PANEL_RADIUS)
        .fill(if won { rt::team(side) } else { rt::card() })
        .border(1.0, if won { rt::team(side) } else { rt::line() })
        .shadow(2.0, 10.0, rt::panel_shadow())
        .child(head(side, report.team.name(), ink, won))
        .children(
            report
                .rows
                .iter()
                .enumerate()
                .map(|(i, unit)| unit_row(side, i, unit, won)),
        );
    // A tally that was never built draws no total: a `0 → 0` line would claim the team
    // fielded nothing, which the bundle never says.
    if report.fielded > 0 || !report.rows.is_empty() {
        col_panel = col_panel.child(
            text(counts_text(report.fielded, report.survived))
                .key(format!("report-team-totals-{side}"))
                .font(rt::display(rt::BODY_SIZE, 400.0))
                .color(if won { Color::WHITE } else { rt::ink_3() }),
        );
    }
    col_panel
}

/// `.report-team-head`: the team's name, and the `Winner` badge pushed right when it won.
fn head(side: usize, name: &str, ink: Color, won: bool) -> El {
    row()
        .key(format!("report-team-head-{side}"))
        .w_full()
        .h(20.0)
        .gap(7.0)
        .center_y()
        .child(
            text(name)
                .key(format!("report-team-name-{side}"))
                .font(rt::display(rt::SECTION_SIZE, 700.0))
                .text_case(TextCase::Uppercase)
                .color(ink),
        )
        .children(if won { vec![badge(side)] } else { Vec::new() })
}

/// `<span class="report-badge">Winner</span>`.
fn badge(side: usize) -> El {
    el().key(format!("report-badge-{side}"))
        .grow(0.0)
        .center()
        .px(8.0)
        .py(2.0)
        .radius(999.0)
        .fill(Color::WHITE)
        .child(
            text(copy::WINNER_BADGE)
                .key(format!("report-badge-text-{side}"))
                .font(rt::display(rt::BADGE_SIZE, 700.0).tracking(0.06))
                .text_case(TextCase::Uppercase)
                .color(rt::team(side)),
        )
}

/// One `.report-unit`: the unit's name, then its counts.
fn unit_row(side: usize, index: usize, unit: &UnitRow, won: bool) -> El {
    let ink = if won { Color::WHITE } else { rt::ink() };
    let counter = if won { Color::WHITE } else { rt::ink_3() };
    let mut line = row()
        .key(format!("report-unit-{side}-{index}"))
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            text(unit.name)
                .key(format!("report-unit-name-{side}-{index}"))
                .font(rt::display(
                    rt::BODY_SIZE,
                    if unit.total { 400.0 } else { 500.0 },
                ))
                .color(if unit.total { counter } else { ink }),
        )
        .child(
            text(counts_text(unit.fielded, unit.survived))
                .key(format!("report-unit-counts-{side}-{index}"))
                .font(rt::display(rt::BODY_SIZE, 600.0))
                .color(counter),
        );
    // `.report-unit.total{border-top:1px solid var(--line);padding-top:6px}`.
    if unit.total {
        line = line.pt(6.0).border_sides(
            [1.0, 0.0, 0.0, 0.0],
            if won { Color::WHITE } else { rt::line() },
        );
    }
    line
}
