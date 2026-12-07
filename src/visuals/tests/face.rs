//! The face channels drawn: a risen unit's milky eye, and the Giant's chomp and eye
//! growth on the raw meal fraction (`c3e6031.pretty.js:22213`).
//!
//! Each test reads the built `Shape` back, so it holds what was drawn rather than the
//! formula that fed it.

use super::layers_fixture::{draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// The eye disc's colour as the geometry file drew it (`IVORY`).
const IVORY: (f32, f32, f32) = (0.984, 0.98, 0.965);

fn moved(brush: u32, m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
}

/// Whether any fill is drawn in `c`.
fn has(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| same((x.r, x.g, x.b), c))
}

/// The points of the first fill drawn in `c`.
fn fill_of(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> Vec<[f32; 2]> {
    f.iter()
        .find(|(x, _)| same((x.r, x.g, x.b), c))
        .map(|(_, p)| p.clone())
        .unwrap_or_else(|| panic!("no fill in {c:?}"))
}

#[test]
fn a_risen_unit_draws_the_milky_eye() {
    for brush in [BRUSH_BOAR, BRUSH_GIANT] {
        let living = moved(brush, Motion::REST);
        let risen = moved(
            brush,
            Motion {
                undead: true,
                ..Motion::REST
            },
        );
        assert!(
            !has(&living, UNDEAD_EYE),
            "brush {brush} drew a milky eye on a living unit"
        );
        assert!(
            has(&risen, UNDEAD_EYE),
            "brush {brush} kept its living eye once risen"
        );
    }
    // The shader tests `angry > 0.5 && !undead`: a risen boar's pupil never reddens.
    let angry = Motion {
        undead: true,
        angry: 1.0,
        ..Motion::REST
    };
    assert!(
        !has(&moved(BRUSH_BOAR, angry), ANGRY_EYE),
        "a risen boar's eye reddened"
    );
}

#[test]
fn the_giant_chomps_and_grows_its_eye_on_the_raw_meal() {
    let at = |eat: f32| Motion {
        eating: 1.0,
        eat,
        ..Motion::REST
    };
    // Both past the 0.2 ramp, so `eating` is 1 at each and only the raw fraction differs.
    let (a, b) = (at(0.3), at(0.4));
    assert_eq!(a.eating, b.eating);
    assert_ne!(
        fill_of(&moved(BRUSH_GIANT, a), MAW),
        fill_of(&moved(BRUSH_GIANT, b), MAW),
        "two raw meals drew one maw: the chomp never ran"
    );
    assert_ne!(
        fill_of(&moved(BRUSH_GIANT, a), IVORY),
        fill_of(&moved(BRUSH_GIANT, b), IVORY),
        "the eye disc did not grow with the meal"
    );
}
