//! Barrel and mine stamps: each stamp paints its own object, held inside the stamp radius
//! the sim publishes, so neighbours keep a background gap at stamp spacing instead of
//! dissolving into one band (a tan plank, an olive strip). The shapes are the reference's
//! own (`v_shape == 44` mine: slanted disc, darker side, plate and light; a hooped barrel).
//! Painted layer only: nothing here reads or writes a sim cell.

use super::terrain_detail::{Poly, alpha, line, rgba, tint};
use crate::types::Vec2;
use rune::Shape;
use rune::shape::{FillRule, Path};

const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);
const MINE_BODY: (f32, f32, f32) = (0.376, 0.408, 0.275);
const MINE_PLATE: (f32, f32, f32) = (0.502, 0.525, 0.384);
const MINE_LIGHT: (f32, f32, f32) = (0.922, 0.251, 0.157);
/// Disc slant/side depth in disc radii (`MINE_SLANT`, `MINE_SIDE` over `MINE_SIZE`).
const MINE_SLANT: f32 = 0.62;
const MINE_SIDE: f32 = 3.36 / 9.45;
/// The disc's radius in stamp radii: under the half-spacing, so neighbouring discs in a
/// stroke keep a background gap between them instead of touching into one band.
const MINE_DISC: f32 = 0.82;
/// How far a spike tip stands past the disc edge, in disc radii: short enough that tips
/// from neighbouring mines do not reach across the gap between their discs.
const SPIKE_REACH: f32 = 1.15;
const SPIKES: usize = 8;

fn shade(c: (f32, f32, f32), k: f32) -> (f32, f32, f32) {
    (c.0 * k, c.1 * k, c.2 * k)
}

fn fill(sh: &mut Shape, poly: Poly, color: rune::Color) {
    if poly.len() >= 3 {
        *sh =
            std::mem::take(sh).fill_path_with(&Path::new().polygon(poly), FillRule::NonZero, color);
    }
}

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

/// A barrel stamp: a bulging body with rounded caps, two hoops and a rimmed top, inked
/// round. The bulge stays inside the stamp radius, so at stamp spacing neighbouring
/// barrels keep a background gap at every height instead of merging into one tube.
pub fn barrel(sh: &mut Shape, pos: Vec2, radius: f32) {
    // The silhouette is the kind's own size; the brush width widens the sim footprint, but
    // stamps sit at the kind's fixed spacing, so sizing to it overlapped the neighbours.
    let kind_r = crate::sim::terrain::terrain_radius(crate::sim::terrain::TerrainKind::Barrel);
    let r = radius.min(kind_r).max(1.0);
    let half_h = 1.15 * r;
    let half_w = |t: f32| r * (0.60 + 0.28 * (1.0 - t * t));
    let cap = 0.30 * r;
    let cap_pts = |y: f32, dir: f32| -> Vec<[f32; 2]> {
        let hw = half_w(1.0);
        (0..=8)
            .map(|i| {
                let u = 1.0 - i as f32 / 4.0;
                [
                    pos.x + u * hw,
                    y + dir * cap * (1.0 - u * u).max(0.0).sqrt(),
                ]
            })
            .collect()
    };
    let steps = 16;
    let mut body: Poly = Vec::with_capacity(2 * steps + 20);
    for i in 0..=steps {
        let t = -1.0 + 2.0 * i as f32 / steps as f32;
        body.push([pos.x + half_w(t), pos.y + t * half_h]);
    }
    body.extend(cap_pts(pos.y + half_h, 1.0));
    for i in (0..=steps).rev() {
        let t = -1.0 + 2.0 * i as f32 / steps as f32;
        body.push([pos.x - half_w(t), pos.y + t * half_h]);
    }
    body.extend(cap_pts(pos.y - half_h, -1.0).into_iter().rev());
    let base = crate::battle::ground::terrain_color(crate::sim::terrain::TerrainKind::Barrel);
    fill(sh, body.clone(), rgba(base));
    let ink = outline_width(r);
    outline(sh, &body, ink, rgba(INK));
    let hoop = tint(base, 0.55);
    for t in [-0.42f32, 0.42] {
        let hw = half_w(t) * 0.92;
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
            let u = (x - pos.x) / half_w(1.0);
            [
                x,
                pos.y - half_h - 0.8 * cap * (1.0 - u * u).max(0.0).sqrt() + 0.06 * r,
            ]
        })
        .collect();
    line(sh, &rim, ink, rgba(INK));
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

/// A mine stamp: spikes under a slanted disc, its darker side, pressure plate and light,
/// inked round. The disc keeps the reference's slant; spikes tell mines apart in a row.
pub fn mine(sh: &mut Shape, pos: Vec2, radius: f32) {
    // As the barrel: the disc is the kind's own size, whatever the brush width made the footprint.
    let kind_r = crate::sim::terrain::terrain_radius(crate::sim::terrain::TerrainKind::Mines);
    let r = radius.min(kind_r).max(1.0);
    let side = MINE_SIDE * r * MINE_DISC;
    let top = [pos.x, pos.y - 0.5 * side];
    let (rx, ry) = (r * MINE_DISC, r * MINE_DISC * MINE_SLANT);
    // Soft shadow; spikes first, so the disc paints over their roots.
    let shadow = ellipse(
        top[0] + 0.14 * rx,
        top[1] + side + 0.22 * rx,
        rx * 1.04,
        ry * 1.04,
        24,
    );
    fill(sh, shadow, alpha((0.0, 0.0, 0.0), 0.25));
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
    let side_disc = ellipse(top[0], top[1] + side, rx, ry, 28);
    fill(sh, side_disc.clone(), rgba(dark));
    let lid = ellipse(top[0], top[1], rx, ry, 28);
    fill(sh, lid.clone(), rgba(MINE_BODY));
    let ink = outline_width(r);
    outline(sh, &lid, ink, rgba(INK));
    outline(sh, &side_disc, ink, rgba(INK));
    let plate = ellipse(
        top[0],
        top[1] - 0.045 * rx,
        0.62 * rx,
        0.62 * rx * MINE_SLANT,
        24,
    );
    fill(sh, plate.clone(), rgba(MINE_PLATE));
    outline(sh, &plate, ink * 0.8, rgba(INK));
    let light_r = 0.24 * rx;
    let light = ellipse(top[0], top[1] - 0.067 * rx, light_r, light_r, 18);
    fill(sh, light, rgba(shade(MINE_LIGHT, 0.5)));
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
