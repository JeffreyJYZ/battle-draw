//! The team-mode counts panel: both teams side by side in one panel.

use super::row::{MAX_ROWS, PANEL_INSET, count_row_keyed, expanded, more_button};
use crate::ui::theme as t;
use rune::{Color, El, col, el, row, text};

/// The team-mode counts panel: both teams side by side in the one bottom-left
/// panel, red first then blue (the order the team labels appear on screen),
/// each group headed by the same dot and words its label pill uses and listing
/// every brush in the union with that team's own count, zero included. Two
/// columns keep the height at the merged panel's plus one header row while
/// the width doubles; see the overlap test for what that clears at 1280x720.
pub fn counts_panel_teams(rows: &[(u32, u32, u32)], _viewport: (f32, f32)) -> El {
    let p = t::palette();
    let open = expanded();
    let listed = if open {
        rows.len()
    } else {
        rows.len().min(MAX_ROWS)
    };
    let mut panel = col()
        .key("counts")
        .role("status")
        .label("Units on the field by team")
        .pin(Some(PANEL_INSET), None, None, Some(PANEL_INSET))
        .gap(2.0)
        .px(6.0)
        .py(6.0)
        .radius(10.0)
        .fill(p.panel)
        .border(1.0, p.hairline);
    let shown: Vec<(u32, u32, u32)> = rows.iter().take(listed).copied().collect();
    let mut groups = row().key("count-teams").gap(10.0);
    for (side, name, rgb) in [
        ("red", "Red team", t::TEAM_RED),
        ("blue", "Blue team", t::TEAM_BLUE),
    ] {
        let mut column = col().key(format!("count-team-{side}")).gap(2.0);
        column = column.child(team_header(side, name, rgb, p.ink));
        for &(brush, red, blue) in &shown {
            let n = if side == "red" { red } else { blue };
            column = column.child(count_row_keyed(
                format!("count-{side}-{brush}"),
                brush,
                n,
                p.ink,
                p.ink_muted,
            ));
        }
        groups = groups.child(column);
    }
    panel = panel.child(groups);
    if rows.len() > MAX_ROWS {
        panel = panel.child(more_button(open, rows.len(), p.ink_muted));
    }
    panel
}

fn team_header(side: &str, name: &str, rgb: (f32, f32, f32), ink: Color) -> El {
    row()
        .key(format!("count-team-head-{side}"))
        .role("status")
        .label(name)
        .center_y()
        .gap(6.0)
        .child(
            el().key(format!("count-team-dot-{side}"))
                .size(10.0, 10.0)
                .radius(5.0)
                .fill(t::color(rgb)),
        )
        .child(
            text(name)
                .key(format!("count-team-name-{side}"))
                .font(t::display(12.0, 600.0))
                .color(ink),
        )
}

#[cfg(test)]
#[path = "teams_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "trees_panel_tests.rs"]
mod trees_panel_tests;
