//! UI: the editor's chrome (top bar, palette, pills), the theme, and the result screen.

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
pub mod result_probe;
pub mod result_report;
pub mod result_state;
pub mod result_teams;
pub mod result_text;
pub mod result_theme;
pub mod theme;
pub mod topbar;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_content;
