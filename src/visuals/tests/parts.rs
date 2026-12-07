//! The parts that move with the spring, and the overlays only a risen unit paints.
//!
//! Each test reads the built `Shape` back: a boar's ear and a Giant's gut are found by their drawn
//! fill and compared between two sway values, and the undead overlays by the tone they paint.
//! `c3e6031.pretty.js:22213` is the reference for every formula.

use super::layers_fixture::{draw_moved, fills, row};
use crate::types::Vec2;
use crate::visuals::tests::data::sdf;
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

#[test]
fn a_rib_lens_is_curved_not_a_flat_top_box() {
    // The shader's rib cut is a lens per stripe, not a flat-top box read at the stripe's centre
    // (`tools/geom/undead.ts`): the generated layer SDF is the exact band-and-lens intersection.
    let r = row("Boar");
    let ribs = r
        .layers
        .iter()
        .find(|l| l.tag == "ribs")
        .expect("the boar has no ribs");
    let (h, reach, taper) = (0.035f32, 0.32f32, 0.1f32);
    let c = [-0.3f32, -1.0f32];
    let d = |x: f32, y: f32| sdf(&ribs.sdf, [x, y]);

    // The middle stripe: the flat-top box read the lens at the stripe's centre, so its top was the
    // line y = reach. The true lens falls away either side of it, so its corners are outside.
    let (a, b, e) = (
        d(c[0] - h, c[1] - reach),
        d(c[0], c[1] - reach),
        d(c[0] + h, c[1] - reach),
    );
    assert!(b.abs() < 1e-2, "the stripe's apex is off the lens: {b}");
    assert!(
        a > 0.5 * taper * h && e > 0.5 * taper * h,
        "the flat top still covers the lens at its corners: {a} {e}"
    );

    // A side stripe: three points across it at the height its flat top held, from inside through
    // the boundary to outside - no flat line can hold them.
    let x = 1.0 / 2.6;
    let y = reach - taper * x;
    let at = |k: f32| {
        let xx = x - h + 2.0 * h * k;
        d(c[0] + xx, c[1] - y)
    };
    let (l, m, q) = (at(0.25), at(0.5), at(0.75));
    assert!(l < -0.4 * taper * h, "the inner quarter is not inside: {l}");
    assert!(m.abs() < 1e-2, "the stripe's centre is off the lens: {m}");
    assert!(q > 0.4 * taper * h, "the outer quarter is not outside: {q}");
}

#[test]
fn the_rot_stays_inside_the_inked_body() {
    let r = row("Soldier");
    let rot = r.layers.iter().find(|l| l.tag == "rot").expect("no rot");
    let body = r.layers.iter().find(|l| l.tag == "body").expect("no body");
    // Every point the rot paints is inside the body's inked edge: `max(rot1, body + OL)`.
    let mut painted = 0;
    for j in 0..80 {
        for i in 0..80 {
            let p = [-1.0 + i as f32 * 0.03, -1.8 + j as f32 * 0.03];
            if sdf(&rot.sdf, p) < -0.005 {
                let db = sdf(&body.sdf, p);
                assert!(
                    db + OL_BASE < 0.005,
                    "rot at {p:?} is past the inked body: {db} + {OL_BASE}"
                );
                painted += 1;
            }
        }
    }
    assert!(painted > 100, "only {painted} rot points sampled");
    // The shader's second lobe is at bodyC + (0.2, 0.75), not mirrored to -0.2 (probed beside its
    // middle: the shader's cheap ellipse distance is NaN at an exact centre).
    assert!(
        sdf(&rot.sdf, [0.25, -0.595]) < -0.05,
        "the rot's second lobe is not at the shader's centre"
    );
}
