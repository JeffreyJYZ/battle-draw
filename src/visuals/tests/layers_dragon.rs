//! The Dragon's leap pose, drawn: the five `at()` channels (`c3e6031.pretty.js:2035-2070`) as
//! `dragonBean` (`:22213`) shapes them.
//!
//! Each test reads the built `Shape` back, so it holds what was drawn: a leaping Dragon's wing is
//! wider than the kick's half-spread one and a walking Dragon's is folded along its back; two
//! flap values draw different wings, folded or spread; an open jaw is not a shut one; the tail
//! sweep bends the body and the head turn moves the eye; and at rest only the folded wing is
//! added to the silhouette that was there before the pose existed.

use super::layers_fixture::{bbox, counts, draw, draw_moved, fills, ops_of, same};
use crate::types::Vec2;
use crate::visuals::*;
use rune::shape::Op;

const DRAGON: u32 = 20;
const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// The near wing's membrane: `mix(base, vec3(0.35, 0.08, 0.1), 0.45)` at the fixture's 0.5 grey.
const WING_SKIN: (f32, f32, f32) = (0.4325, 0.311, 0.32);
/// The mouth's inside, `vec3(0.23, 0.12, 0.12)` (`:22213`).
const MOUTH: (f32, f32, f32) = (0.23, 0.12, 0.12);

/// The leap at the channels given, on a fixed clock and seed so the beat repeats.
fn leap(wings: f32, flap: f32, jaws: f32, tail: f32, head: f32) -> Motion {
    Motion {
        time: 0.13,
        dart_seed: 0.2,
        dragon: DragonPose {
            wings,
            flap,
            jaws,
            tail,
            head,
        },
        ..Motion::REST
    }
}

fn drawn(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(DRAGON, AT, 26.0, Step::Left, m))
}

/// The near wing's membrane points: folded at rest, spread in the leap.
fn wing(m: Motion) -> Option<Vec<[f32; 2]>> {
    let pts: Vec<[f32; 2]> = drawn(m)
        .into_iter()
        .filter(|(c, _)| same((c.r, c.g, c.b), WING_SKIN))
        .flat_map(|(_, p)| p)
        .collect();
    (!pts.is_empty()).then_some(pts)
}

#[test]
fn a_leaping_dragon_spreads_wider_wings_than_a_walking_one() {
    let span = |m: Motion| {
        let (x0, _, x1, _) = bbox(&wing(m).expect("no wing drawn"));
        x1 - x0
    };
    let folded = span(Motion::REST);
    let kick = span(leap(0.35, 0.0, 0.0, 0.0, 0.0));
    let leap = span(leap(1.0, 0.0, 0.0, 0.0, 0.0));
    assert!(
        folded < kick && kick < leap,
        "wing spans folded ({folded}), kick ({kick}) and leap ({leap}) are not in that order"
    );
}

#[test]
fn two_flap_values_draw_different_wings() {
    // Same spread, same clock: only the beat differs, and it turns the wing about its shoulder
    // and folds it on the upstroke (`beat`, `spread`, `:22213`).
    let a = wing(leap(1.0, 0.0, 0.0, 0.0, 0.0)).expect("no wing at flap 0");
    let b = wing(leap(1.0, 1.0, 0.0, 0.0, 0.0)).expect("no wing at flap 1");
    assert_ne!(a, b, "two flap values drew the same wing");
    // With the wings folded in, the flap still turns the folded wing about its shoulder.
    let folded_still = wing(leap(0.0, 0.0, 0.0, 0.0, 0.0)).expect("no folded wing at rest pose");
    let folded_flap = wing(leap(0.0, 1.0, 0.0, 0.0, 0.0)).expect("no folded wing while flapping");
    assert_ne!(
        folded_still, folded_flap,
        "the flap did not turn the folded wing"
    );
}

#[test]
fn an_open_jaw_differs_from_a_shut_one() {
    let shut = drawn(leap(0.0, 0.0, 0.0, 0.0, 0.0));
    let open = drawn(leap(0.0, 0.0, 0.8, 0.0, 0.0));
    assert_ne!(shut, open, "the jaw opening changed nothing");
    assert!(open.len() > shut.len(), "the open jaw added no part");
    let has =
        |f: &[(rune::Color, Vec<[f32; 2]>)], c| f.iter().any(|(x, _)| same((x.r, x.g, x.b), c));
    // The mouth is a see-through hole cut from the layers, so no opaque MOUTH fill exists;
    // what is painted inside it is the tongue, the lower jaw and the two rows of teeth.
    assert!(!has(&open, MOUTH), "the mouth is an opaque fill, not a cut");
    assert!(has(&open, (0.82, 0.32, 0.38)), "an open jaw drew no tongue");
    assert!(!has(&shut, (0.82, 0.32, 0.38)), "a shut jaw drew a tongue");
}

