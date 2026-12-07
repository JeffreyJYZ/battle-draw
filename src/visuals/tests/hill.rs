//! The hill prop's mound: it grows with its colony's size, and its ink and scale are the shader's.
//!
//! Each test reads the built `Shape` back, so it holds what is drawn rather than the formula that
//! fed it (`antHillBean`, `c3e6031.pretty.js:22213`). The parts painted over the mound are in
//! `tests/hill_parts.rs`, its grains and near side in `tests/hill_shade.rs`.

use super::hill_fixture::*;
use super::*;

#[test]
fn the_mound_grows_with_its_colony() {
    // `hgt = 0.1 + 0.72 s`: a tall heap once the colony is grown, a low ring when it is new.
    let heights: Vec<f32> = [0.0, 0.25, 0.5, 0.75, 1.0]
        .into_iter()
        .map(|s| {
            let (_, y0, _, y1) = bbox(&fills(&hill(s, false))[0].1);
            y1 - y0
        })
        .collect();
    for w in heights.windows(2) {
        assert!(
            w[1] > w[0] + 0.05,
            "the mound stopped growing: heights {heights:?}"
        );
    }
    // The whole mound is the foot plus the cone, and the cone rises the full 0.72 radii, so a
    // grown hill is well over a radius taller than a new one.
    let grew = heights[4] - heights[0];
    assert!(
        grew > 0.72 * 3.5 * 0.5,
        "a grown mound is only {grew} points taller than a new one"
    );
    // Its foot is the same ellipse at every size: the mound grows up, not out. (The smooth union
    // with the cone rounds the foot a little, so it can sit a fraction of a radius past 2.)
    let (sx0, _, sx1, _) = bbox(&fills(&hill(0.0, false))[0].1);
    let (bx0, _, bx1, _) = bbox(&fills(&hill(1.0, false))[0].1);
    for w in [sx1 - sx0, bx1 - bx0] {
        assert!(
            (w - 7.0).abs() < 0.7,
            "the mound's foot is {w} points across, not the 7 of a 2-radii ellipse"
        );
    }
}

#[test]
fn the_mound_is_inked_round_its_loop() {
    let sh = hill(1.0, false);
    let rims: Vec<(f32, rune::Color)> = sh
        .ops
        .iter()
        .filter_map(|op| match op {
            rune::shape::Op::Stroke { width, color, .. } => Some((*width, *color)),
            _ => None,
        })
        .collect();
    assert!(!rims.is_empty(), "the hill drew no ink rim");
    assert!(
        rims.iter().all(|(w, c)| *w > 0.3
            && (c.r - INK.0).abs() < 0.01
            && (c.g - INK.1).abs() < 0.01
            && (c.b - INK.2).abs() < 0.01),
        "a rim is not the shader's ink: {:?}",
        rims.first()
    );
}

#[test]
fn one_body_radius_is_half_the_hills_radius() {
    // The unit quad spans ±3 body radii and is `3 * radius` wide (`src/battle/field.rs`), so a
    // hill of radius 7 is drawn at 3.5 points per body radius. The foot ellipse is 2 radii across,
    // so the mound is about 7 points wide at its foot.
    let f = fills(&hill(1.0, false));
    let (x0, _, x1, _) = bbox(&f[0].1);
    assert!(
        (x1 - x0 - 7.0).abs() < 0.3,
        "the mound's foot is {} points across, not 7",
        x1 - x0
    );
}
