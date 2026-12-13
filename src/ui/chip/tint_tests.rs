//! Tint maths tests: the painted bytes carry each brush's own saturation, scaled, at the
//! shared lightness. Neighbourhood bounds are stated per brush family, not copied from the
//! implementation's constants.

use super::*;
use crate::data::BRUSHES;
use crate::types::Brush;

fn brush(name: &str) -> &'static Brush {
    BRUSHES.iter().find(|b| b.name == name).expect(name)
}

fn spread(c: (f32, f32, f32)) -> f32 {
    c.0.max(c.1).max(c.2) - c.0.min(c.1).min(c.2)
}

#[test]
fn saturated_brushes_paint_at_the_reference_saturation() {
    // The cap is the old paint-core value, reached by the saturated anchors.
    for name in ["Soldier", "Cavalry", "Slime"] {
        let s = saturation(tint_srgb(brush(name).color));
        assert!(
            (s - TINT_SATURATION_PAINTED).abs() <= 0.01,
            "{name} paints at {s}, want {TINT_SATURATION_PAINTED}"
        );
    }
}

#[test]
fn the_five_mis_tinted_brushes_paint_in_their_reference_family() {
    // Grey family: channel spread on the painted bytes stays under 0.08 and painted
    // saturation under 0.15, where the old flat tint painted every one at 0.55.
    for name in ["Ape", "Rat", "Piranha", "Flamethrower"] {
        let c = tint_srgb(brush(name).color);
        assert!(spread(c) < 0.08, "{name} paints {c:?}, spread not grey");
        assert!(
            saturation(c) < 0.15,
            "{name} paints {c:?}, saturation not grey"
        );
    }
    // Necromancer keeps its dark purple hue but muted: saturation well under the old 0.55,
    // and its brightest channel below a saturated anchor's.
    let necro = brush("Necromancer");
    let c = tint_srgb(necro.color);
    assert!(
        saturation(c) < 0.35,
        "Necromancer paints {c:?}, still bright purple"
    );
    assert!(
        spread(c) < 0.25,
        "Necromancer paints {c:?}, spread too bright"
    );
    assert!(
        c.0.max(c.1).max(c.2) < 0.80,
        "Necromancer paints {c:?}, value not muted"
    );
    assert!(
        hue_distance(hue(c), hue(necro.color)) <= 0.02,
        "Necromancer lost its hue"
    );
}

#[test]
fn saturated_brushes_keep_their_hue() {
    // Soldier blue, Roman red, Zombie green: there is no Orc in the catalogue.
    for name in ["Soldier", "Roman", "Zombie"] {
        let b = brush(name);
        let c = tint_srgb(b.color);
        assert!(
            hue_distance(hue(c), hue(b.color)) <= 0.02,
            "{name} hue moved from {} to {}",
            hue(b.color),
            hue(c)
        );
        assert!(
            saturation(c) >= 0.25,
            "{name} paints {c:?}, colour washed out"
        );
    }
}

#[test]
fn every_army_chip_stays_in_the_value_band() {
    // The shared lightness holds for the whole row, grey brushes included, and the
    // colourful ones still carry visible colour.
    let army: Vec<(f32, f32, f32)> = BRUSHES.iter().take(8).map(|b| tint_srgb(b.color)).collect();
    let luma = |c: (f32, f32, f32)| 0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2;
    for (b, c) in BRUSHES.iter().take(8).zip(&army) {
        assert!(
            (0.40..0.90).contains(&luma(*c)),
            "{} paints {c:?} outside the value band",
            b.name
        );
        if hsl_saturation(b.color) >= 0.30 {
            assert!(spread(*c) >= 0.20, "{} paints {c:?}, still grey", b.name);
        } else {
            assert!(spread(*c) < 0.10, "{} paints {c:?}, not grey", b.name);
        }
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
    assert!(distinct >= 5, "the Army row collapsed to {distinct} hues");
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
    assert!((saturation((1.0, 0.0, 0.0)) - 1.0).abs() < 1e-6);
    assert_eq!(saturation((0.5, 0.5, 0.5)), 0.0);
}
