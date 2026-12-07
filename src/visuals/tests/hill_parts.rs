//! The hill's painted parts: its dirt chars when it burns, and its hole sits on the mound's top.
//!
//! Split from `tests/hill.rs` so the mound's own shape and the parts painted over it stay two
//! readable files. Each test reads the built `Shape` back (`antHillBean`, `c3e6031.pretty.js:22213`).

use super::hill_fixture::*;
use super::*;

#[test]
fn a_burning_hill_is_charred() {
    let (plain, burnt) = (fills(&hill(1.0, false)), fills(&hill(1.0, true)));
    // The same parts are drawn either way, in the same order.
    assert!(plain.len() >= 4, "the hill's parts changed");
    assert_eq!(plain.len(), burnt.len(), "burning changed the parts drawn");
    let sum = |c: &rune::Color| c.r + c.g + c.b;
    let dark = |c: &rune::Color| {
        (c.r - HOLE_DARK.0).abs() < 1e-4
            && (c.g - HOLE_DARK.1).abs() < 1e-4
            && (c.b - HOLE_DARK.2).abs() < 1e-4
    };
    // Every dirt-derived part chars (`dirt = mix(base, (0.2,0.15,0.12), 0.5)`): the mound, its
    // near side and cap, the grains, the hole's ring, the entrance lips. The dark inside a hole
    // is a constant in the shader, not a dirt mix.
    for (a, b) in plain.iter().zip(&burnt) {
        if dark(&a.0) {
            assert_eq!(
                (a.0.r, a.0.g, a.0.b),
                (b.0.r, b.0.g, b.0.b),
                "the hole's dark inside changed with burning"
            );
        } else {
            assert!(
                sum(&b.0) < sum(&a.0) - 0.05,
                "a part did not char: {:?} against {:?}",
                b.0,
                a.0
            );
        }
    }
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
    let same = |c: rune::Color, want: (f32, f32, f32)| {
        (c.r - want.0).abs() < 1e-4 && (c.g - want.1).abs() < 1e-4 && (c.b - want.2).abs() < 1e-4
    };
    for size in [0.0, 0.5, 1.0] {
        let f = fills(&hill(size, false));
        assert!(f.len() >= 4, "the hill drew {} parts", f.len());
        let (_, my0, _, my1) = bbox(&f[0].1);
        // The hole's ring is the dirt mix the shader gives it, and the eye its dark inside.
        let ring = f
            .iter()
            .find(|(c, _)| same(*c, super::hill_shade::mix(DIRT, (1.0, 1.0, 1.0), 0.1)))
            .expect("no hole ring")
            .1
            .clone();
        let eye = f
            .iter()
            .find(|(c, _)| same(*c, HOLE_DARK))
            .expect("no dark eye")
            .1
            .clone();
        let (_, ry0, _, ry1) = bbox(&ring);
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
        let (_, ey0, _, ey1) = bbox(&eye);
        assert!(
            ey0 >= ry0 - 0.1 && ey1 <= ry1 + 0.1,
            "the eye left the hole"
        );
    }
}
