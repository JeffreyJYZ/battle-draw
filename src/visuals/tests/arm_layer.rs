//! The holding forearm as its own shade layer.
//!
//! `tools/geom/accents.ts` now tags the holding arm (`arm`) as a shade accent (body tint at
//! mul 0.8) for every brush that has headroom. The Roman stays body-coloured: it is already at
//! `MAX_LAYERS` 15 / `MAX_OPS` 23, so an extra layer would break the budget. That exception is
//! recorded here so it cannot be forgotten.

use super::layers_fixture::row;
use crate::visuals::tests::data::rows;
use crate::visuals::*;

const ARMED: [&str; 6] = [
    "Soldier",
    "Sniper",
    "Grenadier",
    "Archer",
    "Mage",
    "Necromancer",
];

#[test]
fn the_holding_arm_is_its_own_shade_layer_where_there_is_headroom() {
    for name in ARMED {
        let r = row(name);
        let arm = r
            .layers
            .iter()
            .find(|l| l.tag == "arm")
            .unwrap_or_else(|| panic!("{name} has no arm layer"));
        assert!(
            (arm.mul - 0.8).abs() < 1e-4,
            "{name} arm mul is {}, not the stated 0.8",
            arm.mul
        );
        assert_eq!(arm.accent, [1.0, 1.0, 1.0], "{name} arm is not body-tinted");
        let body = r.layers.iter().find(|l| l.tag == "body").expect("body");
        assert!(
            (arm.mul - body.mul).abs() > 1e-4,
            "{name} arm is not shaded against the body"
        );
    }
}

#[test]
fn roman_is_excluded_from_the_arm_layer() {
    let r = row("Roman");
    assert!(
        !r.layers.iter().any(|l| l.tag == "arm"),
        "Roman gained an arm layer it cannot afford"
    );
}

#[test]
fn every_brush_stays_in_budget_with_the_arm_layers() {
    for i in 0..29usize {
        let d = desc(BrushId(i as u32));
        assert!(
            d.layers.len() <= MAX_LAYERS,
            "brush {i} draws {} layers, over {MAX_LAYERS}",
            d.layers.len()
        );
        for p in d.poses {
            assert!(
                p.layers.len() <= MAX_LAYERS,
                "brush {i}/{} draws {} layers, over {MAX_LAYERS}",
                p.name,
                p.layers.len()
            );
        }
    }
}
