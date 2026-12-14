//! Tests for the ground plane and the contact shadow: the alpha pinned here is the one
//! measured from the reference's rendered pixel, not a shader formula read off the bundle.

use super::*;
use crate::battle::backdrop::SKY_COLOR;
use rune::Shape;

/// `05-battle-drawing.png`, a standing Soldier on the white field: the shadow's darkest
/// plateau is this grey. The field beside it samples 255.
const REFERENCE_SHADOW_PIXEL: u8 = 177;
const REFERENCE_GROUND_PIXEL: u8 = 255;
/// `assets/data/unit-stats.json` and the reference row: both Soldiers have this radius.
const SOLDIER_RADIUS: f32 = 8.63;
/// The reference Soldier's shadow at `y=408`: first mark at x=603, last at x=630.
const REFERENCE_SHADOW_WIDTH: f32 = 28.0;

fn luma(c: (f32, f32, f32)) -> f32 {
    0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2
}

fn composite_center() -> f32 {
    1.0 - SHADOW_RINGS.iter().map(|&(_, a)| 1.0 - a).product::<f32>()
}

#[test]
fn terrain_lookup_total() {
    assert_eq!(terrain_colors().len(), 7);
}

/// The wall mark has to read against the sky: black at its `SHADOW` 0.144, composited over
/// the white field, is the floor under a body.
#[test]
fn the_ground_shadow_contrasts_with_the_sky() {
    let a = GROUND_SHADOW;
    let over_sky = (
        SKY_COLOR.0 * (1.0 - a),
        SKY_COLOR.1 * (1.0 - a),
        SKY_COLOR.2 * (1.0 - a),
    );
    let contrast = luma(SKY_COLOR) - luma(over_sky);
    assert!(
        contrast > 0.08,
        "the shadow only darkens the sky by {contrast:.3}"
    );
}

/// The ground is the reference's white, never a grey band: the horizon was an invention.
#[test]
fn the_ground_is_the_reference_white() {
    assert_eq!(GROUND_COLOR, (1.0, 1.0, 1.0));
    assert_eq!(GROUND_COLOR, SKY_COLOR);
}

/// The reference's rendered centre, converted the way any black-over-white sample converts:
/// `alpha = (ground - shadow)/ground`. 0.3 over 255 is 178.5; the screenshot's 177 is one and
/// a half 8-bit levels darker, so the two agree within two steps.
#[test]
fn the_composited_centre_matches_the_reference_pixel() {
    let rendered =
        (REFERENCE_GROUND_PIXEL - REFERENCE_SHADOW_PIXEL) as f32 / REFERENCE_GROUND_PIXEL as f32;
    assert!(
        (rendered - CONTACT_CENTER_ALPHA).abs() <= 2.0 / 255.0,
        "the reference samples {rendered:.4}, not {CONTACT_CENTER_ALPHA}"
    );
    assert!(
        (composite_center() - CONTACT_CENTER_ALPHA).abs() < 1e-6,
        "the stack composites to {}",
        composite_center()
    );
}

/// Extent measured on matched subjects: both Soldiers have radius 8.63, so the same quad.
/// The old 0.97 spread drew 51 px here against the reference's 28 px.
#[test]
fn the_spread_matches_the_reference_soldier() {
    let width = SHADOW_SPREAD * 6.0 * SOLDIER_RADIUS;
    assert!(
        (width - REFERENCE_SHADOW_WIDTH).abs() <= 1.0,
        "the shadow spans {width:.1} px, the reference Soldier spans {REFERENCE_SHADOW_WIDTH}"
    );
}

/// The shadow is a bounded stack of rings: a soft edge must not change the mark it stands
/// for, and each inner fill has to be darker than the one before it.
#[test]
fn the_shadow_is_a_bounded_stack_that_keeps_its_darkness() {
    assert!(
        (3..=4).contains(&SHADOW_RINGS.len()),
        "{} shadow fills is not a handful",
        SHADOW_RINGS.len()
    );
    let total = composite_center();
    assert!(
        (total - CONTACT_CENTER_ALPHA).abs() < 1e-6,
        "the stack composites to {total}, not {CONTACT_CENTER_ALPHA}"
    );
    for w in SHADOW_RINGS.windows(2) {
        assert!(w[1].0 < w[0].0, "a ring did not shrink inward");
        assert!(w[1].1 > w[0].1, "an inner ring is not darker");
    }
}

/// Each ring's alpha is the solved step of the cumulative ramp, not a hand-tuned value:
/// `c_i = 0.3*i/4`, `a_i = 1 - (1-c_i)/(1-c_(i-1))`.
#[test]
fn each_ring_is_the_solved_step_of_the_cumulative_ramp() {
    let mut prev = 0.0;
    for (i, &(_, a)) in SHADOW_RINGS.iter().enumerate() {
        let target = CONTACT_CENTER_ALPHA * (i + 1) as f32 / SHADOW_RINGS.len() as f32;
        let solved = 1.0 - (1.0 - target) / (1.0 - prev);
        assert!(
            (a - solved).abs() < 1e-6,
            "ring {} is {a}, the ramp needs {solved}",
            i + 1
        );
        prev = target;
    }
}

/// And the drawn shadow really is that stack: one translucent fill per ring, no more.
#[test]
fn a_unit_shadow_paints_one_fill_per_ring() {
    use rune::shape::Op;
    let mut sh = Shape::new();
    unit_shadow(&mut sh, Vec2 { x: 10.0, y: 20.0 }, 51.8);
    let fills = sh
        .ops
        .iter()
        .filter(|op| matches!(op, Op::Fill { .. }))
        .count();
    assert_eq!(
        fills,
        SHADOW_RINGS.len(),
        "the shadow painted {fills} fills"
    );
}
