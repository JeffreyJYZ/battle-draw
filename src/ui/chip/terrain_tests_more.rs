//! Terrain chips, remaining kinds and cross-chip rules: barrel, tree, distinctness, the
//! reference colours against the unit tint, and the unchanged unit chip.

use super::super::tint::tint_srgb;
use super::raster::*;
use crate::data::BRUSHES;
use crate::types::Brush;
use crate::ui::chip::{chip_shape, chip_shape_for, sprite_shape};
use rune::shape::Op;

fn terrain(name: &str) -> &'static Brush {
    BRUSHES
        .iter()
        .find(|b| b.name == name)
        .unwrap_or_else(|| panic!("no brush {name}"))
}

fn chip_grid(name: &str) -> Vec<Option<Rgb>> {
    raster(
        &chip_shape(terrain(name), TILE),
        TILE.0 as usize,
        TILE.1 as usize,
        true,
    )
}

fn count(grid: &[Option<Rgb>], pred: impl Fn(Rgb) -> bool) -> usize {
    grid.iter()
        .filter(|c| c.map(|c| pred(c)).unwrap_or(false))
        .count()
}
#[test]
fn barrel_is_red_with_a_pale_hazard_mark() {
    let g = chip_grid("Barrel");
    let red = count(&g, |c| c.0 > 0.6 && c.0 > c.2 + 0.3);
    assert!(red > 80, "barrel has only {red} red pixels");
    let (w, _) = (TILE.0 as usize, TILE.1 as usize);
    let pale = g
        .iter()
        .enumerate()
        .filter(|(i, c)| {
            let (x, y) = ((*i % w) as f32, (*i / w) as f32);
            (15.0..27.0).contains(&x)
                && (14.0..27.0).contains(&y)
                && c.map(|c| c.0 > 0.9 && c.1 > 0.7 && c.2 < 0.5)
                    .unwrap_or(false)
        })
        .count();
    assert!(
        pale > 10,
        "hazard diamond has only {pale} pale pixels at the centre"
    );
}

#[test]
fn tree_is_green_canopy_over_a_brown_trunk() {
    let g = chip_grid("Tree");
    let green = count(&g, |c| c.1 > c.0 + 0.08 && c.1 > c.2 + 0.08);
    assert!(green > 80, "canopy has only {green} green pixels");
    let (w, h) = (TILE.0 as usize, TILE.1 as usize);
    let trunk = g
        .iter()
        .enumerate()
        .filter(|(i, c)| {
            *i / w > h * 2 / 3
                && c.map(|c| c.0 > c.1 && c.1 > c.2 && c.0 < 0.65)
                    .unwrap_or(false)
        })
        .count();
    assert!(
        trunk > 15,
        "trunk has only {trunk} brown pixels in the lower third"
    );
}

#[test]
fn no_two_terrain_chips_share_bounds_and_mean_colour() {
    let names = [
        "Wall",
        "Water",
        "Ice",
        "Mines",
        "Banana Peel",
        "Barrel",
        "Tree",
    ];
    let sigs: Vec<(f32, f32, Rgb)> = names
        .iter()
        .map(|n| {
            let g = chip_grid(n);
            let (_, _, bw, bh) = bbox(&g, g.len() / TILE.1 as usize, TILE.1 as usize);
            let (mut r, mut gg, mut b, mut n) = (0.0, 0.0, 0.0, 0usize);
            for c in g.iter().flatten() {
                r += c.0;
                gg += c.1;
                b += c.2;
                n += 1;
            }
            (bw, bh, (r / n as f32, gg / n as f32, b / n as f32))
        })
        .collect();
    for i in 0..sigs.len() {
        for j in i + 1..sigs.len() {
            let (a, b) = (&sigs[i], &sigs[j]);
            let dc = ((a.2.0 - b.2.0).powi(2) + (a.2.1 - b.2.1).powi(2) + (a.2.2 - b.2.2).powi(2))
                .sqrt();
            let same = (a.0 - b.0).abs() <= 2.0 && (a.1 - b.1).abs() <= 2.0 && dc <= 0.08;
            assert!(
                !same,
                "{} and {} share bounds and mean colour",
                names[i], names[j]
            );
        }
    }
}

#[test]
fn terrain_colours_are_the_reference_ones_not_the_unit_tint() {
    // A grey brush through the unit tint comes out red; the wall chip must stay grey.
    let wall = sprite_shape(terrain("Wall"), 20.0);
    let (_, c, _) = fills_from(&wall, false)[0];
    let spread = c.0.max(c.1).max(c.2) - c.0.min(c.1).min(c.2);
    assert!(spread < 0.08, "sprite wall fill {c:?} is not grey");
    let barrel = sprite_shape(terrain("Barrel"), 20.0);
    let (_, bc, _) = fills_from(&barrel, false)[0];
    let tinted = tint_srgb(terrain("Barrel").color);
    assert!(
        (bc.0 - tinted.0).abs() > 0.08 || (bc.1 - tinted.1).abs() > 0.08,
        "barrel sprite took the unit tint {tinted:?}"
    );
    // The selected pale field still applies to a terrain chip.
    let sh = chip_shape_for(terrain("Barrel"), TILE, true);
    match sh.ops.first() {
        Some(Op::Rect { color, .. }) => {
            assert_eq!(*color, crate::ui::theme::palette().chip_selected)
        }
        other => panic!("selected terrain field is {other:?}"),
    }
}

#[test]
fn a_unit_chip_is_unchanged() {
    // Before this painter the Soldier preview raster measured 26x24 ink pixels (its stroke
    // reach adds 0.5px, this raster's does not); the unit path is untouched, so 24x24 here.
    let g = raster(
        &chip_shape(terrain("Soldier"), TILE),
        TILE.0 as usize,
        TILE.1 as usize,
        true,
    );
    let (_, _, bw, bh) = bbox(&g, TILE.0 as usize, TILE.1 as usize);
    assert!(
        (23.0..=25.0).contains(&bw) && (23.0..=25.0).contains(&bh),
        "Soldier ink {bw}x{bh} moved off 24x24"
    );
}
