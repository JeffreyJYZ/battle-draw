//! Water: the shore band, the deep inside it, and the shader's motion drawn as geometry.
//!
//! `water.frag` (`c3e6031.pretty.js:22220`) wobbles its mask edge with a still noise, mixes a
//! shore band to a deep by depth, brightens and darkens with two drifting sine waves, and draws a
//! thin dark line along each depth step. Every one of those is a function of position, so each is
//! rebuilt here as a polyline clipped to the mask: the wobble as the shore's own rim, the waves as
//! two drifting bands, the crests along the mask's crest lobes, and the step lines as the deep's
//! outline.

use super::terrain_detail::{bbox, line, mask, mix, spans_x};
use crate::sim::snapshot::SnapTerrain;
use crate::types::BrushId;
use crate::visuals;
use rune::Shape;

/// `water.frag` (`:22220`): the shallow band at the shore, and the deep it steps to.
pub const WATER_BAND: (f32, f32, f32) = (0.56, 0.85, 0.88);
pub const WATER_DEEP: (f32, f32, f32) = (0.34, 0.68, 0.87);
/// How many steps of the shader's depth ramp are drawn: `c = mix(band, deep, m.g)` (`water.frag`),
/// with `m.g` the deep mask. Two colours is a stamp; the ramp is continuous.
pub const DEPTH_STEPS: usize = 5;
/// How far in the deepest step sits, as a fraction of the mask's own size. The deep mask is a
/// per-cell texture the sim does not carry and this port has no source for, so the steps sample
/// the shader's ramp by inset instead: the shore at the outline, the deep at 64% in.
const DEEPEST_INSET: f32 = 0.64;
/// The thin darker line along each step, `vec3(0.16, 0.42, 0.55)` at 0.8.
const RIM: (f32, f32, f32) = (0.16, 0.42, 0.55);
/// The ripple crest's colour, `vec3(0.95, 0.99, 1.0)`.
const CREST: (f32, f32, f32) = (0.95, 0.99, 1.0);

/// The shader's shoreline wobble, px (`water.frag:24`): three sines of the position.
pub fn wobble(x: f32, y: f32) -> f32 {
    0.06 * (x * 0.071 + 1.3 * (y * 0.043).sin()).sin()
        + 0.05 * (y * 0.083 + 1.1 * (x * 0.052).sin()).sin()
        + 0.03 * ((x + y) * 0.17).sin()
}

/// The drifting wave field, `water.frag:41`: two sines, one slower and one faster.
pub fn wave(x: f32, y: f32, time: f32) -> f32 {
    (x * 0.05 + y * 0.03 + time * 0.9).sin() + 0.7 * (x * -0.04 + y * 0.07 - time * 0.7).sin()
}

fn rgb(c: (f32, f32, f32), k: f32) -> rune::Color {
    rune::Color {
        r: (c.0 * k).min(1.0),
        g: (c.1 * k).min(1.0),
        b: (c.2 * k).min(1.0),
        a: 1.0,
    }
}

/// Draw one water field: base band, deep step, then the wobbled shore, two wave bands, the crests
/// and both step lines.
pub fn draw(sh: &mut Shape, brush: BrushId, t: &SnapTerrain, quad: f32) {
    let loops = mask(brush, t.pos, quad);
    // The depth ramp, `mix(band, deep, m.g)`, sampled at DEPTH_STEPS insets: the first covers the
    // whole mask (the shore), each later one is smaller and deeper, the last the deep centre.
    for k in 0..DEPTH_STEPS {
        let d = k as f32 / (DEPTH_STEPS - 1) as f32;
        let scale = 1.0 - DEEPEST_INSET * d;
        let c = mix(WATER_BAND, WATER_DEEP, d);
        visuals::draw_terrain(sh, brush, t.pos, quad * scale, rgb(c, 1.0));
    }
    // The shore's wobble: the rim, inset by the shader's noise. No time term: this is the still,
    // gentle wobble, and a static frame draws it at t = 0.
    shore(sh, loops.first().map_or(&[][..], |l| l.as_slice()));
    // Two drifting wave bands across the water.
    let (_, y0, _, y1) = bbox(&loops);
    let mid = (y0 + y1) * 0.5;
    for k in 0..2 {
        let mut band: Vec<[f32; 2]> = Vec::new();
        let mut x = t.pos.x - quad;
        let base = mid + (k as f32 - 0.5) * 3.0;
        // The wave field's sign at this band is its light or its shade; a static frame holds
        // `u_time` at 0, so the bands do not drift between frames.
        let k_tint = if wave(t.pos.x, base, 0.0) >= 0.0 {
            1.1
        } else {
            0.9
        };
        while x <= t.pos.x + quad {
            let y = base + 1.5 * (x * 0.05 + k as f32 * 1.9).sin();
            let in_band = spans_x(&loops, y).iter().any(|s| x >= s.0 && x <= s.1);
            if in_band {
                band.push([x, y]);
            } else if band.len() >= 2 {
                line(sh, &band, 1.2, rgb(WATER_BAND, k_tint));
                band.clear();
            } else {
                band.clear();
            }
            x += 2.0;
        }
        line(sh, &band, 1.2, rgb(WATER_BAND, k_tint));
    }
    // A bright crest along each ripple lobe: two short arcs on the surface's top edge, where the
    // mask's crest ellipses sit (`tools/geom/masks.ts` folds the crests into the band).
    let (x0, _, x1, _) = bbox(&loops);
    for k in 0..2 {
        let cx = x0 + (x1 - x0) * (0.3 + 0.4 * k as f32);
        let mut arc: Vec<[f32; 2]> = Vec::new();
        for s in 0..=12 {
            let x = cx + (s as f32 / 12.0 - 0.5) * (x1 - x0) * 0.3;
            if let Some((top, _)) = super::terrain_detail::spans_y(&loops, x).first() {
                arc.push([x, top + 1.0 + 0.8 * (s as f32 * 0.7).sin()]);
            }
        }
        line(sh, &arc, 1.5, rgb(CREST, 1.0));
    }
    // A thin darker line where the water drops off: the shader draws it at `t.g` half way, the
    // middle of the ramp, and the shore's own line is the wobbled rim above.
    let mid = quad * (1.0 - DEEPEST_INSET * 0.5);
    let deep = visuals::terrain_outline(brush, t.pos, mid);
    if let Some(l) = deep.first() {
        line(sh, l, 1.0, rgb(WATER_DEEP, 0.8));
    }
}

/// The shore rim, inset by the shader's wobble: points resampled round the outline, each pulled
/// towards the centre by `1 + wobble` px. A radial offset, exact for the band's ellipse where the
/// normal is radial.
fn shore(sh: &mut Shape, outer: &[[f32; 2]]) {
    if outer.len() < 3 {
        return;
    }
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
        let dx = src[0] - c[0];
        let dy = src[1] - c[1];
        let len = dx.hypot(dy).max(0.01);
        let inset = 1.0 + wobble(src[0], src[1]);
        let k = (len - inset).max(0.0) / len;
        rim.push([c[0] + dx * k, c[1] + dy * k]);
    }
    line(sh, &rim, 1.0, rgb(RIM, 1.0));
}

#[cfg(test)]
#[path = "terrain_water_tests.rs"]
mod tests;
