//! The skeleton cage: what a risen body draws when its bones show.
//!
//! `c3e6031.pretty.js:22213` cuts the cage out of the body and inks a band beside each gap; the
//! sim publishes the bit (`:18439`). These tests read the built `Shape` back: the cage fill
//! carries the gaps as even-odd holes, a living unit has none, the ink stays on the body, and a
//! false flag is the identity.

use super::layers_fixture::{INK, bbox, draw_moved, row, same};
use crate::types::Vec2;
use crate::visuals::skeleton::{FACE_R, PIN_AT, PIN_R, WHITE_R};
use crate::visuals::tests::data::sdf;
use crate::visuals::*;
use rune::shape::Op;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

/// Every compound fill of a shape, in paint order, as its colour and its contours (one per loop).
fn compounds(sh: &rune::Shape) -> Vec<(rune::Color, Vec<Vec<[f32; 2]>>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } => Some((*color, contours.clone())),
            _ => None,
        })
        .collect()
}

fn skeleton() -> Motion {
    Motion {
        undead: true,
        skeletal: true,
        ..Motion::REST
    }
}

#[test]
fn a_risen_unit_draws_the_cage_with_three_or_more_gap_holes() {
    // Held on the Giant: its bulk encloses four of the shader's gap boxes. On a bean the cage's
    // lower row reaches its own body edge (the shader's `bone` mask clips it there too), so only
    // the Giant shows several closed gaps at once.
    let sh = draw_moved(giant::BRUSH_GIANT, AT, 36.0, Step::Left, skeleton());
    let fills = compounds(&sh);
    let cage = fills
        .iter()
        .find(|(c, cs)| cs.len() >= 4 && same((c.r, c.g, c.b), (0.5, 0.5, 0.5)))
        .expect("the risen Giant drew no body-contoured cage");
    // One outer contour and at least three gaps cut out of it.
    assert!(
        cage.1.len() >= 4,
        "only {} cage contours: {} rib gaps",
        cage.1.len(),
        cage.1.len() - 1
    );
    // The ink band comes with it: the INK fill carrying the cage's own loop count.
    let ink = fills
        .iter()
        .filter(|(c, _)| same((c.r, c.g, c.b), INK))
        .max_by_key(|(_, cs)| cs.len())
        .expect("the cage drew no ink");
    assert!(ink.1.len() >= 4, "the ink has only {} loops", ink.1.len());
}

#[test]
fn a_living_unit_draws_no_cage() {
    let live = compounds(&draw_moved(
        giant::BRUSH_GIANT,
        AT,
        36.0,
        Step::Left,
        Motion::REST,
    ));
    // Re-recorded 2026-12-15: a living Giant's new plain wooden club is a four-loop
    // brown fill, so the cage check is keyed to the grey body tint the cage itself uses.
    assert!(
        live.iter()
            .filter(|(c, _)| same((c.r, c.g, c.b), (0.5, 0.5, 0.5)))
            .all(|(_, cs)| cs.len() < 4),
        "a living Giant drew a multi-loop cage fill"
    );
    // The rim is only there for a skeleton: no ink fill has as many loops as the cage's ink.
    let rim = row("Giant")
        .layers
        .into_iter()
        .find(|l| l.tag == "skeleton.rim")
        .expect("no skeleton.rim layer");
    assert!(
        !live
            .iter()
            .any(|(c, cs)| same((c.r, c.g, c.b), INK) && cs.len() == rim.loops.len()),
        "a living Giant drew the skeleton's ink"
    );
}

#[test]
fn the_cages_ink_stays_inside_the_body_outline() {
    let radius = 6.0f32;
    let sh = draw_moved(giant::BRUSH_GIANT, AT, 6.0 * radius, Step::Left, skeleton());
    let body = row("Giant")
        .layers
        .into_iter()
        .find(|l| l.tag == "body")
        .expect("no body layer");
    let rim = row("Giant")
        .layers
        .into_iter()
        .find(|l| l.tag == "skeleton.rim")
        .expect("no skeleton.rim layer");
    let ink = compounds(&sh)
        .into_iter()
        .find(|(c, cs)| same((c.r, c.g, c.b), INK) && cs.len() == rim.loops.len())
        .expect("no cage ink fill");
    let mut painted = 0;
    for p in ink.1.iter().flatten() {
        let q = [(p[0] - AT.x) / radius, (p[1] - AT.y) / radius];
        let d = sdf(&body.sdf, q);
        assert!(d < 0.03, "cage ink at {q:?} is outside the body: {d}");
        painted += 1;
    }
    assert!(painted > 8, "only {painted} ink points");
}

