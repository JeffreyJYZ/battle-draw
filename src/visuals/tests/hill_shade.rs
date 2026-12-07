//! The hill's shading marks: grain dots at the shader's density, and a darker near side.
//!
//! `antHillBean` (`c3e6031.pretty.js:22213`) paints both as functions of position; each test
//! re-evaluates the formula independently and then reads the drawn `Shape` back.

use super::*;
use crate::types::Vec2;
use crate::visuals::hill_mound::{mound_loop, mound_sdf};
use crate::visuals::{DIRT, HillLook, draw_hill};

/// Every fill in a built shape, in paint order.
fn fills(sh: &rune::Shape) -> Vec<rune::Color> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            rune::shape::Op::FillCompound { color, .. } => Some(*color),
            _ => None,
        })
        .collect()
}

fn same(a: rune::Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 1e-4 && (a.g - b.1).abs() < 1e-4 && (a.b - b.2).abs() < 1e-4
}

#[test]
fn the_grain_grid_is_the_shaders() {
    // A grown mound: its tallest, so the most cells it can have.
    let hgt = 0.82;
    let drawn = grains(hgt, GRAIN_BUDGET);
    assert!(!drawn.is_empty(), "no grains at all");
    assert!(
        drawn.len() * GRAIN_POINTS <= GRAIN_BUDGET,
        "{} dots over the {GRAIN_BUDGET}-point budget",
        drawn.len()
    );
    // Re-count the shader's own cells over a box wider than the mound: the dark dot where the
    // cell's hash is past 0.86, the pale one below 0.1, both where the mound leaves them room.
    let (mut dark, mut light, mut cells) = (0usize, 0usize, 0usize);
    for cy in -20..10 {
        for cx in -20..20 {
            let cell = [cx as f32 + 0.5, cy as f32 + 0.5];
            let centre = [cell[0] / GRAIN_CELLS, cell[1] / GRAIN_CELLS];
            let grain = hill_hash([cx as f32, cy as f32]);
            if mound_sdf(centre, hgt) < -0.12 {
                cells += 1;
            }
            if grain > 0.86 && mound_sdf(centre, hgt) < -0.12 {
                dark += 1;
            } else if grain < 0.1
                && mound_sdf(
                    [(cell[0] - 0.2) / GRAIN_CELLS, (cell[1] - 0.2) / GRAIN_CELLS],
                    hgt,
                ) < -0.12
            {
                light += 1;
            }
        }
    }
    assert_eq!(
        drawn.iter().filter(|g| !g.light).count(),
        dark,
        "the dark grains are not one per qualifying cell"
    );
    assert_eq!(
        drawn.iter().filter(|g| g.light).count(),
        light,
        "the pale grains are not one per qualifying cell"
    );
    // The shader's thresholds are 14% of cells dark and 10% pale: a hash pinned at one value, or
    // a threshold read wrong, leaves this band.
    let f = |n: usize| n as f32 / cells as f32;
    assert!(
        (0.08..=0.20).contains(&f(dark)),
        "dark grains are {} of the cells",
        f(dark)
    );
    assert!(
        (0.04..=0.16).contains(&f(light)),
        "pale grains are {} of the cells",
        f(light)
    );
}

#[test]
fn the_near_side_is_the_band_outside_the_shading_ellipse() {
    // A low ring, a half-grown heap and a full one: the band exists at every size, and the ray
    // origin is inside the mound it casts from.
    for size in [0.0, 0.5, 1.0] {
        let hgt = 0.1 + 0.72 * size;
        let mound = mound_loop(hgt);
        assert!(!near_side(hgt, &mound).is_empty(), "no near side at {size}");
        assert!(
            mound_sdf([-0.1, -hgt * 0.7], hgt) < 0.0,
            "the shading ellipse's centre is outside the mound at {size}"
        );
    }
    let hgt = 0.82;
    let mound = mound_loop(hgt);
    let bands = near_side(hgt, &mound);
    assert!(!bands.is_empty(), "no near side");
    let c = [-0.1, -hgt * 0.7];
    let rad = [0.7, 0.32 + hgt * 0.5];
    let outside = |p: [f32; 2]| ((p[0] - c[0]) / rad[0]).powi(2) + ((p[1] - c[1]) / rad[1]).powi(2);
    let mut n = 0;
    for b in &bands {
        for p in b {
            assert!(
                mound_sdf(*p, hgt) < 0.05,
                "a near-side point left the mound: {p:?}"
            );
            assert!(
                outside(*p) >= 1.0 - 0.02,
                "a near-side point is inside the shading ellipse: {p:?}"
            );
            n += 1;
        }
    }
    assert!(n > 30, "the near side is only {n} points");
    // The ellipse's own centre is what the shader leaves unshaded.
    let centre = [c[0], c[1]];
    assert!(
        bands.iter().all(|b| !b.contains(&centre)),
        "the shaded band covers the ellipse's centre"
    );
}

#[test]
fn a_hill_draws_grains_and_a_near_side() {
    let mut sh = rune::Shape::new();
    draw_hill(
        &mut sh,
        Vec2 { x: 400.0, y: 400.0 },
        7.0,
        HillLook {
            size: 1.0,
            entrances: 0,
            wander: 0.0,
            burning: false,
        },
    );
    let f = fills(&sh);
    let count = |c: (f32, f32, f32)| f.iter().filter(|x| same(**x, c)).count();
    let dark = count(mix(DIRT, (0.0, 0.0, 0.0), 0.28));
    let pale = count(mix(DIRT, (1.0, 1.0, 1.0), 0.25));
    assert!(dark >= 5, "only {dark} dark grains were drawn");
    assert!(pale >= 3, "only {pale} pale grains were drawn");
    assert!(
        count(mix(DIRT, (0.0, 0.0, 0.0), 0.15)) >= 1,
        "no darker near side was drawn"
    );
}
