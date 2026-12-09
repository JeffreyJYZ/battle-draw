//! A palette chip's interior: the brush's own unit drawing, on white.
//!
//! The reference tile is a small painted unit on a white chip, not a filled swatch: about 16% of
//! the tile carries ink, in the brush's own colours. This draws the battlefield's layered unit
//! (`visuals::draw_unit_pose`) at the tile's size: the body in the brush's tinted hue, the kit in
//! its own palette, dark ink rims and the eye/pupil layers, so a Soldier chip is an outlined
//! helmeted figure with eyes rather than one flat blob. It falls back to a plain tinted disc only
//! when the silhouette is empty. The tint keeps the brush's hue at the reference's measured ink
//! saturation (see `tint.rs`), so each chip is recognisably its brush's colour.

mod tint;
mod unit;

use crate::types::{Brush, Vec2};
use crate::visuals;
use rune::Shape;
use tint::tint;

/// The square the silhouette occupies inside a chip of `size`, centred and inset.
pub fn art_box(size: (f32, f32)) -> (f32, f32) {
    let side = art_side(size);
    ((size.0 - side) * 0.5, (size.1 - side) * 0.5)
}

/// The side of the square the silhouette is fitted into.
fn art_side(size: (f32, f32)) -> f32 {
    (size.0.min(size.1) - 2.0 * crate::ui::theme::CHIP_INSET).max(1.0)
}

/// The chip's interior as a shape: white field, then the brush's layered unit at `size`.
pub fn chip_shape(brush: &Brush, size: (f32, f32)) -> Shape {
    let field = crate::ui::theme::palette().chip;
    let mut sh = Shape::new()
        .view_box(size.0, size.1)
        .rect([0.0, 0.0, size.0, size.1], field);
    let side = art_side(size);
    let (ox, oy) = art_box(size);
    let centre = Vec2 {
        x: ox + side * 0.5,
        y: oy + side * 0.5,
    };
    if visuals::silhouette(brush.id).is_empty() {
        // Fallback: one tinted disc, still far short of a full-tile swatch.
        return sh.rounded_rect(
            [ox + side * 0.25, oy + side * 0.25, side * 0.5, side * 0.5],
            side * 0.25,
            tint(brush.color),
        );
    }
    unit::draw(&mut sh, brush, centre, side, tint(brush.color));
    sh
}

/// A brush's unit drawing on its own, with no chip field behind it: the same layered art the
/// chip paints, so a chip and any other surface that shows the brush can never disagree.
/// `size` is the side of the square the silhouette is fitted into.
pub fn sprite_shape(brush: &Brush, size: f32) -> Shape {
    let side = size.max(1.0);
    let centre = Vec2 {
        x: side * 0.5,
        y: side * 0.5,
    };
    let mut sh = Shape::new().view_box(side, side);
    if visuals::silhouette(brush.id).is_empty() {
        return sh.rounded_rect(
            [side * 0.25, side * 0.25, side * 0.5, side * 0.5],
            side * 0.25,
            tint(brush.color),
        );
    }
    unit::draw(&mut sh, brush, centre, side, tint(brush.color));
    sh
}

/// How much of the chip's square the fitted silhouette spans. Chosen so the drawn outline lands
/// on the reference tile's 16.1% coverage: a filled shape reaches it by size.
pub const FIT: f32 = 0.78;

/// The drawn transform of a silhouette inside a chip: uniform scale to the fitted box, centred
/// on the box's x, its feet on the box's baseline.
struct Fit {
    scale: f32,
    data_cx: f32,
    box_cx: f32,
    bottom: f32,
    data_top: f32,
}

/// Fit `loops` into a `side`-wide box centred at `centre`. `None` when nothing can be drawn.
fn fit_loops(loops: &[visuals::Loop], centre: Vec2, side: f32) -> Option<Fit> {
    if loops.is_empty() {
        return None;
    }
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for l in loops {
        for &(x, y) in l.pts {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    let (w, h) = (x1 - x0, y1 - y0);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    Some(Fit {
        scale: side * FIT / w.max(h),
        data_cx: (x0 + x1) * 0.5,
        box_cx: centre.x,
        bottom: centre.y + side * 0.5,
        data_top: y1,
    })
}

/// Whether the silhouette's ink covers the point `at`, in tile coordinates.
///
/// This is the silhouette's own geometry, evaluated by the even-odd rule: it measures the
/// outline the layered chip is fitted to, not the colours painted inside it.
#[cfg_attr(not(test), allow(dead_code))]
pub fn inked(brush: &Brush, size: (f32, f32), at: (f32, f32)) -> bool {
    let loops = visuals::silhouette(brush.id);
    let side = art_side(size);
    let (ox, oy) = art_box(size);
    let centre = Vec2 {
        x: ox + side * 0.5,
        y: oy + side * 0.5,
    };
    let Some(fit) = fit_loops(loops, centre, side) else {
        return false;
    };
    // Invert the drawn transform: the point maps back into the shape's own frame.
    let y = fit.data_top - (fit.bottom - at.1) / fit.scale;
    let x = (at.0 - fit.box_cx) / fit.scale + fit.data_cx;
    let mut odd = false;
    for l in loops {
        let v = l.pts;
        for i in 0..v.len() {
            let a = v[i];
            let b = v[(i + 1) % v.len()];
            if (a.1 > y) != (b.1 > y) && x < ((b.0 - a.0) * (y - a.1)) / (b.1 - a.1) + a.0 {
                odd = !odd;
            }
        }
    }
    odd
}

/// Estimate the fraction of the tile the silhouette's outline covers, sampling cell centres.
#[cfg_attr(not(test), allow(dead_code))]
pub fn coverage(brush: &Brush, size: (f32, f32)) -> f32 {
    let (gw, gh) = (
        size.0.round().max(1.0) as usize,
        size.1.round().max(1.0) as usize,
    );
    let mut hit = 0usize;
    for gy in 0..gh {
        for gx in 0..gw {
            if inked(brush, size, (gx as f32 + 0.5, gy as f32 + 0.5)) {
                hit += 1;
            }
        }
    }
    hit as f32 / (gw * gh) as f32
}

#[cfg(test)]
#[path = "chip_tests.rs"]
mod tests;
