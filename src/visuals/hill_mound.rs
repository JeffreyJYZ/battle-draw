//! The ant hill's mound: the shader's own SDF, and its outline.
//!
//! Split from `hill.rs` so the formula and the painting stay two readable files. Everything here
//! is in body radii from the hill's feet, -y up, exactly the shader's `g` frame. The shading marks
//! the shader paints over the mound are rebuilt in `hill_shade.rs`.

/// `smin(a, b, k)`: the shader's polynomial smooth minimum.
pub(super) fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - 0.25 * k * h * h
}

/// `sdEllipse(p, r)`, the shader's cheap (but exact on the boundary) ellipse distance.
fn sd_ellipse(p: [f32; 2], r: [f32; 2]) -> f32 {
    let k0 = (p[0] / r[0]).hypot(p[1] / r[1]);
    let k1 = (p[0] / (r[0] * r[0])).hypot(p[1] / (r[1] * r[1]));
    if k1 == 0.0 {
        return 0.0;
    }
    k0 * (k0 - 1.0) / k1
}

/// The mound's SDF at `p`, exactly as `antHillBean` writes it (`c3e6031.pretty.js:22213`):
/// `smin(foot, cone * 0.85, 0.3)`, the cone smoothed with a top ellipse by 0.25.
pub fn mound_sdf(p: [f32; 2], hgt: f32) -> f32 {
    let foot = sd_ellipse(p, [1.0, 0.58]);
    let q = [p[0], p[1] + hgt];
    let cone = (q[0].abs() * (hgt + 0.25) - (q[1] + 0.06) * 0.92).max(p[1] - 0.2);
    let cone = smin(cone, sd_ellipse([q[0], q[1] - 0.08], [0.34, 0.16]), 0.25);
    smin(foot, cone * 0.85, 0.3)
}

/// The mound's outline in body radii: for each of `N` rays from a point inside it, the outermost
/// crossing of [`mound_sdf`].
pub(super) fn mound_loop(hgt: f32) -> Vec<[f32; 2]> {
    const N: usize = 72;
    /// A point inside the mound at every height.
    const START: [f32; 2] = [0.0, -0.1];
    let mut out = Vec::with_capacity(N);
    for i in 0..N {
        let a = i as f32 / N as f32 * std::f32::consts::TAU;
        let (dx, dy) = (a.cos(), a.sin());
        // A coarse scan for the last sign change along the ray, then a short bisection: the
        // mound is one blob, so its outer boundary is the last crossing.
        let mut hit = 0.0f32;
        let mut prev = mound_sdf(START, hgt);
        let mut r = 0.0f32;
        while r < 1.8 {
            r += 0.02;
            let d = mound_sdf([START[0] + dx * r, START[1] + dy * r], hgt);
            if prev < 0.0 && d >= 0.0 {
                hit = r;
            }
            prev = d;
        }
        let (mut lo, mut hi) = ((hit - 0.02).max(0.0), hit);
        for _ in 0..10 {
            let mid = 0.5 * (lo + hi);
            if mound_sdf([START[0] + dx * mid, START[1] + dy * mid], hgt) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let r = 0.5 * (lo + hi);
        out.push([START[0] + dx * r, START[1] + dy * r]);
    }
    out
}
