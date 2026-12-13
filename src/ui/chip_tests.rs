//! Chip tests: the interior draws a silhouette fitted to the tile, covering the reference's share
//! of it, and an unknown brush still falls back to a disc.

use super::*;
use crate::data::BRUSHES;
use crate::types::BrushId;
use rune::shape::Op;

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

/// The palette colour one of a brush's own layers is declared with.
fn layer_color(brush: &Brush, tag: &str) -> (f32, f32, f32) {
    visuals::layers_pose(brush.id, visuals::Pose::Rest)
        .iter()
        .find(|l| l.tag == tag)
        .unwrap_or_else(|| panic!("{} has no {tag} layer", brush.name))
        .color
}

/// Whether the shape fills anything with colour `c`.
fn filled_with(sh: &Shape, c: (f32, f32, f32)) -> bool {
    let near = |v: f32, w: f32| (v - w).abs() < 0.01;
    sh.ops.iter().any(|op| match op {
        Op::Fill { color, .. } | Op::FillCompound { color, .. } => {
            near(color.r, c.0) && near(color.g, c.1) && near(color.b, c.2)
        }
        _ => false,
    })
}

#[test]
fn a_bean_chip_draws_ink_rims_and_eye_layers() {
    let soldier = &BRUSHES[0];
    let sh = chip_shape(soldier, TILE);
    let ink = visuals::INK;
    let near = |v: f32, w: f32| (v - w).abs() < 0.01;
    let rims = sh
        .ops
        .iter()
        .filter(|op| match op {
            Op::Stroke { width, color, .. } => {
                *width > 0.0 && near(color.r, ink.0) && near(color.g, ink.1) && near(color.b, ink.2)
            }
            _ => false,
        })
        .count();
    assert!(rims >= 2, "the Soldier chip has only {rims} ink rims");
    for tag in ["eye", "pupil"] {
        let c = layer_color(soldier, tag);
        assert!(filled_with(&sh, c), "the {tag} layer is not drawn");
    }
}

#[test]
fn the_chip_tile_stays_white_behind_the_art() {
    let field = crate::ui::theme::palette().chip;
    for b in BRUSHES.iter().take(8) {
        match chip_shape(b, TILE).ops.first() {
            Some(Op::Rect { rect, color, .. }) => {
                assert_eq!(
                    *rect,
                    [0.0, 0.0, TILE.0, TILE.1],
                    "{} field is not the tile",
                    b.name
                );
                assert_eq!(*color, field, "{} field is not the chip white", b.name);
            }
            other => panic!("{} starts with {other:?}, not the white field", b.name),
        }
    }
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
        // Colourful brushes carry visible colour; near-neutral ones (Flamethrower, Ninja)
        // stay grey by design, as their reference chips do.
        if super::tint::hsl_saturation(b.color) >= 0.30 {
            assert!(mx - mn >= 0.20, "{} is still a grey blob at {c:?}", b.name);
        } else {
            assert!(mx - mn < 0.10, "{} paints {c:?}, not grey", b.name);
        }
        let s = super::tint::saturation(c);
        assert!(
            s <= super::tint::TINT_SATURATION_PAINTED + 0.01,
            "{} paints at {s}, over the reference saturation",
            b.name
        );
        if super::tint::hsl_saturation(b.color) >= 0.66 {
            assert!(
                (s - super::tint::TINT_SATURATION_PAINTED).abs() <= 0.01,
                "{} paints at {s}, want {}",
                b.name,
                super::tint::TINT_SATURATION_PAINTED
            );
        }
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

/// The layered chip preview lives in its own file: `DUMP_CHIPS=1` prints every Army chip as
/// ASCII with a colour legend.
#[path = "chip_preview_tests.rs"]
mod preview;
