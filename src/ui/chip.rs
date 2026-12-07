//! A palette chip's interior: the brush's own silhouette, tinted, on white.
//!
//! The reference tile is a pale silhouette, not a filled swatch: about 16% of the tile carries ink
//! at roughly 13% saturation. So this draws `visuals::draw_silhouette` at the tile's size in a
//! desaturated tint over the chip's white, and falls back to a plain tinted disc only when the
//! silhouette is empty.

mod tint;

use crate::types::{Brush, BrushId};
use crate::visuals;
use rune::{Color, Shape};
use tint::tint;

/// The square the silhouette occupies inside a chip of `size`, centred and inset.
pub fn art_box(size: (f32, f32)) -> (f32, f32) {
    let side = size.0.min(size.1) - 2.0 * crate::ui::theme::CHIP_INSET;
    let side = side.max(1.0);
    ((size.0 - side) * 0.5, (size.1 - side) * 0.5)
}

/// The chip's interior as a shape: white field, then the tinted silhouette at `size`.
pub fn chip_shape(brush: &Brush, size: (f32, f32)) -> Shape {
    let field = crate::ui::theme::palette().chip;
    let mut sh = Shape::new()
        .view_box(size.0, size.1)
        .rect([0.0, 0.0, size.0, size.1], field);
    let (ox, oy) = art_box(size);
    let side = size.0.min(size.1) - 2.0 * crate::ui::theme::CHIP_INSET;
    let centre = crate::types::Vec2 {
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
    draw_silhouette(&mut sh, brush.id, centre, side, tint(brush.color));
    sh
}

/// How much of the chip's square the fitted silhouette spans. Chosen so the drawn ink lands on the
/// reference tile's 16.1% coverage: the old stroke-and-fatten approach needed a `STROKE_WEIGHT` to
/// reach it, a filled shape reaches it by size.
pub const FIT: f32 = 0.78;

/// Draw a brush's silhouette in a chip: filled, fitted to the tile so the brush reads at the tile's
/// size whatever its own proportions (a snake stays low and wide, a giant tall, but both fill the
/// box), its feet on the square's baseline.
pub fn draw_silhouette(
    shape: &mut Shape,
    id: BrushId,
    centre: crate::types::Vec2,
    side: f32,
    ink: Color,
) {
    let loops = visuals::silhouette(id);
    if loops.is_empty() {
        return;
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
        return;
    }
    let box_side = side * FIT;
    let scale = box_side / w.max(h);
    let cx_data = (x0 + x1) * 0.5;
    let bottom = centre.y + side * 0.5;
    let mut path = rune::shape::Path::new();
    let mut any = false;
    for l in loops {
        let mut first = true;
        for &(x, y) in l.pts {
            let px = centre.x + (x - cx_data) * scale;
            let py = bottom - (y1 - y) * scale;
            if first {
                path = path.move_to([px, py]);
                first = false;
            } else {
                path = path.line_to([px, py]);
            }
        }
        if l.pts.len() >= 3 {
            path = path.close();
            any = true;
        }
    }
    if any {
        *shape = std::mem::take(shape).fill_path_with(&path, rune::shape::FillRule::EvenOdd, ink);
    }
}

/// Estimate the fraction of the tile the silhouette's ink covers, by testing tile centres against
/// the drawn loops under the even-odd rule. This is the same geometry [`chip_shape`] draws: the
/// shape fitted to the square, its feet on the baseline.
#[cfg_attr(not(test), allow(dead_code))]
pub fn coverage(brush: &Brush, size: (f32, f32)) -> f32 {
    let (w, h) = size;
    let (gw, gh) = (w.round().max(1.0) as usize, h.round().max(1.0) as usize);
    let side = w.min(h) - 2.0 * crate::ui::theme::CHIP_INSET;
    let (ox, oy) = art_box(size);
    let centre = (ox + side * 0.5, oy + side * 0.5);
    let id = BrushId(brush.id.0);
    let loops = visuals::silhouette(id);
    if loops.is_empty() {
        return 0.0;
    }
    let (mut x0, mut x1, mut y1) = (f32::MAX, f32::MIN, f32::MIN);
    for l in loops {
        for &(x, y) in l.pts {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    let span = (x1 - x0).max(0.0);
    let scale = if span > 0.0 { (side * FIT) / span } else { 1.0 };
    let cx_data = (x0 + x1) * 0.5;
    let bottom = centre.1 + side * 0.5;
    // Invert the drawn transform: a tile centre maps back into the shape's own frame.
    let mut hit = 0usize;
    for gy in 0..gh {
        let y = y1 - (bottom - (gy as f32 + 0.5)) / scale;
        for gx in 0..gw {
            let x = (gx as f32 + 0.5 - centre.0) / scale + cx_data;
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
            if odd {
                hit += 1;
            }
        }
    }
    hit as f32 / (gw * gh) as f32
}

#[cfg(test)]
#[path = "chip_tests.rs"]
mod tests;
