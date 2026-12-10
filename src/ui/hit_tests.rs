//! Hit-testing matrix: every clickable element, its painted box and its handler, at three
//! window sizes. Headless runtime only: no window, no capture, no launch.
//!
//! A click is `pointer_down` + `pointer_up` + one frame, and what it reaches is
//! `element_at_with(Pick::interactive)`, the same routing a real press uses. Element rects and
//! fills come from the rendered frame, so a control is judged by what it draws, not by what it
//! asked for.
//!
//! Split by subject, all under this one module: `chrome` (palette chips, tabs, team toggle),
//! `controls` (buttons and keys on each screen) and `geometry` (bounds, edges, overlap, empty
//! space). `support` holds the shared harness.

mod chrome;
mod controls;
mod counts;
mod geometry;
mod support;
