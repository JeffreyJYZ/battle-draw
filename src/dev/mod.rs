//! Development-only helpers: headless capture without stealing focus.
//!
//! Battle Draw's UI is reviewed through Rune's headless renderer, not by
//! activating the app. `RUNE_OPEN_INACTIVE=1` keeps the process an accessory
//! at launch (no Dock bounce, no focus steal), and `--snap PATH` renders the
//! first settled frame to a PNG without ever opening a window.
//!
//! Entry point for agents:
//!   tools/capture.sh [out.png]
//!
//! It records the frontmost app before and after and fails if they differ.

/// Default capture output name.
pub const DEFAULT_CAPTURE: &str = "capture.png";

pub mod e2e_support;
pub mod play;

#[cfg(test)]
#[path = "startup_tests.rs"]
mod startup_tests;

#[cfg(test)]
#[path = "e2e_tests.rs"]
mod e2e_tests;

#[cfg(test)]
#[path = "e2e_hover_tests.rs"]
mod e2e_hover_tests;

#[cfg(test)]
#[path = "play_tests.rs"]
mod play_tests;
