//! The ant hill's shading marks, rebuilt as polygons: its darker near side and its grain dots.
//!
//! `antHillBean` (`c3e6031.pretty.js:22213`) paints two things over the mound that are functions
//! of position, not textures:
//!
//! - a darker near side, `max(mound + OL, -sdEllipse(g - (-0.1, -0.7 hgt), (0.7, 0.32 + 0.5 hgt)))`,
//!   `mix(dirt, black, 0.15)`;
//! - grains of dirt on a `floor(g * 9.0)` cell grid, each cell's `hillHash` picking a dark dot
//!   (`grain > 0.86`, radius `0.17` cells) or a pale one (`grain < 0.1`, radius `0.12`, offset
//!   `-0.2` cells).
//!
//! Both are rebuilt here from those formulas. The approximation left is the antialiased edge: a
//! vector fill has a hard boundary where the shader fades one over a pixel.

use crate::visuals::hill_mound::mound_sdf;
use rune::Color;

/// An opaque colour from an `(r, g, b)` triple.
pub(super) fn rgba(c: (f32, f32, f32)) -> Color {
    Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a: 1.0,
    }
}

/// The shader's `mix(a, b, t)` on colour triples.
pub(super) fn mix(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

/// `hillHash` (`:22213`): `fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453)`, a per-cell value.
pub fn hill_hash(p: [f32; 2]) -> f32 {
    // The shader's literal, digit for digit; as f32 it rounds to 43758.545.
    #[allow(clippy::excessive_precision)]
    let v = (p[0] * 127.1 + p[1] * 311.7).sin() * 43758.5453;
    v - v.floor()
}

/// The grain grid: `floor(g * 9.0)`, so a cell is a ninth of a body radius across (`:22213`).
pub const GRAIN_CELLS: f32 = 9.0;
/// Points one grain dot spends: a four-point diamond. Sub-pixel at a hill's size, the dot is a
/// speck either way, so the cheap shape is the honest one.
pub const GRAIN_POINTS: usize = 4;
/// The grain budget for one hill, in points: a grown mound carries some fifty dots.
pub const GRAIN_BUDGET: usize = 192;
/// The two grains' radii, in cell units: the dark `0.17`, the pale `0.12` (`:22213`).
const GRAIN_R: (f32, f32) = (0.17, 0.12);
/// The shader's two grain thresholds: `0.86 - grain` for the dark dot, `grain - 0.1` for the pale.
const GRAIN_DARK: f32 = 0.86;
const GRAIN_LIGHT: f32 = 0.1;

/// One grain dot: where it sits in body radii, how big, and which of the shader's two it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    pub at: [f32; 2],
    pub r: f32,
    /// The pale grain (`grain - 0.1`), a fifth smaller and offset a fifth of a cell back.
    pub light: bool,
}

/// The shader's grain dots over the mound, in cell order, at most `budget / GRAIN_POINTS` of them.
///
/// A dot is drawn where its own cell's hash clears a threshold and the mound's ink edge leaves it
/// room, exactly the shader's `max(mound + OL, ...)`.
pub fn grains(hgt: f32, budget: usize) -> Vec<Grain> {
    let cap = budget / GRAIN_POINTS;
    let mut out = Vec::new();
    let (x0, x1) = (-1.1f32, 1.1f32);
    let (y0, y1) = (-hgt - 0.25, 0.68);
    let mut cy = (y0 * GRAIN_CELLS).floor() as i32;
    while (cy as f32 + 0.5) / GRAIN_CELLS <= y1 && out.len() < cap {
        let mut cx = (x0 * GRAIN_CELLS).floor() as i32;
        while (cx as f32 + 0.5) / GRAIN_CELLS <= x1 && out.len() < cap {
            let cell = [cx as f32 + 0.5, cy as f32 + 0.5];
            let grain = hill_hash([cx as f32, cy as f32]);
            let dot = if grain > GRAIN_DARK {
                Some((cell, GRAIN_R.0, false))
            } else if grain < GRAIN_LIGHT {
                Some(([cell[0] - 0.2, cell[1] - 0.2], GRAIN_R.1, true))
            } else {
                None
            };
            if let Some((c, r, light)) = dot {
                let at = [c[0] / GRAIN_CELLS, c[1] / GRAIN_CELLS];
                // The ink edge, OL_BASE, plus the dot's own radius must fit inside the mound.
                if mound_sdf(at, hgt) < -0.12 {
                    out.push(Grain {
                        at,
                        r: r / GRAIN_CELLS,
                        light,
                    });
                }
            }
            cx += 1;
        }
        cy += 1;
    }
    out
}

