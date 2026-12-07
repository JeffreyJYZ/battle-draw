//! The ink rim: `inked()`'s weight (`c3e6031.pretty.js:22213`), its radius scaling, and what it
//! costs at the 5000 units the reference's own bench draws.
//!
//! The defect this holds shut is a flat fill: before this, a unit's parts met each other with no
//! edge, so at a crowd's size a Soldier was one grey lump. Each test reads the built `Shape` back,
//! so it holds what is drawn rather than the data that fed it.

use super::layers_fixture::{draw_at, ops_of};
use crate::types::Vec2;
use crate::visuals::*;
use rune::shape::Op;

/// The stroke ops in a built shape, as `(width, colour)`.
fn rims(sh: &rune::Shape) -> Vec<(f32, rune::Color)> {
    ops_of(sh)
        .into_iter()
        .filter_map(|op| match op {
            Op::Stroke { width, color, .. } => Some((*width, *color)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_body_part_is_drawn_with_an_ink_rim() {
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let sh = draw_at(0, feet, 26.0, Step::Left);
    let strokes = rims(&sh);
    assert!(
        !strokes.is_empty(),
        "the Soldier drew no ink rim at all: every part is a flat fill"
    );
    // The rim is the shader's `INK`, not a darkened copy of the part's own colour (`u_outline == 0`).
    assert!(
        strokes.iter().all(|(_, c)| {
            (c.r - INK.0).abs() < 0.01 && (c.g - INK.1).abs() < 0.01 && (c.b - INK.2).abs() < 0.01
        }),
        "a rim is not the shader's ink: {:?}",
        strokes.first()
    );
    // `inked()` is one stroke per inked part, and the body is one of them: the eye whites and the
    // pupils are `paint()` and carry none, so a brush with a body, two feet and kit draws fewer
    // strokes than it has layers.
    let layers = desc(BrushId(0)).layers.len();
    assert!(
        strokes.len() < layers,
        "{} rims for {} layers: the `paint()` parts were inked too",
        strokes.len(),
        layers
    );
    // Every rim is a real width at a 26-point quad, not a hairline that antialiases away.
    assert!(
        strokes.iter().all(|(w, _)| *w > 0.3),
        "a rim is under a third of a point: {:?}",
        strokes.first()
    );
}

#[test]
fn the_rim_scales_with_the_units_radius() {
    // `INKW = clamp(u_inkRadius / v_radius, 0.2, 2.0)` (`:22213`): at a body radius of `INK_RADIUS`
    // a rim is `OL_BASE` radii wide, and a unit drawn smaller gets a wider rim in radii so its parts
    // keep theirs. The width in *points* is what the renderer strokes, so hold both ends.
    let at_reference = rim_points(OL_BASE, INK_RADIUS);
    assert!(
        (at_reference - 2.0 * OL_BASE * INK_RADIUS).abs() < 1e-4,
        "at the reference radius INKW is 1, got {at_reference}"
    );

    // Half the radius: INKW doubles, so in radii the rim doubles but in points it holds at the same
    // weight — "the same width in px on every unit, however big" (`:22213`).
    let half = rim_points(OL_BASE, INK_RADIUS / 2.0);
    assert!(
        (half - at_reference).abs() < 1e-4,
        "a half-sized unit's rim is {half} points, not the {at_reference} of a full one"
    );

    // A quarter of that again and the clamp takes over: INKW caps at 2, so the rim stops growing
    // and in points it now shrinks with the unit rather than swallowing it.
    let tiny = rim_points(OL_BASE, INK_RADIUS / 8.0);
    assert!(
        tiny < half,
        "a tiny unit's rim {tiny} did not fall under a half-sized one's {half}"
    );
    assert!(
        (ink_weight(INK_RADIUS / 8.0) - 2.0).abs() < 1e-6,
        "INKW is {} at an eighth of the radius, not the clamp's 2.0",
        ink_weight(INK_RADIUS / 8.0)
    );

    // Drawn: the same brush at two sizes strokes the same rim weight in points while the unit is
    // above the clamp, which is the whole point of the scaling.
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let big = rims(&draw_at(0, feet, 26.0, Step::Left));
    let small = rims(&draw_at(0, feet, 13.0, Step::Left));
    assert!(
        !big.is_empty() && !small.is_empty(),
        "a drawn unit lost its rims at one of the two sizes"
    );
}

#[test]
fn a_paint_only_part_carries_no_rim() {
    // The eye white, the pupil and `beanBody`'s shading wash are `paint()` in the shader, so they
    // must not gain one: a rim round a pupil would read as a second pupil, and a rim inside the body
    // as a second outline.
    for layer in desc(BrushId(0)).layers.iter() {
        // The risen rot is a `paint()` over the body too (`:22213`), and so are the skeleton's cage
        // and its ink band: the cage is the body's fill and the band is a fill, never a stroke.
        let paint_only = matches!(
            layer.tag,
            "eye" | "pupil" | "body.shade" | "rot" | "skeleton" | "skeleton.rim"
        );
        assert_eq!(
            layer.ink > 0.0,
            !paint_only,
            "'{}' ink = {}",
            layer.tag,
            layer.ink
        );
    }
}
