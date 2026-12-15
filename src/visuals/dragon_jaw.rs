//! A Dragon's open jaws: the shader's mouth, lower jaw, tongue and teeth (`dragonBean`, `:22213`).
//!
//! `jaws` swings the lower jaw `gape = 0.55 * jaws` about `DRAGON_HINGE`, in the head's frame.
//! The head frame's translate, `n2` mix and `-0.15*jaws + pitch` turn are applied by the body
//! warp (`dragon_warp.rs`), so the jaw's shapes are written in the head's rest frame and mapped
//! through the same warp as the body. The mouth is folded into the layers' even-odd fill as a
//! see-through hole (`mouth_loop`), with only the tongue, jaw and teeth painted inside it.

use super::warp::field_at;
use super::{Colour, DRAGON_HEAD, DRAGON_HEAD_REST, DRAGON_HINGE, Leap, fill, turn_sc};
use crate::visuals::frame::Frame;
use crate::visuals::giant_hoist::taper;

/// The tongue, `vec3(0.82, 0.32, 0.38)` with no fire to glow it (`:22213`).
const TONGUE: Colour = (0.82, 0.32, 0.38);
/// The teeth, the palette's `IVORY` (`:22213`).
const IVORY: Colour = (0.984, 0.98, 0.965);
/// The shader's upper mouth corner, `tipU = (0.9, 0.1)` (`shader:1434-1449`).
pub(crate) const TIP_U: [f32; 2] = [0.9, 0.1];

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// The head's rest frame: `h` scaled by `DRAGON_HEAD` about `n2` at `jaws = 0` (`:22213`).
fn rest_g(p: [f32; 2]) -> [f32; 2] {
    [
        DRAGON_HEAD_REST[0] + DRAGON_HEAD * p[0],
        DRAGON_HEAD_REST[1] + DRAGON_HEAD * p[1],
    ]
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

/// The gum line's height along the lower jaw, the shader's `jawTop` (`:22213`): the jaw's middle
/// line less its thickness, narrowing to its tip.
fn jaw_top(x: f32) -> f32 {
    let u = x / 0.72;
    0.03 + 0.01 * u - (0.13 - 0.06 * u) + 0.015
}

/// The mouth triangle in the field, `sdTriRough(h, HINGE + (-0.06,-0.03), tipU, tipL)`
/// (`shader:1434-1449`). Folded into each layer's path, its even-odd contour cuts the hole the
/// shader makes with `acc *= 1 - clamp(0.5 - gap/aa, 0, 1)`.
pub(crate) fn mouth_loop(f: &Frame, l: &Leap) -> Vec<[f32; 2]> {
    let gape = 0.55 * l.jaws;
    let tip_l = add(
        DRAGON_HINGE,
        [
            gape.cos() * 0.76 + gape.sin() * 0.01,
            gape.sin() * 0.76 - gape.cos() * 0.01,
        ],
    );
    [add(DRAGON_HINGE, [-0.06, -0.03]), TIP_U, tip_l]
        .into_iter()
        .map(rest_g)
        .map(|p| field_at(f, l, p))
        .collect()
}

/// The jaws, tongue and teeth, while they are open (the shader's `if (jaws > 0.05)`).
pub(super) fn draw(shape: &mut rune::Shape, f: &Frame, l: &Leap, body: Colour) {
    if l.jaws <= 0.05 {
        return;
    }
    let gape = 0.55 * l.jaws;
    let (gs, gc) = (-gape).sin_cos();
    // The lower jaw turns about the hinge in the head's frame; the body warp does the head.
    let hj = |p: [f32; 2]| field_at(f, l, rest_g(add(DRAGON_HINGE, turn_sc(p, gs, gc))));
    let h = |p: [f32; 2]| field_at(f, l, rest_g(p));

    // The tongue, then the jaw and its teeth, inside the cut the layers left open.
    let mut tongue = Vec::new();
    taper(&mut tongue, [0.08, -0.1], [0.5, -0.07], 0.07, 0.035);
    fill(shape, tongue.into_iter().map(&hj).collect(), TONGUE);
    let mut jaw = Vec::new();
    taper(&mut jaw, [0.0, 0.03], [0.72, 0.04], 0.13, 0.07);
    let jaw: Vec<[f32; 2]> = jaw.into_iter().map(&hj).collect();
    super::rim(shape, &jaw, f);
    fill(shape, jaw, (body.0 * 0.85, body.1 * 0.85, body.2 * 0.85));

    // Its lower teeth, up from its jaw, and its upper, down from its upper jaw.
    let lower = teeth(0.22, 0.66, 0.5, jaw_top, -0.1);
    fill(shape, lower.into_iter().map(&hj).collect(), IVORY);
    let upper = teeth(0.3, 0.56, 0.0, |_| 0.14, 0.1);
    fill(shape, upper.into_iter().map(&h).collect(), IVORY);
}
