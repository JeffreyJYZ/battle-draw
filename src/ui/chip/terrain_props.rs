//! Banana peel, barrel and tree chips: the prop terrain kinds.

use super::Pt;
use super::geo::{INK, curve, ellipse, fill, ink_w, rounded_rect, stroke};
use rune::Shape;

pub(super) fn banana(sh: &mut Shape, b: (f32, f32, f32)) {
    let w = (b.2 * 0.105).clamp(1.2, 4.0);
    let yellow = (0.95, 0.82, 0.23);
    // The two fallen peels lie flat and wide; the upright peel is narrower and curls at the tip.
    let fallen = [
        curve([0.54, 0.62], [0.70, 0.70], [0.92, 0.70], 10),
        curve([0.46, 0.62], [0.26, 0.69], [0.08, 0.77], 10),
        curve([0.48, 0.60], [0.34, 0.55], [0.21, 0.58], 8),
    ];
    let upright = curve([0.50, 0.58], [0.44, 0.34], [0.57, 0.20], 10);
    for p in fallen.iter().chain([&upright]) {
        let pw = if p.len() > 9 && std::ptr::eq(p, &upright) {
            w * 0.7
        } else {
            w
        };
        stroke(sh, b, p, false, pw + ink_w(b) * 1.1, INK);
        stroke(sh, b, p, false, pw, yellow);
    }
    stroke(
        sh,
        b,
        &[[0.54, 0.27], [0.58, 0.20]],
        false,
        w * 0.55,
        (0.42, 0.32, 0.16),
    );
}

pub(super) fn barrel(sh: &mut Shape, b: (f32, f32, f32)) {
    let body = rounded_rect(0.25, 0.20, 0.75, 0.83, 0.06);
    fill(sh, b, &body, (0.75, 0.16, 0.11));
    stroke(sh, b, &body, true, ink_w(b), INK);
    let lid = ellipse(0.50, 0.205, 0.25, 0.055, 24);
    fill(sh, b, &lid, (0.85, 0.31, 0.22));
    stroke(sh, b, &lid, true, ink_w(b) * 0.8, INK);
    for y in [0.40, 0.66] {
        let hoop = curve([0.26, y], [0.50, y + 0.045], [0.74, y], 8);
        stroke(sh, b, &hoop, false, ink_w(b) * 1.1, (0.49, 0.10, 0.07));
    }
    stroke(
        sh,
        b,
        &[[0.33, 0.30], [0.33, 0.74]],
        false,
        ink_w(b) * 0.8,
        (0.88, 0.42, 0.33),
    );
    let diamond = [[0.50, 0.41], [0.66, 0.54], [0.50, 0.67], [0.34, 0.54]];
    fill(sh, b, &diamond, (1.0, 0.85, 0.30));
    stroke(sh, b, &diamond, true, ink_w(b) * 0.7, INK);
    stroke(
        sh,
        b,
        &[[0.50, 0.505], [0.50, 0.565]],
        false,
        ink_w(b) * 0.9,
        INK,
    );
    stroke(
        sh,
        b,
        &[[0.50, 0.59], [0.50, 0.60]],
        false,
        ink_w(b) * 0.9,
        INK,
    );
}

pub(super) fn tree(sh: &mut Shape, b: (f32, f32, f32)) {
    let trunk = [[0.46, 0.52], [0.54, 0.52], [0.59, 0.89], [0.41, 0.89]];
    fill(sh, b, &trunk, (0.43, 0.29, 0.19));
    stroke(sh, b, &trunk, true, ink_w(b) * 0.8, INK);
    let canopy: Vec<Pt> = (0..28)
        .map(|i| {
            let a = 2.0 * std::f32::consts::PI * i as f32 / 28.0;
            let r = 1.0 + 0.09 * (3.0 * a + 1.0).sin();
            [0.50 + 0.35 * r * a.cos(), 0.36 + 0.30 * r * a.sin()]
        })
        .collect();
    fill(sh, b, &canopy, (0.39, 0.62, 0.29));
    stroke(sh, b, &canopy, true, ink_w(b), INK);
    let shade = curve([0.62, 0.52], [0.76, 0.58], [0.72, 0.66], 8);
    stroke(sh, b, &shade, false, ink_w(b) * 0.7, (0.29, 0.50, 0.23));
    let light = curve([0.32, 0.24], [0.40, 0.16], [0.50, 0.17], 8);
    stroke(sh, b, &light, false, ink_w(b) * 0.7, (0.56, 0.76, 0.46));
}
