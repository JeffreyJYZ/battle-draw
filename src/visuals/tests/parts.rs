//! The parts that move with the spring, and the overlays only a risen unit paints.
//!
//! Each test reads the built `Shape` back: a boar's ear and a Giant's gut are found by their drawn
//! fill and compared between two sway values, and the undead overlays by the tone they paint.
//! `c3e6031.pretty.js:22213` is the reference for every formula.

use super::layers_fixture::{draw_moved, fills};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

/// Exactly this colour, channel by channel: the `same()` tolerance is too loose to tell a brow
/// (`base * 0.5`) from the ribs (`base * 0.55`).
fn has_exact(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> Option<Vec<[f32; 2]>> {
    let close = |v: f32, w: f32| (v - w).abs() < 1e-3;
    f.iter()
        .find(|(x, _)| close(x.r, c.0) && close(x.g, c.1) && close(x.b, c.2))
        .map(|(_, p)| p.clone())
}

fn drawn(brush: u32, m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
}

#[test]
fn a_risen_boar_draws_ribs_and_a_darker_body_tone() {
    // The body tint is the fixture's 0.5 grey; the shader paints the ribs `base * 0.55`.
    let rib = (0.275, 0.275, 0.275);
    let live = drawn(BRUSH_BOAR, Motion::REST);
    let risen = drawn(
        BRUSH_BOAR,
        Motion {
            undead: true,
            ..Motion::REST
        },
    );
    assert!(has_exact(&live, rib).is_none(), "a living boar drew ribs");
    let ribs = has_exact(&risen, rib).expect("a risen boar drew no ribs");
    assert!(!ribs.is_empty(), "the ribs drew no points");
    // Nothing else changes: the risen draw is the living one plus the rib overlay.
    assert_eq!(
        risen.len(),
        live.len() + 1,
        "the undead changed more than the ribs"
    );
}

#[test]
fn a_risen_bean_draws_rot_only_when_risen() {
    let rot = (0.36, 0.36, 0.36); // base * 0.72
    assert!(
        has_exact(&drawn(0, Motion::REST), rot).is_none(),
        "a living soldier drew rot"
    );
    assert!(
        has_exact(
            &drawn(
                0,
                Motion {
                    undead: true,
                    ..Motion::REST
                }
            ),
            rot
        )
        .is_some(),
        "a risen soldier drew no rot"
    );
}

#[test]
fn the_ear_flops_and_the_gut_jiggles_between_two_sway_values() {
    // A boar's ear is `base * 0.85`, and its tip travels with the sway (`EAR_FLOP`).
    let ear = |sway: f32| {
        has_exact(
            &drawn(
                BRUSH_BOAR,
                Motion {
                    sway,
                    ..Motion::REST
                },
            ),
            (0.425, 0.425, 0.425),
        )
        .expect("no ear")
    };
    assert_ne!(ear(0.0), ear(0.9), "the ear did not flop");

    // A Giant's gut is a second body-coloured fill after the body: the sway shifts it and the
    // stride jiggles it (`GUT_JIGGLE`), while the body itself stays put.
    let body_fills = |m: Motion| -> Vec<Vec<[f32; 2]>> {
        drawn(BRUSH_GIANT, m)
            .into_iter()
            .filter(|(c, _)| (c.r - 0.5).abs() < 1e-3 && (c.g - 0.5).abs() < 1e-3)
            .map(|(_, p)| p)
            .collect()
    };
    let rest = body_fills(Motion::REST);
    let swayed = body_fills(Motion {
        sway: 0.9,
        ..Motion::REST
    });
    assert!(rest.len() >= 2, "the Giant has no gut layer");
    assert_eq!(rest[0], swayed[0], "the sway moved the Giant's body");
    assert_ne!(rest[1], swayed[1], "the gut did not swing with the sway");

    let stepping = body_fills(Motion {
        walk_phase: 1.0,
        stride: 1.0,
        ..Motion::REST
    });
    assert_ne!(
        rest[1], stepping[1],
        "the gut did not jiggle with the stride"
    );
}
