//! The Snake's reachable daze eye branch: `c3e6031.pretty.js:22213`, the `v_shape == 41` head.
//!
//! Live Snake records set `v_pose.w = daze` (`k`, `:27316`, written `k[R + 11]` at `:27588`) and
//! `v_pose.z = 0` (`w ? 1 : 0`, `:27587`, live call passes `!1` at `:27334`). The shut line tests
//! `v_pose.z > 0.5` and is dead-only (`writeDeadSnakes` passes `!0`, `:27505`); daze > 0.2 keeps
//! the white eye disc and replaces pupil/glint with the spinning ink ring and dot. Each test
//! reads the built `Shape` back.

use super::daze_fixture::{AT, R, bbox, contours, draw_moved};
use crate::types::BrushId;
use crate::visuals::snake_eye as se;
use crate::visuals::*;

const SNAKE: u32 = 14;
const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);
const SNAKE_WHITE: (f32, f32, f32) = (0.98, 0.97, 0.93);
const GLINT: (f32, f32, f32) = (1.0, 1.0, 1.0);

fn draw(m: Motion) -> rune::Shape {
    draw_moved(SNAKE, AT, 26.0, Step::Left, m)
}

fn dazed_at(daze: f32, time: f32) -> Motion {
    Motion {
        daze,
        time,
        ..Motion::REST
    }
}

fn exact(c: rune::Color, want: (f32, f32, f32)) -> bool {
    (c.r - want.0).abs() < 1e-6 && (c.g - want.1).abs() < 1e-6 && (c.b - want.2).abs() < 1e-6
}

fn fills_of(sh: &rune::Shape, want: (f32, f32, f32)) -> Vec<Vec<Vec<[f32; 2]>>> {
    contours(sh)
        .into_iter()
        .filter(|(c, _)| exact(*c, want))
        .map(|(_, loops)| loops)
        .collect()
}

fn centre(loops: &[Vec<[f32; 2]>]) -> [f32; 2] {
    let pts: Vec<[f32; 2]> = loops.iter().flatten().copied().collect();
    let (x0, y0, x1, y1) = bbox(&pts);
    [0.5 * (x0 + x1), 0.5 * (y0 + y1)]
}

fn span(loops: &[Vec<[f32; 2]>]) -> (f32, f32) {
    let pts: Vec<[f32; 2]> = loops.iter().flatten().copied().collect();
    let (x0, y0, x1, y1) = bbox(&pts);
    (x1 - x0, y1 - y0)
}

fn world(local: [f32; 2]) -> [f32; 2] {
    [AT.x + local[0] * R, AT.y + local[1] * R]
}

