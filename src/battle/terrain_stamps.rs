//! Barrel and mine stamps: each stamp paints its own object, so a row of them reads as
//! objects in a row and not as one band.
//!
//! The generic prop path filled the mask silhouette flat, and at stamp spacing the masks
//! touch: a barrel row became a tan plank with a scalloped top, a mine row an olive strip.
//! These two painters draw what the reference's own shapes carry (`v_shape == 44` for a
//! mine: a slanted disc, its darker side under its top, a pressure plate and its light;
//! a barrel as a hooped, bulging body), sized from the stamp radius the sim publishes, so
//! neighbours meet at their widest and part at their ends instead of dissolving into each
//! other. Painted layer only: nothing here reads or writes a sim cell.

use super::terrain_detail::{Poly, alpha, line, rgba, tint};
use crate::types::Vec2;
use rune::Shape;
use rune::shape::{FillRule, Path};

/// Ink for a prop's outline, the game's own dark (`INK` in the bundle's shaders).
const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);
/// A mine's colours (`MINE_BODY`, `MINE_PLATE`, `MINE_LIGHT`, `c3e6031.pretty.js:22209`).
const MINE_BODY: (f32, f32, f32) = (0.376, 0.408, 0.275);
const MINE_PLATE: (f32, f32, f32) = (0.502, 0.525, 0.384);
const MINE_LIGHT: (f32, f32, f32) = (0.922, 0.251, 0.157);
/// A mine disc's slant and side depth, in units of its radius (`MINE_SLANT`, `MINE_SIDE`
/// over `MINE_SIZE`).
const MINE_SLANT: f32 = 0.62;
const MINE_SIDE: f32 = 3.36 / 9.45;
/// How far a spike tip stands past the disc edge, in disc radii: clear at stamp size, so
/// a mine with spikes reads apart from the next one instead of running into it.
const SPIKE_REACH: f32 = 1.55;
const SPIKES: usize = 8;

/// A colour scaled by `k`, as a tuple for `rgba`/`alpha`.
fn shade(c: (f32, f32, f32), k: f32) -> (f32, f32, f32) {
    (c.0 * k, c.1 * k, c.2 * k)
}

fn fill(sh: &mut Shape, poly: Poly, color: rune::Color) {
    if poly.len() >= 3 {
        *sh =
            std::mem::take(sh).fill_path_with(&Path::new().polygon(poly), FillRule::NonZero, color);
    }
}

