//! The merged counts panel, built from precomputed per-brush counts.

use super::counts::{counts, team_counts};
use super::row::{MAX_ROWS, PANEL_INSET, count_row, expanded, more_button};
use super::teams::counts_panel_teams;
use crate::sim::snapshot::Snapshot;
use crate::ui::theme as t;
use rune::{El, col};

/// One count row's height.
const ROW_H: f32 = 20.0;
/// Panel height for `rows` rows, capped at [`MAX_ROWS`].
pub fn panel_height(rows: usize) -> f32 {
    rows.min(MAX_ROWS) as f32 * ROW_H + 12.0
}

/// The bottom-left counts panel.
pub fn counts_panel(snap: &Snapshot, viewport: (f32, f32)) -> El {
    counts_panel_with(counts(snap).as_slice(), viewport)
}

/// The bottom-left counts panel, built from an already-computed per-brush count list
/// (brush id, count) in the caller's order. The battle passes [`counts`], whose order is
/// first appearance and never depends on the live numbers, so rows cannot swap places
/// mid-battle. Also used by the editor, whose counts come from the drawing's strokes
/// rather than a live snapshot.
pub fn counts_panel_with(counts: &[(u32, u32)], _viewport: (f32, f32)) -> El {
    let p = t::palette();
    let all = counts;
    let open = expanded();
    let listed = if open {
        all.len()
    } else {
        all.len().min(MAX_ROWS)
    };
    // The reference pins the panel by its bottom edge (`#counts{left:14px;bottom:14px}`,
    // `1ba73cf.js`), so its height comes from its content and the bottom stays put however
    // many rows it lists. Pinning both edges is what keeps that true: a top computed from the
    // row count under-measures the `+N more` control and pushed the panel 5 points past the
    // window edge once eight brush types were drawn.
    let mut panel = col()
        .key("counts")
        .role("status")
        .label("Units on the field")
        .pin(Some(PANEL_INSET), None, None, Some(PANEL_INSET))
        .gap(2.0)
        .px(6.0)
        .py(6.0)
        .radius(10.0)
        .fill(p.panel)
        .border(1.0, p.hairline);
    for (id, n) in all.iter().take(listed) {
        panel = panel.child(count_row(*id, *n, p.ink, p.ink_muted));
    }
    if all.len() > MAX_ROWS {
        panel = panel.child(more_button(open, all.len(), p.ink_muted));
    }
    panel
}
/// The counts panel for a snapshot, split by team only in a team round. The
/// normal round delegates to [`counts_panel_with`] unchanged.
pub fn counts_panel_snapshot(snap: &Snapshot, teams: bool, viewport: (f32, f32)) -> El {
    if teams {
        counts_panel_teams(&team_counts(snap), viewport)
    } else {
        counts_panel_with(&counts(snap), viewport)
    }
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_for(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_from_counts(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_counts(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "panel_order_tests.rs"]
mod order_tests;
