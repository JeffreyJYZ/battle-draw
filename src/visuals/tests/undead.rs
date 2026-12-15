//! The risen overlays: what a unit paints only when it is undead, and where the rot's edge is.
//!
//! Each test reads the built `Shape` back and compares a living draw with a risen one, so it holds
//! what was drawn rather than the paint table that fed it. `c3e6031.pretty.js:22213` is the
//! reference for every formula; `tools/geom/undead.ts` transcribes them.

use super::layers_fixture::{draw_moved, fills, row};
use crate::types::Vec2;
use crate::visuals::frame::Part;
use crate::visuals::tests::data::sdf;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn drawn(brush: u32, m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
}

fn risen(m: Motion) -> Motion {
    Motion { undead: true, ..m }
}

/// Exactly this colour: the `same()` tolerance is too loose to tell one tone from another.
fn has_exact(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| {
        (x.r - c.0).abs() < 1e-3 && (x.g - c.1).abs() < 1e-3 && (x.b - c.2).abs() < 1e-3
    })
}

#[test]
fn a_risen_cheetah_draws_ribs_only_when_risen() {
    // The fixture's body tint is 0.5 grey; the shader paints the ribs `base * 0.55`.
    let rib = (0.275, 0.275, 0.275);
    let live = drawn(BRUSH_CHEETAH, Motion::REST);
    let risen = drawn(BRUSH_CHEETAH, risen(Motion::REST));
    assert!(!has_exact(&live, rib), "a living cheetah drew ribs");
    assert!(has_exact(&risen, rib), "a risen cheetah drew no ribs");
    // The eye changes colour when risen, but no part is added besides the ribs.
    assert_eq!(
        risen.len(),
        live.len() + 1,
        "the undead changed more than the ribs"
    );
}

#[test]
fn a_risen_giant_draws_rot_and_its_risen_arm_only_when_risen() {
    // `base * 0.65` for the rot, and the arm is `inked()` in the body's own colour.
    let rot = (0.325, 0.325, 0.325);
    // The front arm gets its own tint, because the body's grey would otherwise hide it
    // among the body's own fills. Build both tinted draws before `risen` is bound below.
    const ARM_TINT: (f32, f32, f32) = (0.9, 0.1, 0.1);
    let live_arm = drawn(
        giant::BRUSH_GIANT,
        Motion {
            skin: ARM_TINT,
            ..Motion::REST
        },
    );
    let risen_arm = drawn(
        giant::BRUSH_GIANT,
        risen(Motion {
            skin: ARM_TINT,
            ..Motion::REST
        }),
    );
    let live = drawn(giant::BRUSH_GIANT, Motion::REST);
    let risen = drawn(giant::BRUSH_GIANT, risen(Motion::REST));
    assert!(!has_exact(&live, rot), "a living giant drew rot");
    assert!(has_exact(&risen, rot), "a risen giant drew no rot");
    // The count equality below holds only because two changes cancel, so pin the two
    // halves separately: the plain wooden club and the front arm belong to the living
    // branch only (`:2501`), not to a risen Giant.
    assert!(
        has_exact(&live, PLAIN_WOOD),
        "a living Giant drew no plain wooden club"
    );
    assert!(
        !has_exact(&risen, PLAIN_WOOD),
        "a risen Giant drew the plain wooden club"
    );
    assert!(
        has_exact(&live_arm, ARM_TINT),
        "a living Giant drew no front arm"
    );
    assert!(
        !has_exact(&risen_arm, ARM_TINT),
        "a risen Giant drew the front arm"
    );
    // Re-recorded 2026-12-15: the living branch gained the plain wooden club and front
    // arm, which the risen branch suppresses (`:2501`), so the fill-count delta is now zero.
    // The rot colour and the risen arm below still pin what the undead branch adds.
    assert_eq!(
        risen.len(),
        live.len(),
        "the risen branch changed the Giant's fill count"
    );
    // The risen arm reaches out to x 1.3 body radii; among body-tinted fills nothing else does.
    // The club is brown, so it is excluded from this reach comparison.
    let reach = |f: &[(rune::Color, Vec<[f32; 2]>)]| {
        f.iter()
            .filter(|(c, _)| {
                (c.r - 0.5).abs() < 1e-3 && (c.g - 0.5).abs() < 1e-3 && (c.b - 0.5).abs() < 1e-3
            })
            .flat_map(|(_, p)| p.iter())
            .map(|q| q[0])
            .fold(f32::MIN, f32::max)
    };
    let r = 26.0 / 6.0;
    assert!(
        reach(&live) < AT.x + 1.4 * r,
        "the living giant reaches too far"
    );
    assert!(
        reach(&risen) > AT.x + 1.4 * r,
        "the risen giant has no risen arm"
    );
}

