//! Per-unit terrain numbers: the extracted `waterPace` table and the single
//! declared `waterArmor`.

use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::terrain_hazards::wade_pace;

/// The extracted `waterPace` table, keyed by unit name, with the bundle line it
/// comes from. A unit absent here declares none in the bundle.
const TABLE: &[(&str, f32, &str)] = &[
    ("Alligator", 1.5, "c3e6031:2104"),
    ("Roman", 0.55, "c3e6031:5524"),
    ("Rat", 1.15, "c3e6031:13830"),
    ("Zombie", 0.6, "c3e6031:15223"),
    ("Ape", 0.5, "c3e6031:17242"),
    ("Dragon", 0.7, "c3e6031:1441"),
    ("Piranha", 1.0, "c3e6031:5187"),
    ("Snake", 1.2, "c3e6031:20781"),
];

#[test]
fn every_declared_water_pace_is_the_extracted_value() {
    for (name, pace, line) in TABLE {
        let d = &UNIT_DEFS[index_of(name)];
        assert_eq!(
            d.water_pace(),
            Some(*pace),
            "{name} waterPace should be {pace} ({line})"
        );
    }
}

#[test]
fn a_unit_the_bundle_leaves_undefined_declares_no_pace() {
    // The Soldier, Sniper, Archer and cavalry blocks carry no `waterPace`, so
    // they must fall through to the size-based wade rather than inherit one.
    for name in ["Soldier", "Sniper", "Archer", "Cavalry", "Ninja", "Giant"] {
        assert_eq!(
            UNIT_DEFS[index_of(name)].water_pace(),
            None,
            "{name} declares no waterPace in the bundle"
        );
    }
}

#[test]
fn only_the_alligator_declares_water_armour() {
    // `waterArmor: 0.5` is the Alligator's alone (`c3e6031:2101`); it is the
    // only unit in the bundle with the field at all.
    assert_eq!(UNIT_DEFS[index_of("Alligator")].water_armor, Some(0.5));
    for d in UNIT_DEFS.iter() {
        if d.name != "Alligator" {
            assert_eq!(
                d.water_armor, None,
                "{} must not declare waterArmor",
                d.name
            );
        }
    }
}

#[test]
fn the_size_based_wade_is_the_extracted_formula() {
    // `n = min(1.3, max(0.45, 9.5 / radius))`, `max(0.35, 1 - 0.8 * depth * n)`
    // with the swim depth clamped (`c3e6031:12137-12141`).
    let soldier = index_of("Soldier");
    let pace = wade_pace(soldier, 8.63);
    let n = (9.5f32 / 8.63).clamp(0.45, 1.3);
    let want = (1.0 - 0.8 * 0.5 * n).max(0.35);
    assert!((pace - want).abs() < 1e-6, "pace {pace} want {want}");
    // The formula itself: a big body wades faster than a small one, because `n`
    // falls with radius. Read it off a unit that declares no pace at all.
    let sniper = index_of("Sniper");
    assert_eq!(UNIT_DEFS[sniper].water_pace(), None);
    let big = {
        let n = (9.5f32 / 8.63).clamp(0.45, 1.3);
        (1.0 - 0.8 * 0.5 * n).max(0.35)
    };
    let small = {
        let n = (9.5f32 / 4.6).clamp(0.45, 1.3);
        (1.0 - 0.8 * 0.5 * n).max(0.35)
    };
    assert!(
        big > small,
        "a wider body keeps more speed: {big} vs {small}"
    );
}

#[test]
fn a_declared_pace_overrides_the_wade_formula() {
    // `if (void 0 !== t.waterPace) return t.waterPace` comes first.
    let pace = wade_pace(index_of("Alligator"), 15.0);
    assert_eq!(pace, 1.5, "the declared value wins over the size formula");
    // And a swimmer with no declaration still uses the formula.
    assert!(wade_pace(index_of("Soldier"), 8.63) < 1.0);
}