/// An ellipse outline of `n` points about `(cx, cy)`.
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, n: usize) -> Poly {
    (0..n)
        .map(|i| {
            let a = 2.0 * std::f32::consts::PI * i as f32 / n as f32;
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

fn outline(sh: &mut Shape, poly: &Poly, width: f32, color: rune::Color) {
    let mut pts = poly.clone();
    if let Some(first) = poly.first() {
        pts.push(*first);
    }
    line(sh, &pts, width, color);
}

/// A barrel stamp: a bulging body, rounded at both ends, two hoops and a rimmed top,
/// inked round. The bulge is a touch past the radius, so neighbours in a stroke meet at
/// mid-body with no white seam, while the narrower ends part and each barrel reads apart.
pub fn barrel(sh: &mut Shape, pos: Vec2, radius: f32) {
    let r = radius.max(1.0);
    let half_h = 1.15 * r;
    let half_w = |t: f32| r * (0.70 + 0.34 * (1.0 - t * t));
    let steps = 16;
    let mut body: Poly = Vec::with_capacity(2 * steps + 2);
    for i in 0..=steps {
        let t = -1.0 + 2.0 * i as f32 / steps as f32;
        body.push([pos.x + half_w(t), pos.y + t * half_h]);
    }
    for i in (0..=steps).rev() {
        let t = -1.0 + 2.0 * i as f32 / steps as f32;
        body.push([pos.x - half_w(t), pos.y + t * half_h]);
    }
    let base = crate::battle::ground::terrain_color(crate::sim::terrain::TerrainKind::Barrel);
    fill(sh, body.clone(), rgba(base));
    let ink = outline_width(r);
    outline(sh, &body, ink, rgba(INK));
    // Two hoops round the body, and a rim across the top cap.
    let hoop = tint(base, 0.55);
    for t in [-0.42f32, 0.42] {
        let hw = half_w(t) * 0.96;
        let y = pos.y + t * half_h;
        let sag = 0.10 * r;
        let pts: Vec<[f32; 2]> = (0..=8)
            .map(|i| {
                let k = i as f32 / 8.0;
                let x = pos.x - hw + 2.0 * hw * k;
                [x, y + sag * (1.0 - (2.0 * k - 1.0).powi(2))]
            })
            .collect();
        line(sh, &pts, hoop_width(r), hoop);
    }
    let top_hw = half_w(-1.0) * 0.9;
    let rim: Vec<[f32; 2]> = (0..=8)
        .map(|i| {
            let k = i as f32 / 8.0;
            let x = pos.x - top_hw + 2.0 * top_hw * k;
            let u = 2.0 * k - 1.0;
            [x, pos.y - half_h + 0.22 * r * (1.0 - u * u)]
        })
        .collect();
    line(sh, &rim, ink, rgba(INK));
    // Two stave seams down the front, following the bulge.
    for s in [-0.45f32, 0.45] {
        let pts: Vec<[f32; 2]> = (0..=8)
            .map(|i| {
                let t = -0.8 + 1.6 * i as f32 / 8.0;
                [pos.x + s * half_w(t), pos.y + t * half_h]
            })
            .collect();
        line(sh, &pts, ink * 0.7, alpha(shade(base, 0.7), 0.8));
    }
}

/// A mine stamp: spikes under a slanted disc, its darker side showing under the top, a
/// pressure plate and the little light in its middle, inked round. The disc keeps the
/// reference's slant (`MINE_SLANT`); the spikes are this port's addition, the brief's
/// requirement for telling mines apart in a row.
pub fn mine(sh: &mut Shape, pos: Vec2, radius: f32) {
    let r = radius.max(1.0);
    let side = MINE_SIDE * r;
    let top = [pos.x, pos.y - 0.5 * side];
    let (rx, ry) = (r, r * MINE_SLANT);
    // Soft shadow under the whole mine.
    fill(
        sh,
        ellipse(
            top[0] + 0.18 * r,
            top[1] + side + 0.27 * r,
            rx * 1.18,
            ry * 1.18,
            24,
        ),
        alpha((0.0, 0.0, 0.0), 0.25),
    );
    // Spikes first, so the disc paints over their roots.
    let dark = shade(MINE_BODY, 0.68);
    let mut spikes = Path::new();
    for i in 0..SPIKES {
        let a = 2.0 * std::f32::consts::PI * i as f32 / SPIKES as f32;
        let spread = 0.24;
        let root = |da: f32| {
            [
                top[0] + rx * (a + da).cos() * 0.92,
                top[1] + ry * (a + da).sin() * 0.92,
            ]
        };
        let tip = [
            top[0] + rx * a.cos() * SPIKE_REACH,
            top[1] + ry * a.sin() * SPIKE_REACH,
        ];
        spikes = spikes.polygon(vec![root(-spread), tip, root(spread)]);
    }
    *sh = std::mem::take(sh).fill_path_with(&spikes, FillRule::NonZero, rgba(dark));
    // The side under the top, then the top itself.
    let side_disc = ellipse(top[0], top[1] + side, rx, ry, 28);
    fill(sh, side_disc.clone(), rgba(dark));
    let lid = ellipse(top[0], top[1], rx, ry, 28);
    fill(sh, lid.clone(), rgba(MINE_BODY));
    let ink = outline_width(r);
    outline(sh, &lid, ink, rgba(INK));
    outline(sh, &side_disc, ink, rgba(INK));
    // Pressure plate and its light.
    let plate = ellipse(
        top[0],
        top[1] - 0.045 * r,
        0.58 * r,
        0.58 * r * MINE_SLANT,
        24,
    );
    fill(sh, plate.clone(), rgba(MINE_PLATE));
    outline(sh, &plate, ink * 0.8, rgba(INK));
    let light_r = 0.24 * r;
    fill(
        sh,
        ellipse(top[0], top[1] - 0.067 * r, light_r, light_r, 18),
        rgba(shade(MINE_LIGHT, 0.5)),
    );
}

fn outline_width(r: f32) -> f32 {
    (0.13 * r).clamp(0.8, 1.6)
}

fn hoop_width(r: f32) -> f32 {
    (0.22 * r).clamp(1.2, 2.4)
}

#[cfg(test)]
#[path = "terrain_stamps_tests.rs"]
mod tests;