#[test]
fn dazed_snake_replaces_pupil_and_glint_with_ring_and_dot() {
    let calm = draw(Motion::REST);
    assert_eq!(fills_of(&calm, SNAKE_WHITE).len(), 1, "calm eye disc");
    assert_eq!(fills_of(&calm, GLINT).len(), 1, "calm glint");
    assert_eq!(fills_of(&calm, INK).len(), 1, "calm pupil");

    let dazed = draw(dazed_at(0.3, 0.0));
    assert_eq!(
        fills_of(&dazed, SNAKE_WHITE).len(),
        1,
        "dazed snake lost its white eye disc"
    );
    assert_eq!(
        fills_of(&dazed, GLINT).len(),
        0,
        "dazed snake kept its glint"
    );
    let ink = fills_of(&dazed, INK);
    assert_eq!(
        ink.len(),
        2,
        "dazed snake ink fills: ring and dot, not {}",
        ink.len()
    );
    let ring = ink
        .iter()
        .find(|l| l.len() == 2)
        .expect("ring has outer and hole loops");
    let dot = ink.iter().find(|l| l.len() == 1).expect("dot has one loop");
    let mut outer = &ring[0];
    for l in ring {
        if span(std::slice::from_ref(l)).0 > span(std::slice::from_ref(outer)).0 {
            outer = l;
        }
    }
    let inner = ring.iter().find(|l| !std::ptr::eq(*l, outer)).unwrap();
    let c = world(se::EYE_AT);
    let ring_c = centre(ring);
    assert!(
        (ring_c[0] - c[0]).abs() < 1e-3 * R && (ring_c[1] - c[1]).abs() < 1e-3 * R,
        "ring centre {ring_c:?}, want {c:?}"
    );
    let (ow, oh) = span(std::slice::from_ref(outer));
    let want_outer = 2.0 * (se::SNAKE_EYE * 0.5 + 0.04) * R;
    assert!(
        (ow - want_outer).abs() < 1e-3 * R && (oh - want_outer).abs() < 1e-3 * R,
        "ring outer {ow}x{oh}, want {want_outer}"
    );
    let (iw, ih) = span(std::slice::from_ref(inner));
    let want_inner = 2.0 * (se::SNAKE_EYE * 0.5 - 0.04) * R;
    assert!(
        (iw - want_inner).abs() < 1e-3 * R && (ih - want_inner).abs() < 1e-3 * R,
        "ring hole {iw}x{ih}, want {want_inner}"
    );
    let dot_c = centre(dot);
    let want_dot = world([se::EYE_AT[0] + se::SNAKE_EYE * 0.2, se::EYE_AT[1]]);
    assert!(
        (dot_c[0] - want_dot[0]).abs() < 1e-3 * R && (dot_c[1] - want_dot[1]).abs() < 1e-3 * R,
        "dot centre {dot_c:?}, want {want_dot:?}"
    );
    let (dw, dh) = span(dot);
    let want_d = 2.0 * 0.05 * R;
    assert!(
        (dw - want_d).abs() < 1e-3 * R && (dh - want_d).abs() < 1e-3 * R,
        "dot {dw}x{dh}, want {want_d}"
    );

    // `rot(e, u_time * 6)`: at PI/9 the wobble is zero (sin(PI)) and the spin is 2PI/3, so the
    // dot moves to `0.054 * (cos 2PI/3, sin 2PI/3)` while the ring stays put.
    let turned = draw(dazed_at(0.3, std::f32::consts::PI / 9.0));
    let ink = fills_of(&turned, INK);
    let dot = ink.iter().find(|l| l.len() == 1).expect("turned dot");
    let a = 6.0 * std::f32::consts::PI / 9.0;
    let want = world([
        se::EYE_AT[0] + se::SNAKE_EYE * 0.2 * a.cos(),
        se::EYE_AT[1] + se::SNAKE_EYE * 0.2 * a.sin(),
    ]);
    let got = centre(dot);
    assert!(
        (got[0] - want[0]).abs() < 2e-3 * R && (got[1] - want[1]).abs() < 2e-3 * R,
        "spun dot {got:?}, want {want:?}"
    );
}

#[test]
fn snake_calm_and_daze_at_the_threshold_are_byte_identical() {
    let rest = draw(Motion::REST);
    let zero = draw(dazed_at(0.0, 0.0));
    let at = draw(dazed_at(0.2, 0.0));
    assert_eq!(rest.ops, zero.ops, "daze 0 changed the calm snake");
    assert_eq!(rest.ops, at.ops, "daze 0.2 crossed the > 0.2 threshold");
    assert_eq!(
        format!("{:?}", rest.ops),
        format!("{:?}", at.ops),
        "threshold snake is not byte-identical"
    );
}

#[test]
fn snake_daze_above_half_still_draws_rings_not_the_dead_shut_line() {
    // The brief's premise is wrong: `v_pose.z > 0.5` is the dead-snake flag (`!0` at :27505),
    // not daze. A live dazed snake above 0.5 keeps the open white disc and the ring + dot.
    for daze in [0.5, 0.6, 1.0] {
        let sh = draw(dazed_at(daze, 0.0));
        assert_eq!(
            fills_of(&sh, SNAKE_WHITE).len(),
            1,
            "daze {daze} shut the live snake eye"
        );
        assert_eq!(fills_of(&sh, GLINT).len(), 0, "daze {daze} kept the glint");
        let ink = fills_of(&sh, INK);
        assert_eq!(ink.len(), 2, "daze {daze} ink fills: {}", ink.len());
        assert!(
            ink.iter().any(|l| l.len() == 2),
            "daze {daze} lost the ring"
        );
        assert!(ink.iter().any(|l| l.len() == 1), "daze {daze} lost the dot");
    }
}

#[test]
fn other_brushes_do_not_take_the_snake_daze_eye_branch() {
    let m = dazed_at(0.3, 0.0);
    for brush in 0..29u32 {
        if brush != SNAKE {
            assert!(
                !se::active(BrushId(brush), &m),
                "brush {brush} took the snake branch"
            );
        }
    }
    assert!(se::active(BrushId(SNAKE), &m));
    // A bean still draws its own daze face (two ring fills, one per eye) and no snake eye.
    let bean = draw_moved(0, AT, 26.0, Step::Left, m);
    let ink = fills_of(&bean, INK);
    assert_eq!(
        ink.iter().filter(|l| l.len() == 2).count(),
        2,
        "bean daze rings"
    );
}
