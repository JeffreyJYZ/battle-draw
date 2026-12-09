//! The tree's canopy as its own loop: the part of `SHAPE_28` the perch cutaway carries in front.
//!
//! `treeBean` (`c3e6031.pretty.js:22213`) is a trunk, roots, boughs and a canopy of five `smin`'d
//! circles, painted as one body. The perch branch needs the canopy on its own: the leaves in front
//! of a climber, cut where it sits among them (`PERCH_LEAF_BOTTOM/TOP/R`, `APE_HANG_LEAF`). The
//! circles and the `smin` are transcribed here from the same SDF the geometry file was generated
//! from (`tools/geom/shapes.ts`, brush 28), and the outline is walked from that formula so it
//! follows the drawn tree exactly.

use super::BrushId;
use super::frame::Frame;
use crate::types::Vec2;
use std::sync::OnceLock;

/// The shader's polynomial smooth minimum, as `treeBean` composes the canopy.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - 0.25 * k * h * h
}

/// Distance to a circle in the canopy's own frame, body radii from the tree's feet, -y up.
fn circle(p: [f32; 2], c: [f32; 2], r: f32) -> f32 {
    ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r
}

/// The canopy's SDF at `p`, exactly the `canopy` term of `treeBean`: five circles joined by
/// `smin` at `k = 0.15`, in the shader's own nesting.
pub fn canopy_sdf(p: [f32; 2]) -> f32 {
    let a = smin(
        circle(p, [0.0, -2.2], 0.85),
        circle(p, [-0.62, -1.9], 0.62),
        0.15,
    );
    let b = smin(a, circle(p, [0.64, -1.98], 0.64), 0.15);
    let c = smin(b, circle(p, [0.1, -2.6], 0.58), 0.15);
    smin(c, circle(p, [-0.3, -1.5], 0.45), 0.15)
}

/// The canopy's outline in body radii: for each of `N` rays from a point inside it, the outermost
/// crossing of [`canopy_sdf`], bisected. Walked once and kept: the shape is fixed.
pub fn canopy_loop() -> &'static [[f32; 2]] {
    static L: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    L.get_or_init(|| {
        const N: usize = 64;
        /// Inside the canopy at every part of its outline.
        const START: [f32; 2] = [0.0, -2.05];
        let mut out = Vec::with_capacity(N);
        for i in 0..N {
            let a = i as f32 / N as f32 * std::f32::consts::TAU;
            let (dx, dy) = (a.cos(), a.sin());
            let mut hit = 0.0f32;
            let mut prev = canopy_sdf(START);
            let mut r = 0.0f32;
            while r < 2.0 {
                r += 0.02;
                let d = canopy_sdf([START[0] + dx * r, START[1] + dy * r]);
                if prev < 0.0 && d >= 0.0 {
                    hit = r;
                }
                prev = d;
            }
            let (mut lo, mut hi) = ((hit - 0.02).max(0.0), hit);
            for _ in 0..10 {
                let mid = 0.5 * (lo + hi);
                let p = [START[0] + dx * mid, START[1] + dy * mid];
                if canopy_sdf(p) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let r = 0.5 * (lo + hi);
            out.push([START[0] + dx * r, START[1] + dy * r]);
        }
        out
    })
}

/// The trunk's half-width at its base, in body radii: `treeBean`'s trunk taper starts at
/// `ra = 0.25` and ends at `0.13` (`c3e6031.pretty.js:22213`, `sdTaper(g, vec2(0, -0.02),
/// vec2(0, -1.75), 0.25, 0.13)`).
pub const TRUNK_BASE_R: f32 = 0.25;

/// The canopy's width in body radii, its widest span across.
pub fn canopy_width() -> f32 {
    let mut lo = f32::MAX;
    let mut hi = f32::MIN;
    for p in canopy_loop() {
        lo = lo.min(p[0]);
        hi = hi.max(p[0]);
    }
    hi - lo
}

/// The reference's canopy-to-trunk ratio: the canopy's full width over the trunk's width at
/// its base, both from `treeBean`'s own SDF.
pub fn canopy_trunk_ratio() -> f32 {
    canopy_width() / (2.0 * TRUNK_BASE_R)
}

/// The canopy in field points, on the same frame `draw_terrain` draws the tree in: centred on the
/// tree's footprint `pos`, `scale` points across.
pub fn canopy_points(pos: Vec2, scale: f32) -> Vec<[f32; 2]> {
    let f: Frame = super::silhouette::terrain_frame(BrushId(28), pos, scale);
    canopy_loop().iter().map(|&p| f.at(p[0], p[1])).collect()
}