#[test]
fn a_false_skeleton_flag_changes_nothing() {
    let plain = compounds(&draw_moved(0, AT, 26.0, Step::Left, Motion::REST));
    let off = compounds(&draw_moved(
        0,
        AT,
        26.0,
        Step::Left,
        Motion {
            skeletal: false,
            ..Motion::REST
        },
    ));
    assert_eq!(plain, off, "a false skeleton flag changed the draw");
    let on = compounds(&draw_moved(0, AT, 26.0, Step::Left, skeleton()));
    assert_ne!(plain, on, "a true skeleton flag changed nothing");
}

#[test]
fn a_skeleton_eye_is_a_socket_and_a_living_one_is_not() {
    let exact = |f: &[(rune::Color, Vec<Vec<[f32; 2]>>)], c: (f32, f32, f32)| {
        f.iter().any(|(x, _)| {
            (x.r - c.0).abs() < 1e-3 && (x.g - c.1).abs() < 1e-3 && (x.b - c.2).abs() < 1e-3
        })
    };
    let socket = (0.1, 0.06, 0.12);
    let pinprick = (0.72, 0.42, 1.0);
    let skel = compounds(&draw_moved(0, AT, 26.0, Step::Left, skeleton()));
    assert!(exact(&skel, socket), "a skeleton drew no socket");
    assert!(exact(&skel, pinprick), "a skeleton drew no pinprick");
    let live = compounds(&draw_moved(0, AT, 26.0, Step::Left, Motion::REST));
    assert!(!exact(&live, socket), "a living unit drew a socket");
}

#[test]
fn a_skeleton_pupil_is_the_pinpricks_size_and_offset() {
    let sh = draw_moved(0, AT, 26.0, Step::Left, skeleton());
    let fills = compounds(&sh);
    let find = |c: (f32, f32, f32)| {
        fills
            .iter()
            .find(|(x, _)| same((x.r, x.g, x.b), c))
            .map(|(_, cs)| cs)
            .unwrap_or_else(|| panic!("no fill of {c:?}"))
    };
    let sockets = find((0.1, 0.06, 0.12));
    let pins = find((0.72, 0.42, 1.0));
    assert_eq!(sockets.len(), pins.len(), "one pinprick per socket");
    for (socket, pin) in sockets.iter().zip(pins.iter()) {
        let (sx0, sy0, sx1, sy1) = bbox(socket);
        let (px0, py0, px1, py1) = bbox(pin);
        // The loop is the inset white (r 0.21); the shader's `rr` is the face (r 0.3).
        let white = (sx1 - sx0) / 2.0;
        let face = white * FACE_R / WHITE_R;
        let (scx, scy) = ((sx0 + sx1) / 2.0, (sy0 + sy1) / 2.0);
        let (pcx, pcy) = ((px0 + px1) / 2.0, (py0 + py1) / 2.0);
        // The shader: `sdCircle(g - c - vec2(rr*0.15, 0), rr*0.28)` (`:22213`), with `rr = 0.3`.
        assert!(
            ((pcx - scx) - face * PIN_AT).abs() < 0.01,
            "pinprick offset {} is not face*PIN_AT = {}",
            pcx - scx,
            face * PIN_AT
        );
        assert!(
            (pcy - scy).abs() < 0.01,
            "pinprick is off the socket's centre"
        );
        assert!(
            ((px1 - px0) / 2.0 - face * PIN_R).abs() < 0.01,
            "pinprick radius {} is not face*PIN_R = {}",
            (px1 - px0) / 2.0,
            face * PIN_R
        );
        // The old base (the white's 0.21) would have been 30% short; it must fail here.
        assert!(
            ((px1 - px0) / 2.0 - white * PIN_R).abs() > 0.01,
            "pinprick radius still comes from the white's radius"
        );
    }
}
