//! A palette chip's interior: the brush's own silhouette, tinted, on white.
//!
//! The reference tile is a pale silhouette, not a filled swatch: about 16% of the tile carries
//! ink at roughly 13% saturation. So this draws `visuals::silhouette` at the tile's size in a
//! desaturated tint over the chip's white, and falls back to a plain tinted disc only when the
//! silhouette is empty.

mod tint;

pub use tint::STROKE_WEIGHT;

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

/// Draw a brush's silhouette centred in a square of `side`, at [`STROKE_WEIGHT`].
pub fn draw_silhouette(
    shape: &mut Shape,
    id: BrushId,
    centre: crate::types::Vec2,
    side: f32,
    ink: Color,
) {
    for st in visuals::silhouette(id) {
        let pts: Vec<[f32; 2]> = st
            .points
            .iter()
            .map(|p| [centre.x + (p.x - 0.5) * side, centre.y + (p.y - 0.5) * side])
            .collect();
        if pts.is_empty() {
            continue;
        }
        let width = (st.width * side * STROKE_WEIGHT).max(0.5);
        *shape = std::mem::take(shape).stroke(pts, width, ink);
    }
}

/// Estimate the fraction of the tile the silhouette's ink covers, by stamping the drawn
/// polylines into a one-pixel grid. This is the same geometry [`chip_shape`] draws.
pub fn coverage(brush: &Brush, size: (f32, f32)) -> f32 {
    let (w, h) = size;
    let (gw, gh) = (w.round().max(1.0) as usize, h.round().max(1.0) as usize);
    let mut grid = vec![false; gw * gh];
    let side = w.min(h) - 2.0 * crate::ui::theme::CHIP_INSET;
    let (ox, oy) = art_box(size);
    let centre = (ox + side * 0.5, oy + side * 0.5);
    let sil = visuals::silhouette(BrushId(brush.id.0));
    if sil.is_empty() {
        return 0.0;
    }
    for st in sil {
        let radius = (st.width * side * STROKE_WEIGHT * 0.5).max(0.5);
        let pts: Vec<(f32, f32)> = st
            .points
            .iter()
            .map(|p| (centre.0 + (p.x - 0.5) * side, centre.1 + (p.y - 0.5) * side))
            .collect();
        for seg in pts.windows(2) {
            let (dx, dy) = (seg[1].0 - seg[0].0, seg[1].1 - seg[0].1);
            let len = (dx * dx + dy * dy).sqrt();
            let steps = (len / 0.5).ceil().max(1.0) as usize;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                stamp(
                    &mut grid,
                    gw,
                    gh,
                    seg[0].0 + dx * t,
                    seg[0].1 + dy * t,
                    radius,
                );
            }
        }
        if pts.len() == 1 {
            stamp(&mut grid, gw, gh, pts[0].0, pts[0].1, radius);
        }
    }
    let hit = grid.iter().filter(|c| **c).count();
    hit as f32 / (gw * gh) as f32
}

fn stamp(grid: &mut [bool], gw: usize, gh: usize, x: f32, y: f32, r: f32) {
    let x0 = ((x - r).floor().max(0.0)) as usize;
    let x1 = ((x + r).ceil().min(gw as f32 - 1.0)).max(0.0) as usize;
    let y0 = ((y - r).floor().max(0.0)) as usize;
    let y1 = ((y + r).ceil().min(gh as f32 - 1.0)).max(0.0) as usize;
    for gy in y0..=y1 {
        for gx in x0..=x1 {
            let dx = gx as f32 + 0.5 - x;
            let dy = gy as f32 + 0.5 - y;
            if dx * dx + dy * dy <= r * r {
                grid[gy * gw + gx] = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::BRUSHES;

    const TILE: (f32, f32) = (crate::ui::theme::CHIP_W, crate::ui::theme::CHIP_H);

    #[test]
    fn the_old_solid_swatch_covered_44_percent() {
        // The defect this replaces: a 28x28 swatch on the old 40x44 tile.
        let old: f32 = 28.0 * 28.0 / (40.0 * 44.0);
        assert!((old - 0.445).abs() < 0.002, "old coverage {old}");
    }

    #[test]
    fn a_silhouette_covers_far_less_than_a_solid_swatch() {
        for b in BRUSHES.iter().take(8) {
            let c = coverage(b, TILE);
            assert!(c > 0.05, "{} covers only {c}", b.name);
            assert!(c < 0.30, "{} covers {c}, still a swatch", b.name);
        }
    }

    #[test]
    fn coverage_lands_at_the_reference_sixteen_percent() {
        let mean: f32 = BRUSHES
            .iter()
            .take(8)
            .map(|b| coverage(b, TILE))
            .sum::<f32>()
            / 8.0;
        assert!(
            (mean - 0.161).abs() < 0.02,
            "mean coverage {mean} is not the reference 0.161"
        );
    }

    #[test]
    fn every_brush_draws_a_non_empty_shape() {
        for b in BRUSHES {
            let sh = chip_shape(b, TILE);
            assert!(!sh.is_empty(), "{} draws nothing", b.name);
        }
    }

    #[test]
    fn an_unknown_brush_falls_back_without_panicking() {
        let ghost = Brush {
            id: BrushId(999),
            name: "Ghost",
            category: crate::types::BrushCategory::Army,
            kind: crate::types::BrushKind::Unit,
            color: (0.5, 0.2, 0.2),
            sprite_ref: None,
        };
        assert!(visuals::silhouette(ghost.id).is_empty());
        assert_eq!(coverage(&ghost, TILE), 0.0);
        assert!(!chip_shape(&ghost, TILE).is_empty(), "fallback must draw");
    }

    #[test]
    fn art_stays_inside_the_tile() {
        let (ox, oy) = art_box(TILE);
        let side = TILE.0.min(TILE.1) - 2.0 * crate::ui::theme::CHIP_INSET;
        assert!(ox >= 0.0 && oy >= 0.0);
        assert!(ox + side <= TILE.0 && oy + side <= TILE.1);
    }
}
