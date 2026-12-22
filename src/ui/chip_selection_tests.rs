//! Selected-chip field and wide-silhouette fit, driven by the real chip builder.

use super::*;
use crate::data::BRUSHES;
use rune::shape::Op;

const TILE: (f32, f32) = (crate::ui::theme::CHIP_W, crate::ui::theme::CHIP_H);

/// The first painted field of a chip shape built for `selected`.
fn field(brush: &Brush, selected: bool) -> ([f32; 4], f32, rune::Color) {
    let sh = chip_shape_for(brush, TILE, selected);
    match sh.ops.first() {
        Some(Op::Rect {
            rect,
            radius,
            color,
        }) => (*rect, *radius, *color),
        other => panic!("chip field is {other:?}, not a rect"),
    }
}

#[test]
fn the_selected_chip_paints_a_pale_rounded_field_its_neighbours_do_not() {
    let p = crate::ui::theme::palette();
    let tab = crate::ui::palette::brushes_for_tab(0);
    let (rect, radius, color) = field(tab[0], true);
    assert_eq!(color, p.chip_selected, "selected field fill");
    assert_eq!(
        rect,
        [2.0, 2.0, TILE.0 - 4.0, TILE.1 - 4.0],
        "inset by the border"
    );
    let want_radius = crate::ui::theme::CHIP_RADIUS - 2.0;
    assert_eq!(radius, want_radius, "concentric with the chip radius");
    for neighbour in &tab[1..] {
        let (nrect, nradius, ncolor) = field(neighbour, false);
        assert_eq!(ncolor, p.chip, "{} unselected field", neighbour.name);
        assert_eq!(
            nrect,
            [0.0, 0.0, TILE.0, TILE.1],
            "{} unselected rect",
            neighbour.name
        );
        assert_eq!(nradius, 0.0, "{} unselected radius", neighbour.name);
        assert_ne!(
            ncolor, color,
            "{} matches the selected fill",
            neighbour.name
        );
    }
    // Same brush, unselected: the old plain white tile, exactly.
    let (_, _, plain) = field(tab[0], false);
    assert_eq!(plain, p.chip);
}

/// Painted silhouette height in tile points, from the inked outline the builder fits to.
fn painted_height(brush: &Brush) -> f32 {
    let (mut top, mut bottom) = (f32::MAX, f32::MIN);
    let mut gy = 0.5;
    while gy < TILE.1 {
        let mut gx = 0.5;
        while gx < TILE.0 {
            if inked(brush, TILE, (gx, gy)) {
                top = top.min(gy);
                bottom = bottom.max(gy);
            }
            gx += 1.0;
        }
        gy += 1.0;
    }
    if bottom < top { 0.0 } else { bottom - top }
}

fn brush(name: &str) -> &'static Brush {
    BRUSHES
        .iter()
        .find(|b| b.name == name)
        .unwrap_or_else(|| panic!("no brush {name}"))
}

#[test]
fn wide_silhouettes_keep_their_height_inside_the_chip() {
    let side = art_side(TILE);
    // (brush, minimum painted height as a fraction of the art side) — the old max-dimension fit
    // gave Snake 0.27, Alligator 0.31, Dragon 0.41, Cavalry 0.48, Cheetah 0.54.
    for (name, frac) in [
        ("Snake", 0.40),
        ("Alligator", 0.46),
        ("Dragon", 0.55),
        ("Cavalry", 0.65),
        ("Cheetah", 0.65),
    ] {
        let h = painted_height(brush(name));
        assert!(
            h >= frac * side,
            "{name} painted height {h} is under {frac} of the {side} art side"
        );
        assert!(h <= side, "{name} painted height {h} exceeds the art side");
    }
}

#[test]
fn narrow_figures_keep_the_old_fit() {
    // Soldier (aspect 1.06) sits as before: about FIT of the side tall, not stretched by height.
    let side = art_side(TILE);
    let h = painted_height(brush("Soldier"));
    assert!(
        h > 0.65 * side && h < 0.80 * side,
        "Soldier painted height {h} moved off the old fit"
    );
}
