//! Water: the per-cell depth field the shader samples, with the shader's moving surface on it.
//!
//! `water.frag` (`fbb34fa.js`) samples a coverage/depth mask, wobbles it, mixes a shore band
//! to the deep by depth, brightens and darkens with a time-driven wave, and draws a thin line
//! where the depth channel is half. The field is published per cell (`WaterCells`), so the
//! ramp is the real one: each run of cells paints `mix(band, deep, level)`, the half-depth
//! line is the contour of the depth channel at 0.5, and only the per-pixel brightness is
//! rebuilt as moving bands.

use super::terrain_cells::{Lattice, outline, runs};
use super::terrain_contour::{iso_lines, ripple_lines};
use super::terrain_detail::{Poly, bbox, line, mix, spans_x, spans_y};
use crate::sim::snapshot::SnapTerrain;
use crate::sim::terrain_mask::WaterCells;
use crate::types::BrushId;
use crate::visuals;
use rune::Shape;

/// `water.frag` (`fbb34fa.js`): the shallow band at the shore, and the deep it steps to.
pub const WATER_BAND: (f32, f32, f32) = (0.56, 0.85, 0.88);
pub const WATER_DEEP: (f32, f32, f32) = (0.34, 0.68, 0.87);
/// Depth bands the per-cell ramp is quantised to for batching: each run of cells is one band
/// of the shader's deep-channel mix.
pub const MIX_BANDS: u32 = 16;
/// The thin darker line along the half-depth contour, `vec3(0.16, 0.42, 0.55)` at 0.8.
const RIM: (f32, f32, f32) = (0.16, 0.42, 0.55);
/// The ripple crest's colour, `vec3(0.95, 0.99, 1.0)`.
const CREST: (f32, f32, f32) = (0.95, 0.99, 1.0);
/// How fast the port slides the shader's still wobble along x so the shore moves. The
/// bundle's wobble has no time term; this is the port's animation of it, not the shader's.
const WOBBLE_DRIFT: f32 = 6.0;

/// The shader's shoreline wobble, px (`water.frag`): three sines of the position.
pub fn wobble(x: f32, y: f32) -> f32 {
    0.06 * (x * 0.071 + 1.3 * (y * 0.043).sin()).sin()
        + 0.05 * (y * 0.083 + 1.1 * (x * 0.052).sin()).sin()
        + 0.03 * ((x + y) * 0.17).sin()
}

/// The same wobble at battle time `time`: the noise slides along x, so the rim moves.
pub fn wobble_at(x: f32, y: f32, time: f32) -> f32 {
    wobble(x + time * WOBBLE_DRIFT, y)
}

/// The drifting wave field (`water.frag`): two sines, one slower and one faster, both taking
/// the shader's `u_time`.
pub fn wave(x: f32, y: f32, time: f32) -> f32 {
    (x * 0.05 + y * 0.03 + time * 0.9).sin() + 0.7 * (x * -0.04 + y * 0.07 - time * 0.7).sin()
}

/// A colour scaled by the shader's lighting `k`, at alpha `a`.
fn lit(c: (f32, f32, f32), k: f32, a: f32) -> rune::Color {
    rune::Color {
        r: (c.0 * k).min(1.0),
        g: (c.1 * k).min(1.0),
        b: (c.2 * k).min(1.0),
        a: a.clamp(0.0, 1.0),
    }
}

/// Draw one water field: its real depth ramp, then the wobbled shore, the moving wave bands,
/// the crests and the half-depth line.
pub fn draw(sh: &mut Shape, brush: BrushId, t: &SnapTerrain, quad: f32, time: f32) {
    let Some(cells) = &t.water else {
        // A row with no published field still draws its surface: the mask in the band colour.
        visuals::draw_terrain(sh, brush, t.pos, quad, lit(WATER_BAND, 1.0, 0.9));
        return;
    };
    let lat = Lattice::of(cells, t.pos, t.radius);
    draw_depth(sh, cells, &lat);
    let rim = outline(cells, &lat);
    if rim.len() < 3 {
        return;
    }
    shore(sh, &rim, time);
    waves(sh, &rim, time);
    // Ripples are a height field lit by its slope; without one, the crest arcs stand in.
    match &cells.ripple {
        Some(v) => ripple_lines(sh, &rim, v),
        None => crests(sh, &rim, time),
    }
    // The half-depth line, `drop = 1 - smoothstep(0, 1.4*fw.y, |t.y - 0.5|)`: the 0.5 contour
    // of the depth channel, in the shader's own `deep * 0.8`.
    for l in iso_lines(&cells.deep, &lat, 0.5) {
        line(sh, &l, 1.0, lit(WATER_DEEP, 0.8, 1.0));
    }
}

