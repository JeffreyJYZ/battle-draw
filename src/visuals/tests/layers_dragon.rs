//! The Dragon's leap pose, drawn: the five `at()` channels (`c3e6031.pretty.js:2035-2070`) as
//! `dragonBean` (`:22213`) shapes them.
//!
//! Each test reads the built `Shape` back, so it holds what was drawn: a leaping Dragon's wing is
//! wider than the kick's half-spread one and a walking Dragon has none; two flap values draw
//! different wings; an open jaw is not a shut one; the tail sweep bends the body and the head
//! turn moves the eye; and every channel at rest draws exactly the silhouette that was there
//! before the pose existed.

use super::layers_fixture::{bbox, counts, draw, draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::*;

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

/// The near wing's membrane points, or none while no wing is out.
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
    assert_eq!(wing(Motion::REST), None, "a walking dragon drew a wing");
    let span = |m: Motion| {
        let (x0, _, x1, _) = bbox(&wing(m).expect("no wing drawn"));
        x1 - x0
    };
    let kick = span(leap(0.35, 0.0, 0.0, 0.0, 0.0));
    let leap = span(leap(1.0, 0.0, 0.0, 0.0, 0.0));
    assert!(
        leap > kick,
        "a leaping dragon's wing ({leap}) is not wider than the kick's ({kick})"
    );
}

#[test]
fn two_flap_values_draw_different_wings() {
    // Same spread, same clock: only the beat differs, and it turns the wing about its shoulder
    // and folds it on the upstroke (`beat`, `spread`, `:22213`).
    let a = wing(leap(1.0, 0.0, 0.0, 0.0, 0.0)).expect("no wing at flap 0");
    let b = wing(leap(1.0, 1.0, 0.0, 0.0, 0.0)).expect("no wing at flap 1");
    assert_ne!(a, b, "two flap values drew the same wing");
    // With the wings folded in, the flap alone draws nothing.
    assert_eq!(wing(leap(0.0, 1.0, 0.0, 0.0, 0.0)), None);
}

#[test]
fn an_open_jaw_differs_from_a_shut_one() {
    let shut = drawn(leap(0.0, 0.0, 0.0, 0.0, 0.0));
    let open = drawn(leap(0.0, 0.0, 0.8, 0.0, 0.0));
    assert_ne!(shut, open, "the jaw opening changed nothing");
    assert!(open.len() > shut.len(), "the open jaw added no part");
    let has =
        |f: &[(rune::Color, Vec<[f32; 2]>)], c| f.iter().any(|(x, _)| same((x.r, x.g, x.b), c));
    assert!(has(&open, MOUTH), "an open jaw drew no mouth");
    assert!(!has(&shut, MOUTH), "a shut jaw drew a mouth");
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

#[test]
fn every_channel_at_rest_is_the_current_draw() {
    // Measured before the leap pose existed: the Dragon's draw was 9 shape ops, 5 fills and 277
    // points. At rest the pose must add nothing to that.
    let rest = draw(DRAGON, AT, Step::Left);
    assert_eq!(counts(&rest), (9, 5, 277), "the resting draw changed");
    // Explicit zeros draw what no motion draws, and the default is that same rest.
    let zeroed = Motion {
        dragon: DragonPose::REST,
        ..Motion::REST
    };
    assert_eq!(drawn(zeroed), fills(&rest));
    assert_eq!(Motion::default(), Motion::REST);
}
