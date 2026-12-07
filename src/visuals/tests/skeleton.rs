//! The skeleton cage: what a risen body draws when its bones show.
//!
//! `c3e6031.pretty.js:22213` cuts the cage out of the body and inks a band beside each gap; the
//! sim publishes the bit (`:18439`). These tests read the built `Shape` back: the cage fill
//! carries the gaps as even-odd holes, a living unit has none, the ink stays on the body, and a
//! false flag is the identity.

use super::layers_fixture::{INK, draw_moved, row, same};
use crate::types::Vec2;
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
    assert!(
        live.iter().all(|(_, cs)| cs.len() < 4),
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
fn drawing_5000_skeletons_stays_cheap() {
    use std::time::Instant;
    // The worst unit the file carries, with its bones showing: a risen Roman, its cage and ink
    // live beside every layer it already draws.
    let build = || -> f64 {
        let mut sh = rune::Shape::new();
        let t = Instant::now();
        for i in 0..5000u32 {
            crate::visuals::draw_unit_pose(
                &mut sh,
                BrushId(3),
                Pose::Rest,
                Vec2 {
                    x: (i % 100) as f32 * 12.0,
                    y: (i / 100) as f32 * 12.0,
                },
                0.0,
                26.0,
                (0.5, 0.5, 0.5),
                Step::Left,
                skeleton(),
            );
        }
        t.elapsed().as_secs_f64() * 1000.0
    };
    let _ = build();
    let ms = (0..3).map(|_| build()).fold(f64::MAX, f64::min);
    println!("5000 risen Roman skeletons: {ms:.1} ms");
    // A shared CI runner is several times slower; the local run keeps the 60 Hz target.
    let budget = if std::env::var_os("CI").is_some() {
        100.0
    } else {
        16.7
    };
    assert!(
        ms < budget,
        "5000 skeletons took {ms:.1} ms, over {budget} ms"
    );
}