/// The depth ramp: one compound fill per band, each run at `mix(band, deep, m.g)` with the
/// shader's alpha from the coverage channel. Shallow bands paint first, deep over them.
fn draw_depth(sh: &mut Shape, f: &WaterCells, lat: &Lattice) {
    let mut rs = runs(f, lat, MIX_BANDS);
    rs.sort_by_key(|r| r.key());
    let mut i = 0;
    while i < rs.len() {
        let band = rs[i];
        let mut path = rune::shape::Path::new();
        while i < rs.len() && rs[i].key() == band.key() {
            let [x0, y0, x1, y1] = rs[i].rect;
            path = path.polygon(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
            i += 1;
        }
        let c = mix(WATER_BAND, WATER_DEEP, band.depth(MIX_BANDS));
        *sh = std::mem::take(sh).fill_path_with(
            &path,
            rune::shape::FillRule::NonZero,
            lit(c, 1.0, band.wet() * 0.92),
        );
    }
}

/// The shore rim, inset by the shader's wobble: points resampled round the wet outline, each
/// pulled towards the centre by `1 + wobble` px. Radial, exact for a round field.
fn shore(sh: &mut Shape, outer: &[[f32; 2]], time: f32) {
    let (mut mx, mut my) = (0.0, 0.0);
    for p in outer {
        mx += p[0];
        my += p[1];
    }
    let n = outer.len() as f32;
    let c = [mx / n, my / n];
    let mut rim = Vec::with_capacity(49);
    for i in 0..=48 {
        let src = outer[(i * outer.len() / 48).min(outer.len() - 1)];
        let (dx, dy) = (src[0] - c[0], src[1] - c[1]);
        let len = dx.hypot(dy).max(0.01);
        let inset = 1.0 + wobble_at(src[0], src[1], time);
        let k = (len - inset).max(0.0) / len;
        rim.push([c[0] + dx * k, c[1] + dy * k]);
    }
    line(sh, &rim, 1.0, lit(RIM, 1.0, 0.8));
}

/// Two wave bands across the surface, the shader's `wave` field as its bright and dark halves,
/// drifting with battle time.
fn waves(sh: &mut Shape, l: &Poly, time: f32) {
    let loops = std::slice::from_ref(l);
    let (x0, y0, x1, y1) = bbox(loops);
    let mid = (y0 + y1) * 0.5;
    for k in 0..2 {
        let base = mid + (k as f32 - 0.5) * 3.0 + 2.0 * (time * 0.9 + k as f32 * 1.9).sin();
        let k_tint = if wave((x0 + x1) * 0.5, base, time) >= 0.0 {
            1.1
        } else {
            0.9
        };
        let spans = spans_x(loops, base);
        let mut band: Vec<[f32; 2]> = Vec::new();
        let mut x = x0;
        while x <= x1 {
            let y = base + 1.5 * (x * 0.05 + k as f32 * 1.9 + time * 0.9).sin();
            if spans.iter().any(|s| x >= s.0 && x <= s.1) {
                band.push([x, y]);
            } else if band.len() >= 2 {
                line(sh, &band, 1.2, lit(WATER_BAND, k_tint, 0.9));
                band.clear();
            } else {
                band.clear();
            }
            x += 2.0;
        }
        line(sh, &band, 1.2, lit(WATER_BAND, k_tint, 0.9));
    }
}

/// A bright crest along each ripple lobe: two short arcs on the surface's top edge, drifting
/// with battle time as the ripple does.
fn crests(sh: &mut Shape, l: &Poly, time: f32) {
    let loops = std::slice::from_ref(l);
    let (x0, _, x1, _) = bbox(loops);
    for k in 0..2 {
        let cx = x0 + (x1 - x0) * (0.3 + 0.4 * k as f32);
        let mut arc: Vec<[f32; 2]> = Vec::new();
        for s in 0..=12 {
            let x = cx + (s as f32 / 12.0 - 0.5) * (x1 - x0) * 0.3;
            if let Some((top, _)) = spans_y(loops, x).first() {
                arc.push([x, top + 1.0 + 0.8 * (s as f32 * 0.7 + time * 1.4).sin()]);
            }
        }
        line(sh, &arc, 1.5, lit(CREST, 1.0, 0.9));
    }
}

#[cfg(test)]
#[path = "terrain_water_tests.rs"]
mod tests;