/// The shader's darker near side (`:22213`), as closed bands: the mound outside
/// `sdEllipse(g - (-0.1, -0.7 hgt), (0.7, 0.32 + 0.5 hgt))`, painted `mix(dirt, black, 0.15)`.
///
/// Found by casting rays from that ellipse's centre: along each one the band is the stretch
/// between the ellipse and the mound's own outline, so the result is the difference of the two
/// shapes (up to the ray count) rather than a scaled copy. The shader clips at `mound + OL`; this
/// uses the outline itself, half an ink width wider.
pub fn near_side(hgt: f32, mound: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    const RAYS: usize = 48;
    let c = [-0.1, -hgt * 0.7];
    let rad = [0.7, 0.32 + hgt * 0.5];
    let mut outer = [0.0f32; RAYS];
    let mut inner = [0.0f32; RAYS];
    let mut open = [false; RAYS];
    for i in 0..RAYS {
        let a = i as f32 / RAYS as f32 * std::f32::consts::TAU;
        let d = [a.cos(), a.sin()];
        inner[i] = 1.0 / ((d[0] / rad[0]).powi(2) + (d[1] / rad[1]).powi(2)).sqrt();
        outer[i] = ray_polygon(c, d, mound).unwrap_or(0.0);
        open[i] = outer[i] > inner[i] + 1e-3;
    }
    let mut seen = [false; RAYS];
    let mut out = Vec::new();
    for start in 0..RAYS {
        if seen[start] || !open[start] {
            continue;
        }
        let mut idx = Vec::new();
        let mut i = start;
        while open[i] && !seen[i] {
            seen[i] = true;
            idx.push(i);
            i = (i + 1) % RAYS;
        }
        if idx.len() < 2 {
            continue;
        }
        let mut poly = Vec::with_capacity(idx.len() * 2);
        for &i in &idx {
            poly.push(point_on(c, i, outer[i], RAYS));
        }
        for &i in idx.iter().rev() {
            poly.push(point_on(c, i, inner[i], RAYS));
        }
        out.push(poly);
    }
    out
}

fn point_on(c: [f32; 2], i: usize, r: f32, rays: usize) -> [f32; 2] {
    let a = i as f32 / rays as f32 * std::f32::consts::TAU;
    [c[0] + a.cos() * r, c[1] + a.sin() * r]
}

/// The furthest forward a ray from `c` meets a closed polygon, if it does at all.
fn ray_polygon(c: [f32; 2], d: [f32; 2], poly: &[[f32; 2]]) -> Option<f32> {
    let mut best: Option<f32> = None;
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let e = [q[0] - p[0], q[1] - p[1]];
        let den = d[0] * e[1] - d[1] * e[0];
        if den.abs() < 1e-6 {
            continue;
        }
        let pc = [p[0] - c[0], p[1] - c[1]];
        let t = (pc[0] * e[1] - pc[1] * e[0]) / den;
        let s = (pc[0] * d[1] - pc[1] * d[0]) / den;
        if t > 0.0 && (0.0..=1.0).contains(&s) && best.is_none_or(|b| t > b) {
            best = Some(t);
        }
    }
    best
}

#[cfg(test)]
#[path = "tests/hill_shade.rs"]
mod tests;
