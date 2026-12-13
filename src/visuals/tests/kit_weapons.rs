//! The transcribed bean weapons: the Grenadier's held bomb, the Ninja's katana, the Mage's
//! staff and orb, and the Necromancer's raised staff. Each probe point is covered only by the
//! new geometry, read from the drawn silhouette loops and the part's own layer loops.

use crate::visuals::tests::data::{Row, RowLayer, idx, in_drawn, rows};
use crate::visuals::*;

pub(super) fn row(name: &str) -> Row {
    rows()
        .into_iter()
        .find(|r| r.name == name)
        .expect("brush row")
}

pub(super) fn layer<'a>(row: &'a Row, tag: &str) -> &'a RowLayer {
    row.layers
        .iter()
        .find(|l| l.tag == tag)
        .unwrap_or_else(|| panic!("{} has no {tag} layer", row.name))
}

/// (brush, layer tag, a point only that part covers)
const PROBES: &[(&str, &str, [f32; 2])] = &[
    ("Grenadier", "bomb", [1.1, -0.795]),
    ("Grenadier", "bomb.fuse", [1.07, -1.345]),
    ("Ninja", "katana.blade", [1.7, -1.87]),
    ("Mage", "staff", [0.97, -2.2]),
    ("Mage", "staff.orb", [1.029, -2.6812]),
    ("Necromancer", "staff", [0.85, -2.2]),
    ("Necromancer", "staff.skull", [0.8879, -2.7901]),
];

/// Every weapon layer this lane added, per brush.
const NEW_TAGS: &[(&str, &[&str])] = &[
    ("Grenadier", &["bomb", "bomb.fuse"]),
    ("Ninja", &["katana.grip", "katana.guard", "katana.blade"]),
    ("Mage", &["staff", "staff.orb"]),
];

/// The extent gate at unit scale: a bean's radius is 8.63 points (the Soldier's, `INK_RADIUS`'s
/// basis), so `draw.rs` drops a non-body layer under `(0.55 * 0.5) / 8.63` radii of extent there,
/// and a layer under half a pixel across in either dimension paints nothing.
pub(super) fn assert_survives_gate(name: &str, tags: &[&str]) {
    const RADIUS: f32 = 8.63;
    const MIN_EXTENT: f32 = 0.55 * 0.5 / RADIUS;
    let d = desc(BrushId(idx(name) as u32));
    for tag in tags {
        let l = d
            .layers
            .iter()
            .find(|l| l.tag == *tag)
            .unwrap_or_else(|| panic!("{name} has no {tag} layer"));
        assert!(
            l.extent >= MIN_EXTENT,
            "{name}/{tag} extent {} under the gate",
            l.extent
        );
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for lp in l.loops {
            for &(x, y) in lp.pts {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
        assert!(
            (x1 - x0) * RADIUS >= 0.55 && (y1 - y0) * RADIUS >= 0.55,
            "{name}/{tag} is {}x{} px at unit scale",
            (x1 - x0) * RADIUS,
            (y1 - y0) * RADIUS
        );
    }
}

#[test]
fn weapon_kit_is_in_the_silhouette_and_its_layer() {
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
fn weapon_layers_survive_the_extent_gate_at_unit_scale() {
    for &(name, tags) in NEW_TAGS {
        assert_survives_gate(name, tags);
    }
    // The Necromancer's staff and skull keep their existing tags; both already cleared the
    // gate at the waist, so the raised placement is checked by extent here too.
    assert_survives_gate("Necromancer", &["staff", "staff.skull"]);
}

#[test]
fn necromancers_skull_is_raised() {
    let necro = row("Necromancer");
    let skull = layer(&necro, "staff.skull");
    // The old transcription sat at the waist; the raised skull must not cover that point.
    assert!(
        !in_drawn(&skull.loops, [0.8, -0.36]),
        "skull still at the waist"
    );
    let top = skull
        .loops
        .iter()
        .flat_map(|l| l.pts.iter().map(|p| p[1]))
        .fold(f32::MAX, f32::min);
    assert!(top < -3.0, "skull top {top} is not beside the hood");
}
