//! Chip tests: the interior draws a silhouette fitted to the tile, covering the reference's share
//! of it, and an unknown brush still falls back to a disc.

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
        assert!(c < 0.45, "{} covers {c}, still a swatch", b.name);
    }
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
