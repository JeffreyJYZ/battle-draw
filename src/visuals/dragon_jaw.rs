//! A Dragon's open jaws: the shader's mouth, lower jaw, tongue and teeth (`dragonBean`, `:22213`).
//!
//! `jaws` swings the lower jaw `gape = 0.55 * jaws` about `DRAGON_HINGE`, in the head's frame
//! (`h = rot(g - n2, -0.15 * jaws + pitch) / DRAGON_HEAD`), and the mouth between the two jaws is
//! cut out and painted dark red with a tongue. A vector fill cannot cut, so the mouth is painted
//! over the closed jaw underneath and the drawn jaw hangs below it; PARITY.md records that.

use super::warp::field_at;
use super::{Colour, DRAGON_HEAD, DRAGON_HINGE, Leap, fill, turn_sc};
use crate::visuals::frame::Frame;
use crate::visuals::giant_hoist::taper;

/// The mouth's inside, `vec3(0.23, 0.12, 0.12)` (`:22213`).
const MOUTH: Colour = (0.23, 0.12, 0.12);
/// The tongue, `vec3(0.82, 0.32, 0.38)` with no fire to glow it (`:22213`).
const TONGUE: Colour = (0.82, 0.32, 0.38);
/// The teeth, the palette's `IVORY` (`:22213`).
const IVORY: Colour = (0.984, 0.98, 0.965);

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// The gum line's height along the lower jaw, the shader's `jawTop` (`:22213`): the jaw's middle
/// line less its thickness, narrowing to its tip.
fn jaw_top(x: f32) -> f32 {
    let u = x / 0.72;
    0.03 + 0.01 * u - (0.13 - 0.06 * u) + 0.015
}

/// One row of teeth as `dragonTeeth` leaves it (`:22213`): a gum line from `x0` to `x1` with a
/// zigzag `depth` off it, `phase` along.
fn teeth(x0: f32, x1: f32, phase: f32, gum: impl Fn(f32) -> f32, depth: f32) -> Vec<[f32; 2]> {
    const N: usize = 16;
    let at = |k: usize| x0 + (x1 - x0) * k as f32 / N as f32;
    let mut out = Vec::with_capacity(2 * N + 2);
    for k in 0..=N {
        let x = at(k);
        out.push([x, gum(x)]);
    }
    for k in (0..=N).rev() {
        let x = at(k);
        let z = 1.0 - 2.0 * ((x * 8.0 + phase).fract() - 0.5).abs();
        out.push([x, gum(x) + depth * z]);
    }
    out
}

/// The jaws, mouth and teeth, while they are open (the shader's `if (jaws > 0.05)`).
pub(super) fn draw(shape: &mut rune::Shape, f: &Frame, l: &Leap, body: Colour) {
    if l.jaws <= 0.05 {
        return;
    }
    // The head's middle, up its neck as the jaws open (`n2`, `:22213`).
    let n2 = [1.45 + 0.25 * l.jaws, -2.35 + 0.4 * l.jaws];
    // Into the head's frame, and back out: `h = rot(g - n2, head) / DRAGON_HEAD`. The two turns
    // are one angle each for the whole jaw, so their sine and cosine are taken once.
    let head = -0.15 * l.jaws;
    let (hs, hc) = (-head).sin_cos();
    let to_g = |p: [f32; 2]| {
        let q = turn_sc([p[0] * DRAGON_HEAD, p[1] * DRAGON_HEAD], hs, hc);
        [n2[0] + q[0], n2[1] + q[1]]
    };
    let gape = 0.55 * l.jaws;
    let (gs, gc) = (-gape).sin_cos();
    // `hj = rot(h - DRAGON_HINGE, gape)`, inverted: `h = DRAGON_HINGE + rot(hj, -gape)`.
    let hj_to_g = |hj: [f32; 2]| to_g(add(DRAGON_HINGE, turn_sc(hj, gs, gc)));
    let map = |p: [f32; 2]| field_at(f, l, p);

    // The gap between the jaws, out to both their tips (`gap`, `:22213`). The drawn snout
    // reaches 0.56 in `h` where the shader's reaches 0.9, so the upper tip is the drawn one.
    let tip_u = [0.56, 0.02];
    let tip_l = add(
        DRAGON_HINGE,
        [
            gape.cos() * 0.76 + gape.sin() * 0.01,
            gape.sin() * 0.76 - gape.cos() * 0.01,
        ],
    );
    let mouth = vec![add(DRAGON_HINGE, [-0.06, -0.03]), tip_u, tip_l];
    fill(
        shape,
        mouth.into_iter().map(|p| map(to_g(p))).collect(),
        MOUTH,
    );

    // The tongue, then the jaw over it.
    let mut tongue = Vec::new();
    taper(&mut tongue, [0.08, -0.1], [0.5, -0.07], 0.07, 0.035);
    fill(
        shape,
        tongue.into_iter().map(|p| map(hj_to_g(p))).collect(),
        TONGUE,
    );
    let mut jaw = Vec::new();
    taper(&mut jaw, [0.0, 0.03], [0.72, 0.04], 0.13, 0.07);
    let jaw: Vec<[f32; 2]> = jaw.into_iter().map(|p| map(hj_to_g(p))).collect();
    super::rim(shape, &jaw, f);
    fill(shape, jaw, (body.0 * 0.85, body.1 * 0.85, body.2 * 0.85));

    // Its lower teeth, up from its jaw, and its upper, down from its upper jaw.
    let lower = teeth(0.22, 0.66, 0.5, jaw_top, -0.1);
    fill(
        shape,
        lower.into_iter().map(|p| map(hj_to_g(p))).collect(),
        IVORY,
    );
    let upper = teeth(0.3, 0.56, 0.0, |_| 0.14, 0.1);
    fill(
        shape,
        upper.into_iter().map(|p| map(to_g(p))).collect(),
        IVORY,
    );
}
