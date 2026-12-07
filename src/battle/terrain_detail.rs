//! Shared geometry for the terrain shading detail: the mask as polygons, scanline chords,
//! inside tests, and segment clipping.
//!
//! The three ground shaders paint over a per-cell mask texture with px-sized features
//! (`walls.frag` `c3e6031.pretty.js:22228`, `water.frag` `:22220`, `ice.frag` `:22224`). This port
//! has no mask texture and no per-pixel derivative, so every element here is rebuilt as geometry
//! from the same formulas: a feature that is a function of position becomes a polygon or a
//! polyline, clipped to the mask's own outline. A feature that is genuinely per-pixel noise is
//! named as approximated where it is drawn.

use crate::types::{BrushId, Vec2};
use crate::visuals;

/// One closed loop in field points.
pub type Poly = Vec<[f32; 2]>;

/// One field's point budget for a single terrain prop's detail, so a big stamp cannot blow the
/// frame: each element stops sampling once it has spent this.
pub const POINT_BUDGET: usize = 512;

/// The terrain mask's loops in field points, through the same frame the fill uses.
pub fn mask(brush: BrushId, pos: Vec2, quad: f32) -> Vec<Poly> {
    visuals::terrain_outline(brush, pos, quad)
}

/// Even-odd inside test over the mask's loops: the same rule the even-odd fill draws.
pub fn inside(loops: &[Poly], p: [f32; 2]) -> bool {
    let mut c = false;
    for l in loops {
        let n = l.len();
        for i in 0..n {
            let a = l[i];
            let b = l[(i + n - 1) % n];
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                c = !c;
            }
        }
    }
    c
}

fn spans_of(mut v: Vec<f32>) -> Vec<(f32, f32)> {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v.as_chunks::<2>()
        .0
        .iter()
        .map(|c| (c[0], c[1]))
        .filter(|c| c.1 > c.0)
        .collect()
}

/// The mask's inside spans along a horizontal line `y`, left to right: `(x0, x1)` pairs. A hole
/// (the ice sheet's chip) splits one span into two, exactly as the even-odd fill cuts it.
pub fn spans_x(loops: &[Poly], y: f32) -> Vec<(f32, f32)> {
    let mut xs = Vec::new();
    for l in loops {
        let n = l.len();
        for i in 0..n {
            let a = l[i];
            let b = l[(i + n - 1) % n];
            if (a[1] > y) != (b[1] > y) {
                xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
            }
        }
    }
    spans_of(xs)
}

/// The mask's inside spans along a vertical line `x`, top to bottom.
pub fn spans_y(loops: &[Poly], x: f32) -> Vec<(f32, f32)> {
    let mut ys = Vec::new();
    for l in loops {
        let n = l.len();
        for i in 0..n {
            let a = l[i];
            let b = l[(i + n - 1) % n];
            if (a[0] > x) != (b[0] > x) {
                ys.push(a[1] + (x - a[0]) / (b[0] - a[0]) * (b[1] - a[1]));
            }
        }
    }
    spans_of(ys)
}

/// The mask's bounding box as `(x0, y0, x1, y1)`.
pub fn bbox(loops: &[Poly]) -> (f32, f32, f32, f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for l in loops {
        for p in l {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
    }
    (x0, y0, x1, y1)
}

/// The runs of a segment `a..b` that lie inside the mask, sampled every `step` px: each run a
/// polyline. The diagonal counterpart of `spans_x`, for an element that is not axis-aligned.
pub fn clip_segment(loops: &[Poly], a: [f32; 2], b: [f32; 2], step: f32) -> Vec<Poly> {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    if len <= 0.0 {
        return Vec::new();
    }
    let n = ((len / step.max(0.1)).ceil() as usize).clamp(1, POINT_BUDGET);
    let mut out = Vec::new();
    let mut run: Poly = Vec::new();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        if inside(loops, p) {
            run.push(p);
        } else if run.len() >= 2 {
            out.push(std::mem::take(&mut run));
        } else {
            run.clear();
        }
    }
    if run.len() >= 2 {
        out.push(run);
    }
    out
}

/// A polyline stroked into the shape.
pub fn line(sh: &mut rune::Shape, pts: &[[f32; 2]], width: f32, color: rune::Color) {
    if pts.len() >= 2 {
        *sh = std::mem::take(sh).stroke_with(
            pts.to_vec(),
            false,
            width,
            rune::shape::LineCap::Round,
            color,
        );
    }
}

/// An opaque colour from an `(r, g, b)` triple, each channel clamped.
pub fn rgba(c: (f32, f32, f32)) -> rune::Color {
    rune::Color {
        r: c.0.clamp(0.0, 1.0),
        g: c.1.clamp(0.0, 1.0),
        b: c.2.clamp(0.0, 1.0),
        a: 1.0,
    }
}

/// A colour at alpha `a`.
pub fn alpha(c: (f32, f32, f32), a: f32) -> rune::Color {
    rune::Color {
        r: c.0.clamp(0.0, 1.0),
        g: c.1.clamp(0.0, 1.0),
        b: c.2.clamp(0.0, 1.0),
        a: a.clamp(0.0, 1.0),
    }
}

/// A colour scaled by `k`, the shader's `c * k` lighting.
pub fn tint(c: (f32, f32, f32), k: f32) -> rune::Color {
    rgba((c.0 * k, c.1 * k, c.2 * k))
}

/// The shader's `smoothstep(a, b, x)`: the 0..1 ramp between two edges.
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Linear mix of two colours, the shader's `mix(a, b, t)`.
pub fn mix(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}
