//! Banana peel, barrel and tree chips: the prop terrain kinds.

use super::Pt;
use super::geo::{INK, curve, ellipse, fill, ink_w, rounded_rect, stroke};
use rune::Shape;

pub(super) fn banana(sh: &mut Shape, b: (f32, f32, f32)) {
    // One filled silhouette traced from the reference peel (bbox 150x125 in
    // `ref-04-terrain.png`): stem at top, thick upright body, a small flap
    // sticking left midway, and the two fallen flaps at the base, left-down
    // and right-flat. Mapped into the art box scaled 0.86 wide by 0.70 tall,
    // so the painted height/width stays at the reference ratio.
    let m = |p: Pt| [0.07 + p[0] * 0.86, 0.16 + p[1] * 0.70];
    let raw: [Pt; 21] = [
        [0.28, 0.04],
        [0.37, 0.02],
        [0.41, 0.07],
        [0.40, 0.13],
        [0.49, 0.22],
        [0.54, 0.42],
        [0.58, 0.60],
        [0.68, 0.67],
        [0.96, 0.73],
        [0.995, 0.77],
        [0.90, 0.80],
        [0.46, 0.79],
        [0.34, 0.98],
        [0.08, 0.97],
        [0.01, 0.92],
        [0.06, 0.87],
        [0.27, 0.68],
        [0.27, 0.60],
        [0.06, 0.59],
        [0.03, 0.52],
        [0.27, 0.47],
    ];
    // Continue up the body's left edge from the middle flap back to the stem.
    let mut body: Vec<Pt> = raw.iter().map(|&p| m(p)).collect();
    body.push(m([0.28, 0.24]));
    body.push(m([0.29, 0.10]));
    fill(sh, b, &body, (0.95, 0.86, 0.23));
    stroke(sh, b, &body, true, ink_w(b), INK);
    let on = |pts: &[Pt]| -> Vec<Pt> { pts.iter().map(|&p| m(p)).collect() };
    let thin = (b.2 * 0.045).clamp(0.7, 2.0);
    // Olive shade down the shaded right side of the upright body.
    let shade = curve([0.47, 0.27], [0.51, 0.44], [0.53, 0.61], 10);
    stroke(sh, b, &on(&shade), false, thin * 1.5, (0.58, 0.53, 0.27));
    // Pale inner rind along the body's left edge.
    let rind = curve([0.33, 0.30], [0.31, 0.48], [0.33, 0.65], 8);
    stroke(sh, b, &on(&rind), false, thin, (0.90, 0.86, 0.66));
    // Stem centreline, brown against the yellow shoulder it grows from,
    // with a dark cap on the knobbed tip.
    stroke(
        sh,
        b,
        &on(&[[0.33, 0.05], [0.37, 0.10], [0.41, 0.19]]),
        false,
        thin,
        (0.42, 0.32, 0.16),
    );
    stroke(
        sh,
        b,
        &on(&[[0.31, 0.04], [0.38, 0.03]]),
        false,
        thin * 0.9,
        INK,
    );
    // Dark underside of the right-hand fallen flap.
    let under = curve([0.64, 0.71], [0.81, 0.75], [0.94, 0.77], 8);
    stroke(sh, b, &on(&under), false, thin * 1.2, (0.58, 0.53, 0.27));
    // Centreline of the small leftward flap.
    let mid = curve([0.26, 0.53], [0.17, 0.53], [0.09, 0.55], 6);
    stroke(sh, b, &on(&mid), false, thin * 0.8, INK);
    // Pale centreline of the bottom-left fallen flap.
    let fallen = curve([0.36, 0.89], [0.20, 0.93], [0.09, 0.94], 6);
    stroke(sh, b, &on(&fallen), false, thin, (0.90, 0.86, 0.66));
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
