//! The Giant's carried club and hoist arm, drawn: a Giant with the club bit draws the tree, one
//! without draws none, and two `v_more.z` values bend the arm to different poses.
//!
//! Every channel here is the bundle's own (`c3e6031.pretty.js:22213`); each test reads the built
//! `Shape` back, so it holds what was drawn rather than the formula that fed it.

use super::layers_fixture::{draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn moved(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(BRUSH_GIANT, AT, 36.0, Step::Left, m))
}

/// Whether any fill is drawn in `c`.
fn has(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| same((x.r, x.g, x.b), c))
}

#[test]
fn a_tree_club_draws_only_when_the_bit_is_set() {
    let bare = moved(Motion::REST);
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
    // Charred (`role` 2): the dark bark, and the canopy is skipped.
    let burnt = moved(Motion {
        tree: 2,
        ..Motion::REST
    });
    assert!(has(&burnt, CHARRED_BARK), "a charred tree is not dark");
    assert!(!has(&burnt, TREE_LEAF), "a charred tree still has leaves");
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
