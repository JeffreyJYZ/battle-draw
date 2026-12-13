//! The transcribed body parts: the Zombie's forward arms and the Cavalry rider (scaled bean,
//! shape-19 headgear, raised lance) that replaced the full-size wide hat. Each probe point is
//! covered only by the new geometry, read from the drawn loops.

use super::kit_weapons::{assert_survives_gate, layer, row};
use crate::visuals::tests::data::in_drawn;

/// (brush, layer tag, a point only that part covers)
const PROBES: &[(&str, &str, [f32; 2])] = &[
    ("Zombie", "arm.near", [1.55, -0.595]),
    ("Zombie", "arm.far", [1.55, -1.095]),
    // The rider's body is carried in the body layer (painted in the unit tint, as the horse is).
    ("Cavalry", "body", [-0.18, -2.6]),
    ("Cavalry", "rider.helmet", [-0.18, -2.6]),
    ("Cavalry", "lance.tip", [1.95, -2.96]),
];

/// Every body-part layer this lane added, per brush (the rider's body rides in `body`).
const NEW_TAGS: &[(&str, &[&str])] = &[
    (
        "Cavalry",
        &[
            "rider.eye",
            "rider.pupil",
            "rider.helmet",
            "rider.plume",
            "lance.tip",
            "lance.flag",
        ],
    ),
    ("Zombie", &["arm.far", "arm.near"]),
];

#[test]
fn body_kit_is_in_the_silhouette_and_its_layer() {
    for &(name, tag, p) in PROBES {
        let r = row(name);
        assert!(
            in_drawn(&r.loops, p),
            "{name} silhouette misses {tag} probe {p:?}"
        );
        assert!(
            in_drawn(&layer(&r, tag).loops, p),
            "{name}/{tag} layer misses probe {p:?}"
        );
    }
}

#[test]
fn body_layers_survive_the_extent_gate_at_unit_scale() {
    for &(name, tags) in NEW_TAGS {
        assert_survives_gate(name, tags);
    }
}

#[test]
fn cavalry_lost_the_wide_hat() {
    let cav = row("Cavalry");
    for tag in ["hat.brim", "hat.crown"] {
        assert!(
            cav.layers.iter().all(|l| l.tag != tag),
            "Cavalry still has a {tag} layer"
        );
    }
}