#[test]
fn the_rot_stays_inside_the_inked_body_at_radius_6_and_34() {
    // The runtime rim is `OL_BASE * INKW`, INKW from the unit's body radius (`:22213`); the rot is
    // clipped to the inked body at every one of them, not just at the base width.
    let body = row("Soldier")
        .layers
        .into_iter()
        .find(|l| l.tag == "body")
        .expect("no body layer");
    for radius in [6.0f32, 34.0] {
        let rot = (0.36, 0.36, 0.36); // base * 0.72
        let f = draw_moved(0, AT, 6.0 * radius, Step::Left, risen(Motion::REST));
        let ol = OL_BASE * ink_weight(radius);
        let mut painted = 0;
        for (c, pts) in fills(&f) {
            if (c.r - rot.0).abs() > 1e-3 || (c.g - rot.1).abs() > 1e-3 {
                continue;
            }
            for p in pts {
                let q = [(p[0] - AT.x) / radius, (p[1] - AT.y) / radius];
                let d = sdf(&body.sdf, q);
                assert!(
                    d + ol < 0.01,
                    "rot at {q:?} is past the inked body at radius {radius}: {d} + {ol}"
                );
                painted += 1;
            }
        }
        assert!(painted > 8, "only {painted} rot points at radius {radius}");
    }
}

#[test]
fn the_guts_x_and_y_scales_follow_the_shaders_ratio() {
    // `gut = sdEllipse(.., (0.92 * (1 + 0.5j), 0.56 * (1 - j)))` (`:22213`): one scalar cannot
    // carry it. j = GUT_JIGGLE * sin(2*phase - 0.6) * min(stride, 1).
    let m = Motion {
        walk_phase: 0.7,
        stride: 1.0,
        ..Motion::REST
    };
    let Part {
        scale: Some((_, [kx, ky])),
        ..
    } = m.part(PartKind::Gut, [0.0, 0.0])
    else {
        panic!("the gut has no scale");
    };
    let j = GUT_JIGGLE * (2.0f32 * 0.7 - 0.6).sin();
    assert!(
        (kx - (1.0 + 0.5 * j)).abs() < 1e-6,
        "x scale {kx} for j {j}"
    );
    assert!((ky - (1.0 - j)).abs() < 1e-6, "y scale {ky} for j {j}");
    assert!((kx - ky).abs() > 0.01, "the scale is still isotropic");
}

#[test]
fn a_false_skeleton_flag_changes_nothing() {
    // The flag is the identity when false: the cage is drawn only when the sim publishes the
    // skeleton bit (see `tests/skeleton.rs` for the true case and the cage itself).
    let plain = drawn(0, Motion::REST);
    assert_eq!(
        plain,
        drawn(
            0,
            Motion {
                skeletal: false,
                ..Motion::REST
            }
        )
    );
}

#[test]
fn a_frog_is_not_in_the_catalogue_so_its_rot_cannot_draw() {
    // The reference draws the Frog as an unpaintable prop (`faction: Props`, unit_frog.js), and
    // this port has no Frog brush: `UNDEAD_PAINTS.Frog` in tools/geom/undead.ts is transcription
    // only. The day a Frog is added this fails, and the risen-frog draw test gets written with it.
    assert!(crate::data::BRUSHES.iter().all(|b| b.name != "Frog"));
}
