//! Battle HUD: the per-unit counts panel, as the reference draws it at bottom left.
//!
//! REPORT.md §1 lists a bottom-left counts panel showing per-unit counts, folding surplus
//! rows into `+N more`. The reference's own fps/stats block (`#stats`) is debug-only and
//! hidden unless asked for, so nothing numeric beyond those counts is drawn.

mod counts;
mod panel;
mod row;
mod teams;

#[cfg(test)]
pub(crate) mod test_support;

pub use counts::{counts, team_counts};
pub use panel::{
    counts_panel, counts_panel_counts, counts_panel_for, counts_panel_from_counts,
    counts_panel_snapshot, counts_panel_with, panel_height,
};
pub use row::{MAX_ROWS, PANEL_INSET, expanded, row_sprite, set_expanded};
pub use teams::counts_panel_teams;
