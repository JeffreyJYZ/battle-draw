//! Per-brush headgear: the reference's `beanHeadgear` (`c3e6031.pretty.js:22213`) and the ghost's
//! `kind & 64` hatless bit (`:22209`, `:27239`).
//!
//! The property that matters is that a hat is *not* the same shape for every brush: a soldier's
//! helm, a Roman's crest, a sniper's wide brim, an archer's hood, a mage's cone and a ninja's
//! headband must be distinguishable, or the port collapsed them into one generic dome.

use super::ghost;
use super::headgear::{Gear, HAT_SWAY, Hat, ROMAN_V, hatless, kind_of};

fn drawn(shape: u32) -> bool {
    Gear::of(shape).is_some()
}

/// Every shape the reference gives kit is dispatched to a case, and every other shape draws none.
#[test]
fn the_gear_table_is_the_references_own_dispatch() {
    for shape in [0u32, 6, 7, 8, 11, 19, 21, 45, 46] {
        assert!(drawn(shape), "shape {shape} lost its headgear");
    }
    for shape in [
        1u32, 2, 3, 4, 5, 9, 10, 12, 13, 14, 15, 16, 17, 18, 20, 22, 47, 48, 50,
    ] {
        assert!(!drawn(shape), "shape {shape} grew headgear it never had");
    }
}

/// The brushes that *do* differ, each a different case: this is the defect the port closes.
#[test]
fn headgear_differs_per_brush() {
    let brushes = [
        (0u32, Gear::Helmet), // Soldier: a dome and brim
        (6, Gear::WideHat),   // Sniper: a wide brim
        (7, Gear::Crest),     // Roman: a crest over a helm
        (8, Gear::Helmet),    // Grenadier: the same dome, its own colour
        (11, Gear::Hood),     // Archer: a hood
        (19, Gear::KnightHelm),
        (21, Gear::WizardHat),
        (45, Gear::DeepHood),
        (46, Gear::Headband),
    ];
    for (brush, want) in brushes {
        assert_eq!(
            Gear::of(brush),
            Some(want),
            "brush {brush} draws the wrong hat"
        );
    }
    // And the wide hat really is wider than a helmet: the shapes are not one generic dome.
    let wide = Gear::of(6).expect("no sniper hat");
    let helm = Gear::of(0).expect("no helmet");
    assert_ne!(wide, helm, "a sniper and a soldier wear the same hat");
}

/// A soldier's and a grenadier's helm share a case but not a colour (`:22213`'s
/// `SOLDIER_HELMET` and `GRENADIER_HELMET`), which is the other half of "differs per brush".
#[test]
fn the_same_case_still_takes_its_brush_colour() {
    let soldier = Hat::of_kind(0);
    let grenadier = Hat::of_kind(8);
    assert_eq!(soldier.gear, grenadier.gear, "the helm case split");
    assert_ne!(
        soldier.shape, grenadier.shape,
        "the colour lookup lost the brush"
    );
}

/// `kind & 64` is the hatless bit: the corpse draws no headgear at all (`:22209`, `:27239`).
#[test]
fn the_hatless_bit_removes_the_headgear() {
    let hatted = Hat::of_kind(0);
    let bare = Hat::of_kind(64);
    assert!(hatted.gear.is_some(), "a hatless corpse kept its hat");
    assert!(bare.gear.is_none(), "the hatless bit was ignored");
    // The shape survives the bit, so a hatted corpse can be compared with its bare twin.
    assert_eq!(hatted.shape, bare.shape, "the bit corrupted the shape id");
}

/// Two corpse states strip a hat: dying alight (`:11070`) and a blast knock-off
/// (`:11290`). Re-recorded 2026-12-16 with the second state.
#[test]
fn a_burning_or_knocked_off_corpse_is_hatless_and_a_quiet_one_is_not() {
    assert!(!hatless(0.0, false), "an unburnt corpse lost its hat");
    assert!(hatless(0.01, false), "a burning corpse kept its hat");
    assert!(hatless(0.0, true), "a knocked-off hat came back");
    assert_eq!(
        kind_of(0, 0.0, false) & 64,
        0,
        "the quiet corpse's bit is set"
    );
    assert_eq!(
        kind_of(0, 1.0, false) & 64,
        64,
        "the burning corpse's bit is clear"
    );
    assert_eq!(kind_of(0, 0.0, true) & 64, 64, "the knock-off bit is clear");
    // A brush with no hat branch is unaffected either way, because it draws none to begin with.
    assert!(Hat::of_kind(kind_of(2, 1.0, false)).gear.is_none());
    assert!(Hat::of_kind(kind_of(2, 0.0, true)).gear.is_none());
    assert!(Hat::of_kind(kind_of(2, 0.0, false)).gear.is_none());
}

/// A snake gets its ghost too: `d.shape[s] !== j.c.Snake` (`:27212`) gates only the corpse
/// body (`writeBody`), not the ghost sprite written after it (`:27220-27246`).
#[test]
fn a_snake_leaves_its_ghost_like_any_other_shape() {
    assert!(ghost::is_ghostable(14), "a snake lost its ghost");
    assert!(ghost::is_ghostable(0), "a soldier left no ghost");
    assert!(ghost::is_ghostable(45), "a necromancer left no ghost");
    assert!(
        !ghost::is_ghostable(64),
        "a shape past the 64-bit mask got a ghost"
    );
}

/// The state the reference reads for a hat's rock and a Roman's look is fixed, because a corpse
/// has neither: the sim carries no `sway` and no `romanV`.
#[test]
fn the_hats_unowned_state_is_pinned_and_documented() {
    assert_eq!(HAT_SWAY, 0.0, "a still corpse's hat rocks");
    assert_eq!(
        ROMAN_V, 0,
        "the Roman look drifted off the reference's default"
    );
}
