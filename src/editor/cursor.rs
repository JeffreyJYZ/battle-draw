//! The brush cursor: a ring at the pointer, one brush diameter across.
//!
//! The reference hides the OS cursor over the canvas (`cursor:none`) and draws a circular brush
//! (`#brush`) whose diameter follows the scroll wheel, tinted red and dashed in erase mode
//! (report §3). This mirrors that: the ring's diameter is the stroke width the next drag paints,
//! and it turns red while the secondary button erases. The bundle never assigns `--brush-color`,
//! so its disc is black at 7% and its 1.5 px ring black at opacity 0.8 (2026-12-16 audit); ours
//! follows those colours, with no 0.12 s opacity transition in the per-frame shape renderer.

use crate::ui::theme;
use rune::{Color, Shape};

/// The ring's stroke width in points. Thin enough to read as a cursor, not a drawn mark.
pub const RING_WIDTH: f32 = 1.5;
/// The neutral triple returned when no brush is known. It is a brush fallback, not a ring colour:
/// the ring itself is black (`1ba73cf.js` `#brush`, 2026-12-16).
pub const NEUTRAL_RING: (f32, f32, f32) = (0.12, 0.12, 0.14);
/// How many dashes make up the erase ring.
pub const ERASE_DASHES: usize = 12;
/// A dash covers this fraction of its slot; the rest is the gap.
pub const DASH_DUTY: f32 = 0.55;

/// Where the pointer is over the canvas, and whether it has been seen yet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrushCursor {
    pub x: f32,
    pub y: f32,
    pub visible: bool,
}

impl BrushCursor {
    /// Whether a pointer `(x, y)` should show a cursor at all: it hides while the chrome panel
    /// or a bottom pill takes the pointer, and outside the drawing area entirely.
    pub fn at(inside: bool, x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            visible: inside,
        }
    }

    /// Hides the cursor, for a pointer that left the canvas.
    pub fn hidden() -> Self {
        Self::default()
    }
}

/// The ring's colour: black at the reference's `#brush.visible{opacity:.8}`, or erase red at the
/// same opacity (`1ba73cf.js`, 2026-12-16 audit).
pub fn ring_color(erasing: bool) -> Color {
    if erasing {
        // `#brush.erasing{border-color:#d04a3a}` (`1ba73cf.js`), sampled from the reference.
        theme::erase_ring().alpha(0.8)
    } else {
        // `border:1.5px solid var(--brush-color,#000)`; the variable is never assigned.
        Color::BLACK.alpha(0.8)
    }
}

/// Points around a circle of `radius` centred at `(cx, cy)`, `segments` of them.
pub fn circle_points(cx: f32, cy: f32, radius: f32, segments: usize) -> Vec<[f32; 2]> {
    let n = segments.max(8);
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            [cx + radius * a.cos(), cy + radius * a.sin()]
        })
        .collect()
}

/// The ring as a shape: a solid circle normally, a dashed circle in erase mode.
///
/// `diameter` is the brush size, so the ring traces exactly what the next stroke would paint.
/// `_brush` is kept for the existing callers but does not tint the disc: the bundle's
/// `background:rgba(0,0,0,.07)` has no assigned `--brush-color`, so the disc is black at 7% even
/// in browsers with `color-mix` (2026-12-16 audit).
pub fn cursor_shape(
    c: BrushCursor,
    diameter: f32,
    erasing: bool,
    _brush: (f32, f32, f32),
) -> Shape {
    let mut sh = Shape::new();
    if !c.visible {
        return sh;
    }
    let radius = (diameter * 0.5).max(RING_WIDTH);
    let col = ring_color(erasing);
    // Fill the disc: black at 7%, eraser red at 6% (`1ba73cf.js` `#brush`, 2026-12-16).
    let fill_col = if erasing {
        theme::erase_ring().alpha(0.06)
    } else {
        Color::BLACK.alpha(0.07)
    };
    let fill_pts = circle_points(c.x, c.y, radius, 40);
    sh = sh.fill(fill_pts.clone(), fill_col);
    if !erasing {
        let pts = circle_points(c.x, c.y, radius, 40);
        return sh.stroke_with(pts, true, RING_WIDTH, rune::LineCap::Round, col);
    }
    let slot = std::f32::consts::TAU / ERASE_DASHES as f32;
    for i in 0..ERASE_DASHES {
        let a0 = i as f32 * slot;
        let a1 = a0 + slot * DASH_DUTY;
        let steps = 3;
        let pts: Vec<[f32; 2]> = (0..=steps)
            .map(|s| {
                let a = a0 + (a1 - a0) * s as f32 / steps as f32;
                [c.x + radius * a.cos(), c.y + radius * a.sin()]
            })
            .collect();
        sh = sh.stroke_with(pts, false, RING_WIDTH, rune::LineCap::Round, col);
    }
    sh
}

#[cfg(test)]
#[path = "cursor_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cursor_color_tests.rs"]
mod color_tests;
