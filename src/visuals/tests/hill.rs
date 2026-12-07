//! The hill prop, drawn: the mound grows with its colony's size, chars when it burns, and keeps
//! its hole on top of it.
//!
//! Each test reads the built `Shape` back, so it holds what is drawn rather than the formula that
//! fed it (`antHillBean`, `c3e6031.pretty.js:22213`).

use super::*;
use crate::types::Vec2;

/// A hill's built shape, drawn at a fixed spot.
fn hill(size: f32, burning: bool) -> rune::Shape {
    hill_at(size, 0, burning)
}

/// A hill with a chosen entrance count, drawn at a fixed spot.
fn hill_at(size: f32, entrances: u8, burning: bool) -> rune::Shape {
    let mut sh = rune::Shape::new();
    draw_hill(
        &mut sh,
        Vec2 { x: 400.0, y: 400.0 },
        7.0,
        HillLook {
            size,
            entrances,
            burning,
        },
    );
    sh
}

/// Every fill in a built shape, in paint order, as `(colour, points)`.
fn fills(sh: &rune::Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    let mut out = Vec::new();
    for op in &sh.ops {
        if let rune::shape::Op::FillCompound {
            contours, color, ..
        } = op
        {
            out.push((*color, contours.iter().flatten().copied().collect()));
        }
    }
    out
}

/// A bounding box as `(x0, y0, x1, y1)`.
fn bbox(pts: &[[f32; 2]]) -> (f32, f32, f32, f32) {
    let (mut x0, mut x1) = (f32::MAX, f32::MIN);
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    (x0, y0, x1, y1)
}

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
fn a_burning_hill_is_charred() {
    let (plain, burnt) = (fills(&hill(1.0, false)), fills(&hill(1.0, true)));
    // The same parts are drawn either way, in the same order: mound, hole ring, dark eye, cap.
    assert_eq!(plain.len(), 4, "the hill's parts changed");
    assert_eq!(plain.len(), burnt.len(), "burning changed the parts drawn");
    let sum = |c: &rune::Color| c.r + c.g + c.b;
    // The dirt-derived parts char (`dirt = mix(base, (0.2,0.15,0.12), 0.5)`): the mound, its cap
    // and the hole's ring. The dark inside the hole is a constant in the shader, not a dirt mix.
    for i in [0usize, 1, 2] {
        assert!(
            sum(&burnt[i].0) < sum(&plain[i].0) - 0.1,
            "part {i} did not char: {:?} against {:?}",
            burnt[i].0,
            plain[i].0
        );
    }
    assert_eq!(
        (burnt[3].0.r, burnt[3].0.g, burnt[3].0.b),
        (plain[3].0.r, plain[3].0.g, plain[3].0.b),
        "the hole's dark inside changed with burning"
    );
    // And it is the shader's own mix: half-way to `vec3(0.2, 0.15, 0.12)`, not a guessed shade.
    let c = burnt[0].0;
    let want = |a: f32, ch: f32| a + (ch - a) * 0.5;
    assert!(
        (c.r - want(DIRT.0, CHAR.0)).abs() < 1e-4 && (c.b - want(DIRT.2, CHAR.2)).abs() < 1e-4,
        "burnt dirt {:?} is not mix(base, char, 0.5)",
        (c.r, c.g, c.b)
    );
}

#[test]
fn the_hole_sits_on_top_of_the_mound() {
    for size in [0.0, 0.5, 1.0] {
        // In the shader's paint order: the mound, its crown's cap, the hole's ring, its dark eye.
        let f = fills(&hill(size, false));
        assert!(f.len() >= 4, "the hill drew {} parts", f.len());
        let (_, my0, _, my1) = bbox(&f[0].1);
        let (_, ry0, _, ry1) = bbox(&f[2].1);
        // The hole's ring is inside the mound's box and above its middle.
        assert!(
            ry0 >= my0 - 0.1 && ry1 <= my1 + 0.1,
            "the hole left the mound"
        );
        assert!(
            (ry0 + ry1) * 0.5 < (my0 + my1) * 0.5,
            "at size {size} the hole is not on the upper half of the mound"
        );
        // The dark eye is inside the hole's ring.
        let (_, ey0, _, ey1) = bbox(&f[3].1);
        assert!(
            ey0 >= ry0 - 0.1 && ey1 <= ry1 + 0.1,
            "the eye left the hole"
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