#[test]
fn the_tail_sweeps_and_the_head_turns() {
    let rest = drawn(Motion::REST);
    let swept = drawn(leap(0.0, 0.0, 0.0, 0.5, 0.0));
    assert_ne!(rest, swept, "the tail sweep moved nothing");
    // `tswing = sin(tail * PI)`: a fully swept tail is back at rest, as the shader has it.
    assert_eq!(rest, drawn(leap(0.0, 0.0, 0.0, 1.0, 0.0)));
    let turned = drawn(leap(0.0, 0.0, 0.0, 0.0, 0.6));
    assert_ne!(rest, turned, "the head turn moved nothing");
}

/// Every painted point of a shape: fill and gradient contours plus stroke centrelines.
fn all_points(sh: &rune::Shape) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    for op in ops_of(sh) {
        match op {
            Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
                out.extend(contours.iter().flatten().copied());
            }
            Op::Stroke { points, .. } => out.extend(points.iter().copied()),
            _ => {}
        }
    }
    out
}

#[test]
fn the_folded_wing_widens_the_resting_silhouette_over_the_back() {
    // Painted points in body radii (the fixture's quad is 26, so one radius is 26/6 points)
    // against the geometry file's own loops: over the back (the neck and head start past
    // x 0.3, the tail sweep ends before -1.45) the folded wing's wrist and first finger must
    // rise clear of the body outline, by more than an ink rim's half-width.
    let r = 26.0 / 6.0;
    let painted: Vec<[f32; 2]> = all_points(&draw(DRAGON, AT, Step::Left))
        .iter()
        .map(|p| [(p[0] - AT.x) / r, (p[1] - AT.y) / r])
        .collect();
    let body: Vec<[f32; 2]> = silhouette(BrushId(DRAGON))
        .iter()
        .flat_map(|l| l.pts.iter().map(|&(x, y)| [x, y]))
        .collect();
    for (lo, hi) in [(-1.45, -0.65), (-0.65, -0.15)] {
        let top = |pts: &[[f32; 2]]| {
            pts.iter()
                .filter(|p| p[0] >= lo && p[0] < hi)
                .map(|p| p[1])
                .fold(f32::MAX, f32::min)
        };
        let (wing_top, body_top) = (top(&painted), top(&body));
        assert!(
            wing_top < body_top - 0.15,
            "back bin [{lo}, {hi}): painted top {wing_top} is not over 0.15 radii above \
             the body outline {body_top}"
        );
    }
}

#[test]
fn the_wing_leaves_one_brush_per_category_unchanged() {
    // Painted extents measured before the folded wing was drawn, at this fixture's spot and
    // scale: Soldier (Army), Boar (Animals), Giant (Mythical) and Wall (Terrain). Soldier's
    // bottom edge moved 0.0026 when standing units gained legs into their boots; the other
    // three are unchanged since they were first pinned.
    let pinned = [
        (0u32, (395.17007, 389.0072, 406.97537, 400.08362)),
        (8, (393.41333, 389.82013, 407.62405, 400.07593)),
        // Re-recorded 2026-12-15: the bare Giant now draws the plain wooden club and its
        // front arm, which extend the painted extent right and down. The other three are intact.
        (19, (395.23636, 387.95377, 410.18555, 401.7811)),
        (22, (394.58377, 395.66666, 405.41623, 400.0)),
    ];
    for (brush, want) in pinned {
        let got = bbox(&all_points(&draw(brush, AT, Step::Left)));
        assert_eq!(got, want, "brush {brush} painted extent changed");
    }
}

#[test]
fn at_rest_only_the_folded_wing_is_added() {
    // Measured with the folded wing drawn: the Dragon's draw is 23 shape ops, 17 fills and
    // 589 points, the wingless rest draw's 9/5/277 plus its two wings (14 ops, 12 fills,
    // 312 points). At rest the pose adds the folded wing and nothing else.
    let rest = draw(DRAGON, AT, Step::Left);
    assert_eq!(counts(&rest), (23, 17, 589), "the resting draw changed");
    // Explicit zeros draw what no motion draws, and the default is that same rest.
    let zeroed = Motion {
        dragon: DragonPose::REST,
        ..Motion::REST
    };
    assert_eq!(drawn(zeroed), fills(&rest));
    assert_eq!(Motion::default(), Motion::REST);
}
