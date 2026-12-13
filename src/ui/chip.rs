//! A palette chip's interior: the brush's own layered unit drawing on white, not a filled swatch
//! (the reference tile is about 16% ink). Body in the brush's tinted hue, kit/eyes in their own
//! palette; a plain tinted disc only when the silhouette is empty. See `tint.rs` for the hue.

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

/// The rectangle a chip silhouette may span: the full tile width inside the border, so a wide
/// silhouette's width can overhang the square art box, by the art box's height.
fn fit_box(size: (f32, f32)) -> (f32, f32) {
    ((size.0 - 2.0 * SELECTED_BORDER).max(1.0), art_side(size))
}

/// The chip's interior as a shape: white field, then the brush's layered unit at `size`.
pub fn chip_shape(brush: &Brush, size: (f32, f32)) -> Shape {
    chip_shape_for(brush, size, false)
}

/// Interior for a chosen or unchosen brush. Chosen copies the reference tile (`ref-04-terrain.png`):
/// a rounded pale `chip_selected` field inset by the border, so the chip's border ring stays visible.
pub fn chip_shape_for(brush: &Brush, size: (f32, f32), selected: bool) -> Shape {
    let p = crate::ui::theme::palette();
    let mut sh = Shape::new().view_box(size.0, size.1);
    sh = if selected {
        let i = SELECTED_BORDER;
        let r = (crate::ui::theme::CHIP_RADIUS - i).max(0.0);
        let wh = [(size.0 - 2.0 * i).max(1.0), (size.1 - 2.0 * i).max(1.0)];
        sh.rounded_rect([i, i, wh[0], wh[1]], r, p.chip_selected)
    } else {
        sh.rect([0.0, 0.0, size.0, size.1], p.chip)
    };
    let side = art_side(size);
    let (ox, oy) = art_box(size);
    let centre = Vec2 {
        x: ox + side * 0.5,
        y: oy + side * 0.5,
    };
    if visuals::silhouette(brush.id).is_empty() {
        // Fallback: one tinted disc, still far short of a full-tile swatch.
        let q = side * 0.25;
        return sh.rounded_rect(
            [ox + q, oy + q, side * 0.5, side * 0.5],
            q,
            tint(brush.color),
        );
    }
    unit::draw(&mut sh, brush, centre, fit_box(size), tint(brush.color));
    sh
}

/// A brush's unit drawing on its own, with no chip field: the same layered art the chip paints,
/// fitted into a `size`-sided square, so surfaces showing the brush can never disagree.
pub fn sprite_shape(brush: &Brush, size: f32) -> Shape {
    let side = size.max(1.0);
    let centre = Vec2 {
        x: side * 0.5,
        y: side * 0.5,
    };
    let mut sh = Shape::new().view_box(side, side);
    if visuals::silhouette(brush.id).is_empty() {
        let q = side * 0.25;
        return sh.rounded_rect([q, q, side * 0.5, side * 0.5], q, tint(brush.color));
    }
    unit::draw(&mut sh, brush, centre, (side, side), tint(brush.color));
    sh
}

/// How much of the chip's square the fitted silhouette spans. Chosen so the drawn outline lands
/// on the reference tile's 16.1% coverage: a filled shape reaches it by size.
pub const FIT: f32 = 0.78;

/// Selected border width: field inset by this so the element's `chip_selected_border` ring shows.
const SELECTED_BORDER: f32 = 2.0;
/// Aspect above which a silhouette is contained by height, width overhanging the square art box.
const WIDE_ASPECT: f32 = 1.25;
/// Fraction of usable width a wide silhouette may span at most, so the overhang stays in the tile.
const WIDE_WIDTH_FIT: f32 = 0.98;

/// The drawn transform of a silhouette inside a chip: uniform scale to the fitted box, centred
/// on the box's x, its feet on the box's baseline.
struct Fit {
    scale: f32,
    data_cx: f32,
    box_cx: f32,
    bottom: f32,
    data_top: f32,
}

/// Fit `loops` into `box_size` at `centre`. Narrow keeps the old `max` fit; wide is contained by
/// height (`FIT` of box height), width overhanging the square art box, capped by the box width.
fn fit_loops(loops: &[visuals::Loop], centre: Vec2, box_size: (f32, f32)) -> Option<Fit> {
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
    let (bw, bh) = (box_size.0.max(1.0), box_size.1.max(1.0));
    let scale = if w / h > WIDE_ASPECT {
        (bh * FIT / h).min(bw * WIDE_WIDTH_FIT / w)
    } else {
        bw.min(bh) * FIT / w.max(h)
    };
    Some(Fit {
        scale,
        data_cx: (x0 + x1) * 0.5,
        box_cx: centre.x,
        bottom: centre.y + bh * 0.5,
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
    let Some(fit) = fit_loops(loops, centre, fit_box(size)) else {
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

#[cfg(test)]
#[path = "chip_selection_tests.rs"]
mod selection_tests;
