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

#[test]
fn the_tile_is_white_and_every_chip_carries_visible_colour() {
    // The field is the white tile; only the silhouette ink is coloured.
    assert_eq!(
        crate::ui::theme::palette().chip.hex(),
        "#ffffffff",
        "the chip field must stay white"
    );
    for b in BRUSHES.iter().take(8) {
        let c = super::tint::tint_srgb(b.color);
        let (mx, mn) = (c.0.max(c.1).max(c.2), c.0.min(c.1).min(c.2));
        assert!(mx - mn >= 0.20, "{} is still a grey blob at {c:?}", b.name);
        let s = super::tint::saturation(c);
        assert!(
            (s - super::tint::TINT_SATURATION_PAINTED).abs() <= 0.01,
            "{} paints at {s}, want {}",
            b.name,
            super::tint::TINT_SATURATION_PAINTED
        );
    }
}

#[test]
fn chips_with_different_brush_hues_tint_to_different_hues() {
    let army = &BRUSHES[..8];
    for i in 0..army.len() {
        for j in i + 1..army.len() {
            let (a, b) = (&army[i], &army[j]);
            if super::tint::hue_distance(super::tint::hue(a.color), super::tint::hue(b.color))
                <= 0.05
            {
                continue;
            }
            let ta = super::tint::tint_srgb(a.color);
            let tb = super::tint::tint_srgb(b.color);
            let d = super::tint::hue_distance(super::tint::hue(ta), super::tint::hue(tb));
            assert!(
                d > 0.05,
                "{} and {} collapsed to one hue ({d})",
                a.name,
                b.name
            );
        }
    }
}

/// Prints each Army chip as ASCII when `DUMP_CHIPS=1`, so a lane that cannot see images can
/// still read the silhouettes it is shipping.
#[test]
fn chip_previews_are_ascii_on_demand() {
    if std::env::var("DUMP_CHIPS").as_deref() != Ok("1") {
        return;
    }
    for b in BRUSHES.iter().take(8) {
        let c = super::tint::tint_srgb(b.color);
        eprintln!(
            "{} tint #{:02x}{:02x}{:02x} coverage {:.3}",
            b.name,
            (c.0 * 255.0).round() as u8,
            (c.1 * 255.0).round() as u8,
            (c.2 * 255.0).round() as u8,
            coverage(b, TILE)
        );
        for gy in 0..TILE.1 as usize {
            let mut line = String::new();
            for gx in 0..TILE.0 as usize {
                line.push(if inked(b, TILE, (gx as f32 + 0.5, gy as f32 + 0.5)) {
                    '#'
                } else {
                    '.'
                });
            }
            eprintln!("{line}");
        }
    }
}
