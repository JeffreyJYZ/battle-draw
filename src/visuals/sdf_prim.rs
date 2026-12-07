//! The signed-distance primitives the reference shader is built from, transcribed so the coverage
//! test can re-evaluate a shape's SDF without a second, hand-kept table. Pure functions; the
//! primitive tree that calls them lives in `sdf.rs`.

pub(super) fn rot(p: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [c * p[0] + s * p[1], -s * p[0] + c * p[1]]
}

pub(super) fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - 0.25 * k * h * h
}

pub(super) fn sd_ellipse(p: [f32; 2], r: [f32; 2]) -> f32 {
    let k0 = ((p[0] / r[0]).powi(2) + (p[1] / r[1]).powi(2)).sqrt();
    let k1 = ((p[0] / (r[0] * r[0])).powi(2) + (p[1] / (r[1] * r[1])).powi(2)).sqrt();
    k0 * (k0 - 1.0) / k1
}

pub(super) fn sd_box(p: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = p[0].abs() - b[0];
    let dy = p[1].abs() - b[1];
    (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0)
}

pub(super) fn sd_taper(p: [f32; 2], a: [f32; 2], b: [f32; 2], ra: f32, rb: f32) -> f32 {
    let pa = [p[0] - a[0], p[1] - a[1]];
    let ba = [b[0] - a[0], b[1] - a[1]];
    let den = (ba[0] * ba[0] + ba[1] * ba[1]).max(1e-6);
    let h = ((pa[0] * ba[0] + pa[1] * ba[1]) / den).clamp(0.0, 1.0);
    let d = ((pa[0] - ba[0] * h).powi(2) + (pa[1] - ba[1] * h).powi(2)).sqrt();
    d - (ra + (rb - ra) * h)
}

pub(super) fn sd_poly(p: [f32; 2], vs: &[[f32; 2]]) -> f32 {
    let mut d = (p[0] - vs[0][0]).powi(2) + (p[1] - vs[0][1]).powi(2);
    let mut s = 1.0;
    let n = vs.len();
    for i in 0..n {
        let j = (i + n - 1) % n;
        let vi = vs[i];
        let vj = vs[j];
        let e = [vj[0] - vi[0], vj[1] - vi[1]];
        let w = [p[0] - vi[0], p[1] - vi[1]];
        let t =
            ((w[0] * e[0] + w[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-9)).clamp(0.0, 1.0);
        let b = [w[0] - e[0] * t, w[1] - e[1] * t];
        d = d.min(b[0] * b[0] + b[1] * b[1]);
        let c1 = p[1] >= vi[1];
        let c2 = p[1] < vj[1];
        let c3 = e[0] * w[1] > e[1] * w[0];
        if (c1 && c2 && c3) || (!c1 && !c2 && !c3) {
            s = -s;
        }
    }
    s * d.sqrt()
}
