//! The Cavalry rider's body: the saddle cloth in the unit tint under the seat and the boot down
//! the flank (`cavalryBean`, `c3e6031.pretty.js:22213`), which the rider's bean alone lacked, so
//! the pair read as a pale horse under a floating helmet. Samples are body-radii points read back
//! from the drawn layers; the topmost covering layer is the one the player sees there.

use super::layers_fixture::same;
use crate::data::BRUSHES;
use crate::types::BrushId;
use crate::visuals::tests::data::idx;
use crate::visuals::{MAX_LAYERS, MAX_OPS, desc};

/// `MANE * 0.6` (`:20375`, the boot's fill in `cavalryBean`).
const BOOT: (f32, f32, f32) = (0.216, 0.156, 0.114);
/// `HORSE`, the coat (`:20369`).
const COAT: (f32, f32, f32) = (0.88, 0.84, 0.78);
/// The least luminance gap that separates the coat from the rider tint at unit scale.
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
fn topmost(p: [f32; 2], tint: (f32, f32, f32)) -> (&'static str, (f32, f32, f32)) {
    let d = desc(BrushId(idx("Cavalry") as u32));
    let layer = d
        .layers
        .iter()
        .rev()
        .find(|l| in_layer(l, p))
        .unwrap_or_else(|| panic!("Cavalry draws nothing at {p:?}"));
    (layer.tag, layer.shade(tint))
}

#[test]
fn saddle_cloth_and_boot_carry_the_rider() {
    let tint = BRUSHES[idx("Cavalry")].color;
    // Tint between the horse's back (y -1.8 at the seat) and the head's base (eyes at y -2.35):
    // the rider's torso, clear of helmet, eyes and lance.
    let (tag, c) = topmost([0.15, -1.95], tint);
    assert_eq!(tag, "body", "rider torso sample is not the body layer");
    assert!(
        same(c, tint),
        "rider torso drew {c:?}, not the tint {tint:?}"
    );
    // The saddle cloth's corner, outside both the bean and the horse's back: tint ink where
    // only the cloth reaches, left of the seat. Before the cloth this point drew background.
    let (tag, c) = topmost([-0.6, -1.85], tint);
    assert_eq!(tag, "body", "saddle corner sample is not the body layer");
    assert!(
        same(c, tint),
        "saddle corner drew {c:?}, not the tint {tint:?}"
    );
    // The cloth on the flank, below the bean's bottom edge and inside the coat: tint over coat.
    let (tag, c) = topmost([-0.55, -1.6], tint);
    assert_eq!(tag, "body", "saddle-on-flank sample is not the body layer");
    assert!(
        same(c, tint),
        "saddle on flank drew {c:?}, not the tint {tint:?}"
    );
    // The boot down the flank, in MANE darkened, over the cloth and coat.
    let (tag, c) = topmost([0.02, -1.5], tint);
    assert_eq!(tag, "rider.boot", "boot sample is not the boot layer");
    assert!(same(c, BOOT), "boot drew {c:?}, not MANE*0.6 {BOOT:?}");
}

#[test]
fn coat_still_reads_lighter_than_the_rider() {
    let tint = BRUSHES[idx("Cavalry")].color;
    // On the barrel clear of the saddle cloth (which now covers the old sample at x -0.55).
    let (tag, coat) = topmost([-0.9, -1.45], tint);
    assert_eq!(tag, "coat", "barrel sample is not the coat layer");
    assert!(
        same(coat, COAT),
        "barrel drew {coat:?}, not the HORSE coat {COAT:?}"
    );
    let (_, rider) = topmost([0.15, -1.95], tint);
    assert!(
        luminance(coat) - luminance(rider) >= MIN_LUMINANCE_GAP,
        "coat {coat:?} is not lighter than the rider {rider:?} by {MIN_LUMINANCE_GAP}"
    );
}

#[test]
fn cavalry_rider_body_stays_in_budget() {
    let d = desc(BrushId(idx("Cavalry") as u32));
    // One fill per layer, plus one stroke per loop of every inked part (`layers_budget.rs`).
    let ops: usize = d
        .layers
        .iter()
        .map(|l| 1 + if l.ink > 0.0 { l.loops.len() } else { 0 })
        .sum();
    assert!(
        ops <= MAX_OPS,
        "Cavalry draws {ops} ops with the rider body, over {MAX_OPS}"
    );
    assert!(
        d.layers.len() <= MAX_LAYERS,
        "Cavalry draws {} layers with the rider body, over {MAX_LAYERS}",
        d.layers.len()
    );
}
