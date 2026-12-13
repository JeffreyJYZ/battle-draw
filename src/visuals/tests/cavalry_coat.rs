//! The Cavalry's coat: the reference paints the horse in HORSE (`cavalryBean`'s coat,
//! `c3e6031.pretty.js:22213`, palette row `:20369`) and the rider in the unit's own tint, so the
//! torso reads against the barrel. This port painted both in the tint and the pair merged into
//! one yellow blob at unit scale. Each sample below is read back from the drawn layers: the
//! topmost layer covering the point, shaded with the brush's own tint.

use super::layers_fixture::same;
use crate::data::BRUSHES;
use crate::types::BrushId;
use crate::visuals::desc;
use crate::visuals::tests::data::idx;

/// `HORSE`, "Horse (cavalry)" (`:20369`): the mount's coat in the reference palette.
const HORSE_COAT: (f32, f32, f32) = (0.88, 0.84, 0.78);
/// `SOLDIER_HELMET` (`:20243`): the neighbouring brush's fixed kit colour.
const SOLDIER_HELMET: (f32, f32, f32) = (0.18, 0.256, 0.331);
/// The least luminance gap that separates a colour from the Cavalry tint at unit scale.
const MIN_LUMINANCE_GAP: f32 = 0.08;

fn luminance(c: (f32, f32, f32)) -> f32 {
    0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2
}

/// Even-odd point in a drawn layer's loops, in body radii.
fn in_layer(layer: &crate::visuals::LayerDesc, p: [f32; 2]) -> bool {
    let mut odd = false;
    for l in layer.loops {
        for i in 0..l.pts.len() {
            let (a, b) = (l.pts[i], l.pts[(i + 1) % l.pts.len()]);
            if (a.1 > p[1]) != (b.1 > p[1]) {
                let x = (p[1] - a.1) / (b.1 - a.1) * (b.0 - a.0) + a.0;
                if p[0] < x {
                    odd = !odd;
                }
            }
        }
    }
    odd
}

/// The topmost layer covering `p`, and the colour it paints under `tint`.
fn topmost(name: &str, p: [f32; 2], tint: (f32, f32, f32)) -> (&'static str, (f32, f32, f32)) {
    let d = desc(BrushId(idx(name) as u32));
    let layer = d
        .layers
        .iter()
        .rev()
        .find(|l| in_layer(l, p))
        .unwrap_or_else(|| panic!("{name} draws nothing at {p:?}"));
    (layer.tag, layer.shade(tint))
}

#[test]
fn cavalry_rider_reads_against_its_coat() {
    let tint = BRUSHES[idx("Cavalry")].color;
    // In the rider's torso, clear of helmet, eyes and lance: the body layer in the unit tint.
    let (rider_tag, rider) = topmost("Cavalry", [0.15, -1.95], tint);
    assert_eq!(
        rider_tag, "body",
        "rider torso sample is not the body layer"
    );
    assert!(
        same(rider, tint),
        "rider drew {rider:?}, not the tint {tint:?}"
    );
    // On the horse's barrel, clear of chest, rider and saddle cloth (the cloth now covers the
    // old sample at x -0.55): the coat layer in HORSE, lighter.
    let (barrel_tag, barrel) = topmost("Cavalry", [-0.9, -1.45], tint);
    assert_eq!(barrel_tag, "coat", "barrel sample is not the coat layer");
    assert!(
        same(barrel, HORSE_COAT),
        "barrel drew {barrel:?}, not the HORSE coat {HORSE_COAT:?}"
    );
    assert!(
        luminance(barrel) - luminance(rider) >= MIN_LUMINANCE_GAP,
        "coat {:?} is not lighter than the rider {:?} by {MIN_LUMINANCE_GAP}",
        barrel,
        rider
    );
    // A leg carries the coat too (`horseLeg`'s fill), not the old boot brown.
    let (leg_tag, leg) = topmost("Cavalry", [0.35, -0.6], tint);
    assert_eq!(leg_tag, "leg.0", "leg sample is not a leg layer");
    assert!(same(leg, HORSE_COAT), "leg drew {leg:?}, not the coat");
}

#[test]
fn soldier_painted_colour_is_unchanged() {
    let tint = BRUSHES[idx("Soldier")].color;
    let d = desc(BrushId(idx("Soldier") as u32));
    let body = d
        .layers
        .iter()
        .find(|l| l.tag == "body")
        .expect("Soldier has no body layer");
    assert!(
        same(body.shade(tint), tint),
        "Soldier body drew {:?}, not its tint {tint:?}",
        body.shade(tint)
    );
    let helmet = d
        .layers
        .iter()
        .find(|l| l.tag == "helmet")
        .expect("Soldier has no helmet layer");
    assert!(
        same(helmet.shade(tint), SOLDIER_HELMET),
        "Soldier helmet drew {:?}, not {SOLDIER_HELMET:?}",
        helmet.shade(tint)
    );
}
