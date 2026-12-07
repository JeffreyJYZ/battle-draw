//! UI: the editor's chrome (top bar, palette, pills), the theme, and the result screen.

pub mod chart;
pub mod chip;
pub mod dump;
pub mod hit;
pub mod layout;
pub mod palette;
pub mod pills;
pub mod result;
pub mod theme;
pub mod topbar;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_content;
#[cfg(test)]
mod tests_library;
