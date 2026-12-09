//! UI: the editor's chrome (top bar, palette, pills), the theme, and the result screen.

pub mod battle_debug;
pub mod chart;
pub mod chart_scale;
pub mod chip;
pub mod dump;
pub mod hit;
pub mod layout;
pub mod palette;
pub mod pills;
pub mod result;
pub mod result_card;
pub mod result_copy;
pub mod result_highlight_copy;
pub mod result_highlight_falls;
pub mod result_highlight_kills;
pub mod result_highlight_moment;
pub mod result_highlight_select;
pub mod result_highlight_series;
pub mod result_highlight_text;
pub mod result_highlight_view;
pub mod result_highlights;
pub mod result_probe;
pub mod result_report;
pub mod result_state;
pub mod result_teams;
pub mod result_text;
pub mod result_theme;
pub mod stats;
pub mod theme;
pub mod topbar;

#[cfg(test)]
mod fonts_tests;
#[cfg(test)]
mod hit_tests;
#[cfg(test)]
#[path = "result_copy_tests.rs"]
mod result_copy_tests;
#[cfg(test)]
#[path = "result_reconcile_tests.rs"]
mod result_reconcile_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_content;
