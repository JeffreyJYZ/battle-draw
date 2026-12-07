//! Tint maths tests: the painted bytes must equal the reference's saturation and lightness.

use super::*;
use crate::data::BRUSHES;

#[test]
fn the_tint_paints_at_the_reference_saturation() {
    for b in BRUSHES.iter().take(8) {
        let s = saturation(tint_srgb(b.color));
        assert!(
            (s - TINT_SATURATION_PAINTED).abs() <= 0.01,
            "{} paints at {s}, want {TINT_SATURATION_PAINTED}",
            b.name
        );
    }
}

#[test]
fn every_army_chip_tints_to_the_same_pale_family() {
    // The catalogue's eight Army hues cluster into five: three blues around 0.62 and two
    // olives around 0.12. The reference guarantee is one pale family at the reference
    // saturation, so this pins that, and pins that the row is not one flat colour.
    let army: Vec<(f32, f32, f32)> = BRUSHES.iter().take(8).map(|b| tint_srgb(b.color)).collect();
    let luma = |c: (f32, f32, f32)| 0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2;
    for c in &army {
        assert!(
            (0.55..0.72).contains(&luma(*c)),
            "{c:?} is not in the reference's pale range"
        );
    }
    let distinct = army
        .iter()
        .enumerate()
        .filter(|(i, a)| {
            army.iter()
                .skip(i + 1)
                .all(|b| (a.0 - b.0).abs() + (a.1 - b.1).abs() + (a.2 - b.2).abs() > 0.02)
        })
        .count();
    assert_eq!(distinct, 5, "the Army row holds 5 distinct hues");
}

#[test]
fn the_tint_round_trips_through_linear() {
    // A tint is stored linear and read back sRGB; the round trip must be the identity.
    for b in BRUSHES.iter().take(8) {
        let srgb = tint_srgb(b.color);
        let linear = tint(b.color);
        assert!((linear_to_srgb(linear.r) - srgb.0).abs() < 1e-5);
        assert!((srgb_to_linear(srgb.0) - linear.r).abs() < 1e-5);
    }
}

#[test]
fn saturation_is_zero_for_black_and_one_for_primaries() {
    assert_eq!(saturation((0.0, 0.0, 0.0)), 0.0);
    assert_eq!(saturation((0.0, 0.0, 0.0)), 0.0);
    assert!((saturation((1.0, 0.0, 0.0)) - 1.0).abs() < 1e-6);
    assert_eq!(saturation((0.5, 0.5, 0.5)), 0.0);
}
