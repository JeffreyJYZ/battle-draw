//! The `moodMarks` overlay, drawn: a frightened face sweats and the drop slides, an angry one
//! fumes and the mark throbs. Each test reads the built `Shape` back.

use super::layers_fixture::{draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::mood_marks as mm;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// One body radius at the fixture's 26-point quad (`quad / 6`).
const R: f32 = 26.0 / 6.0;

fn moved(brush: u32, m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
}

fn has(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| same((x.r, x.g, x.b), c))
}

fn fills_of(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> Vec<Vec<[f32; 2]>> {
    f.iter()
        .filter(|(x, _)| same((x.r, x.g, x.b), c))
        .map(|(_, p)| p.clone())
        .collect()
}

fn bbox(pts: &[[f32; 2]]) -> (f32, f32, f32, f32) {
    let (mut x0, mut x1) = (f32::MAX, f32::MIN);
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    (x0, y0, x1, y1)
}

fn centre(pts: &[[f32; 2]]) -> [f32; 2] {
    let (x0, y0, x1, y1) = bbox(pts);
    [0.5 * (x0 + x1), 0.5 * (y0 + y1)]
}

#[test]
fn a_frightened_face_sweats_and_the_drop_slides() {
    assert!(
        !has(&moved(0, Motion::REST), mm::SWEAT_COLOR),
        "a calm face sweats"
    );
    let at = |t| {
        fills_of(
            &moved(
                0,
                Motion {
                    mood: 1.0,
                    time: t,
                    ..Motion::REST
                },
            ),
            mm::SWEAT_COLOR,
        )
    };
    let a = at(0.0);
    let b = at(0.4);
    assert_eq!(a.len(), 1, "one sweat drop, not {}", a.len());
    assert_eq!(b.len(), 1, "one sweat drop, not {}", b.len());
    let (ca, cb) = (centre(&a[0]), centre(&b[0]));
    // The drop hangs at x 0.95 body radii, its own outline about y -0.05 around its anchor.
    assert!(
        (ca[0] - (AT.x + mm::SWEAT_AT[0] * R)).abs() < 0.15 * R,
        "drop x {} is not the anchor's",
        ca[0]
    );
    // `fract(u_time*1.5)*0.4`: 0.4 s in, fract 0.6, so it has slid 0.24 body radii down.
    assert!(
        (cb[1] - ca[1] - 0.24 * R).abs() < 0.05 * R,
        "drop slid {} points, not {}",
        cb[1] - ca[1],
        0.24 * R
    );
}

#[test]
fn an_angry_face_fumes_and_the_mark_throbs() {
    assert!(
        !has(&moved(0, Motion::REST), mm::ANGER_COLOR),
        "a calm face fumes"
    );
    let at = |t| {
        fills_of(
            &moved(
                0,
                Motion {
                    mood: -1.0,
                    time: t,
                    ..Motion::REST
                },
            ),
            mm::ANGER_COLOR,
        )
        .concat()
    };
    let calm = at(0.0);
    // `abs(q - at)` mirrors the one corner into four strokes.
    assert_eq!(
        fills_of(
            &moved(
                0,
                Motion {
                    mood: -1.0,
                    time: 0.0,
                    ..Motion::REST
                },
            ),
            mm::ANGER_COLOR
        )
        .len(),
        4,
        "the anger mark is not four strokes"
    );
    let (x0, _, x1, _) = bbox(&calm);
    // At `u_time = PI/20`, `sin(u_time*10) = 1`: the mark swells by 12%, its stroke's 0.11
    // thickness held, so the span grows by `0.46 * 0.12` body radii.
    let (y0, _, y1, _) = bbox(&at(std::f32::consts::PI / 20.0));
    let (w0, w1) = (x1 - x0 - 0.11 * R, y1 - y0 - 0.11 * R);
    assert!(
        (w1 - w0 * 1.12).abs() < 1e-3 * R,
        "the mark did not throb: {w0} then {w1}"
    );
}
