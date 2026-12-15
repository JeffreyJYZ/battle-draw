//! The Giant's club and the arm that grips it: the wind-up, the smash, the bare wooden club and
//! the hoist arm, each read back from the built `Shape` rather than from the formula that fed it.

use super::layers_fixture::{draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// A skin colour no body layer uses, so the front arm is identifiable as its own fill.
const SKIN: (f32, f32, f32) = (0.9, 0.1, 0.1);

fn moved(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(BRUSH_GIANT, AT, 36.0, Step::Left, m))
}

/// Whether any fill is drawn in `c`.
fn has(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| same((x.r, x.g, x.b), c))
}

fn points(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> Vec<[f32; 2]> {
    f.iter()
        .find(|(x, _)| same((x.r, x.g, x.b), c))
        .map(|(_, p)| p.clone())
        .unwrap_or_else(|| panic!("no fill in {c:?}"))
}

fn centre(pts: &[[f32; 2]]) -> [f32; 2] {
    let n = pts.len() as f32;
    [
        pts.iter().map(|p| p[0]).sum::<f32>() / n,
        pts.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

#[test]
fn a_tree_club_draws_wood_only_with_the_bit_set() {
    // A bare Giant still draws the bundle's plain wooden club (`:2238-2243`), never a tree.
    let bare = moved(Motion::REST);
    assert!(has(&bare, PLAIN_WOOD), "a bare Giant drew no wooden club");
    assert!(!has(&bare, TREE_BARK), "a clubless Giant drew tree wood");
    assert!(!has(&bare, TREE_LEAF), "a clubless Giant drew a canopy");
    let armed = moved(Motion {
        tree: 1,
        ..Motion::REST
    });
    assert!(has(&armed, TREE_BARK), "a tree-carrying Giant drew no wood");
    assert!(
        has(&armed, TREE_LEAF),
        "a tree-carrying Giant drew no canopy"
    );
    assert!(
        !has(&armed, PLAIN_WOOD),
        "a tree club also drew a bare handle"
    );
    // Charred (`role` 2): the dark bark, and the canopy is skipped.
    let burnt = moved(Motion {
        tree: 2,
        ..Motion::REST
    });
    assert!(has(&burnt, CHARRED_BARK), "a charred tree is not dark");
    assert!(!has(&burnt, TREE_LEAF), "a charred tree still has leaves");
}

#[test]
fn two_windups_draw_the_tree_club_in_two_places() {
    let rest = moved(Motion {
        tree: 1,
        skin: SKIN,
        ..Motion::REST
    });
    let raised = moved(Motion {
        tree: 1,
        giant_windup: 1.0,
        skin: SKIN,
        ..Motion::REST
    });
    let a = centre(&points(&rest, TREE_LEAF));
    let b = centre(&points(&raised, TREE_LEAF));
    assert!(
        b[0] < a[0] - 10.0 && b[1] < a[1] - 2.0,
        "the wind-up did not heave the canopy back and up: {a:?} -> {b:?}"
    );
    // The front arm's own fill follows the same fist, not `lift`'s back hand.
    let arm0 = centre(&points(&rest, SKIN));
    let arm1 = centre(&points(&raised, SKIN));
    assert!(
        arm1[1] < arm0[1] - 3.0,
        "the front arm did not rise with the fist: {arm0:?} -> {arm1:?}"
    );
}

#[test]
fn the_smash_sweeps_the_club_from_overhead_to_the_ground() {
    let overhead = moved(Motion {
        tree: 1,
        giant_attack: 1.0,
        ..Motion::REST
    });
    let smashed = moved(Motion {
        tree: 1,
        giant_attack: 0.85,
        ..Motion::REST
    });
    let a = centre(&points(&overhead, TREE_LEAF));
    let b = centre(&points(&smashed, TREE_LEAF));
    assert!(
        a[0] < AT.x && b[0] > AT.x,
        "the club did not cross the body: overhead {:?}, smashed {:?}",
        a,
        b
    );
    assert!(b[1] > a[1] + 10.0, "the smash did not fall: {a:?} -> {b:?}");
    // The same sweep is drawn for a bare club, and it is wood rather than leaves.
    let bare = centre(&points(
        &moved(Motion {
            giant_attack: 0.85,
            ..Motion::REST
        }),
        PLAIN_WOOD,
    ));
    assert!(bare[0] > AT.x, "the bare club did not smash forward");
}

#[test]
fn two_lift_values_draw_two_arm_poses() {
    let a = moved(Motion {
        lift: 0.3,
        ..Motion::REST
    });
    let b = moved(Motion {
        lift: 1.6,
        ..Motion::REST
    });
    assert_ne!(hand(0.3), hand(1.6), "the hand did not travel");
    assert_ne!(a, b, "two hoist poses drew the same arm");
    // At rest there is no hoisting arm at all, and the stomp (3..4) zeroes it: same draw.
    assert!(hand(0.0).is_none() && hand(3.5).is_none());
    assert_eq!(
        moved(Motion {
            lift: 3.5,
            ..Motion::REST
        }),
        moved(Motion::REST),
        "the stomp drew a hoisting arm"
    );
}
