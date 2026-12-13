//! Wall, water, ice and mines chips: the flat terrain kinds.

use super::geo::{INK, curve, ellipse, fill, ink_w, rounded_rect, stroke};
use rune::Shape;

pub(super) fn wall(sh: &mut Shape, b: (f32, f32, f32)) {
    let pts = rounded_rect(0.12, 0.34, 0.88, 0.67, 0.08);
    fill(sh, b, &pts, (0.30, 0.30, 0.31));
    stroke(sh, b, &pts, true, ink_w(b), INK);
    stroke(
        sh,
        b,
        &[[0.22, 0.42], [0.78, 0.42]],
        false,
        ink_w(b) * 0.7,
        (0.55, 0.55, 0.56),
    );
}

pub(super) fn water(sh: &mut Shape, b: (f32, f32, f32)) {
    let pts = [
        [0.50, 0.08],
        [0.60, 0.30],
        [0.74, 0.48],
        [0.81, 0.63],
        [0.78, 0.76],
        [0.69, 0.86],
        [0.57, 0.91],
        [0.50, 0.92],
        [0.43, 0.91],
        [0.31, 0.86],
        [0.22, 0.76],
        [0.19, 0.63],
        [0.26, 0.48],
        [0.40, 0.30],
    ];
    fill(sh, b, &pts, (0.43, 0.66, 0.86));
    stroke(sh, b, &pts, true, ink_w(b), INK);
    let shine = curve([0.35, 0.75], [0.28, 0.65], [0.31, 0.53], 6);
    stroke(
        sh,
        b,
        &shine,
        false,
        (b.2 * 0.055).clamp(0.8, 2.2),
        (1.0, 1.0, 1.0),
    );
}

pub(super) fn ice(sh: &mut Shape, b: (f32, f32, f32)) {
    let top_v = [0.50, 0.14];
    let right_t = [0.80, 0.32];
    let centre = [0.50, 0.50];
    let left_t = [0.20, 0.32];
    let right_b = [0.80, 0.68];
    let left_b = [0.20, 0.68];
    let bottom = [0.50, 0.86];
    let edge = (0.18, 0.29, 0.35);
    fill(sh, b, &[top_v, right_t, centre, left_t], (0.89, 0.96, 0.99));
    fill(sh, b, &[left_t, centre, bottom, left_b], (0.78, 0.91, 0.97));
    fill(
        sh,
        b,
        &[centre, right_t, right_b, bottom],
        (0.66, 0.84, 0.93),
    );
    for face in [
        &[top_v, right_t, centre, left_t][..],
        &[left_t, centre, bottom, left_b][..],
        &[centre, right_t, right_b, bottom][..],
    ] {
        stroke(sh, b, face, true, ink_w(b), edge);
    }
    stroke(
        sh,
        b,
        &[[0.42, 0.28], [0.52, 0.34], [0.58, 0.30]],
        false,
        ink_w(b) * 0.6,
        (0.62, 0.78, 0.86),
    );
}

pub(super) fn mines(sh: &mut Shape, b: (f32, f32, f32)) {
    let side = ellipse(0.50, 0.57, 0.36, 0.24, 28);
    fill(sh, b, &side, (0.29, 0.31, 0.19));
    stroke(sh, b, &side, true, ink_w(b), INK);
    let top = ellipse(0.50, 0.51, 0.36, 0.24, 28);
    fill(sh, b, &top, (0.40, 0.42, 0.25));
    stroke(sh, b, &top, true, ink_w(b), INK);
    let plate = ellipse(0.50, 0.51, 0.24, 0.155, 24);
    fill(sh, b, &plate, (0.49, 0.50, 0.34));
    stroke(sh, b, &plate, true, ink_w(b) * 0.8, INK);
    let centre = ellipse(0.50, 0.505, 0.075, 0.06, 18);
    fill(sh, b, &centre, (0.81, 0.21, 0.14));
    stroke(sh, b, &centre, true, ink_w(b) * 0.7, INK);
}
