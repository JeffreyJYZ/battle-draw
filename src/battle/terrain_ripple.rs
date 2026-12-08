//! The water's ripple lighting: the shader's lit slope and its two-band crest/shade mix.
//!
//! `water.frag` (`c3e6031.pretty.js:22220`) lights the ripple height field by its slope, then
//! mixes a thin bright crest into the water and a soft shade where the ripple faces away. The
//! port draws that mix as cell fills over the merged water field, each cell at its own light,
//! instead of iso-lines at a fixed level: the band edges and their strengths are the shader's.

use super::terrain_bands::Bands;
use super::terrain_cells::{Lattice, cover};
use super::terrain_detail::smoothstep;
use crate::sim::terrain_mask::{RippleView, WaterCells};
use rune::Shape;

/// Crest alpha ceiling: the shader's `0.6 * crest + 0.25 * ...` peaks at 0.85.
pub const CREST_MAX: f32 = 0.85;
/// Shade alpha ceiling: `mix(c, c * 0.86, 0.5)` is a 0.14 darkening at most.
pub const SHADE_MAX: f32 = 0.14;
const CREST_BANDS: usize = 3;
const SHADE_BANDS: usize = 2;

/// The ripple's lit slope at a point, the shader's `light`: the height gradient over a texel
/// and a half either way, dotted with the light direction `(-0.6, -0.8)` and divided by that
/// span.
pub fn ripple_light(v: &RippleView, x: f32, y: f32) -> f32 {
    let d = v.cell * 1.5;
    let hl = v.sample(x - d, y);
    let hr = v.sample(x + d, y);
    let hu = v.sample(x, y - d);
    let hd = v.sample(x, y + d);
    ((hr - hl) * -0.6 + (hd - hu) * -0.8) / 1.5
}

/// The shader's crest mix: `0.6 * crest + 0.25 * smoothstep(0.35, 0.6, light)`, where a crest is
/// the band between 0.1 and 0.6 of light, thin at its top.
pub fn crest_mix(light: f32) -> f32 {
    let crest = smoothstep(0.1, 0.16, light) * (1.0 - smoothstep(0.35, 0.6, light));
    0.6 * crest + 0.25 * smoothstep(0.35, 0.6, light)
}

/// The shader's shade mix: `0.5 * smoothstep(0.1, 0.18, -light)`.
pub fn shade_mix(light: f32) -> f32 {
    0.5 * smoothstep(0.1, 0.18, -light)
}

/// The crest and shade fields as cell fills over `lat`, from the real ripple heights: each wet
/// cell is lit at its centre and filled in its band's alpha.
pub fn bands(sh: &mut Shape, lat: &Lattice, cells: &WaterCells, v: &RippleView) {
    let mut crest = Bands::new(CREST_BANDS);
    let mut shade = Bands::new(SHADE_BANDS);
    for r in 0..lat.rows {
        for c in 0..lat.cols {
            let i = r * lat.cols + c;
            if cover(cells, i) <= 0.0 {
                continue;
            }
            let x = lat.left(c) + lat.cell * 0.5;
            let y = lat.top(r) + lat.cell * 0.5;
            let light = ripple_light(v, x, y);
            let rect = [lat.left(c), lat.top(r), lat.left(c + 1), lat.top(r + 1)];
            let m = crest_mix(light);
            if m > 0.02 {
                crest.add(Bands::band(m, CREST_MAX, CREST_BANDS), rect);
            }
            let s = shade_mix(light);
            if s > 0.02 {
                shade.add(Bands::band(s, 0.5, SHADE_BANDS), rect);
            }
        }
    }
    crest.draw(sh, |k| {
        white((k as f32 + 0.5) / CREST_BANDS as f32 * CREST_MAX)
    });
    shade.draw(sh, |k| {
        black((k as f32 + 0.5) / SHADE_BANDS as f32 * SHADE_MAX)
    });
}

/// The shader's crest colour, `vec3(0.95, 0.99, 1.0)`, at alpha `a`.
fn white(a: f32) -> rune::Color {
    rune::Color {
        r: 0.95,
        g: 0.99,
        b: 1.0,
        a: a.clamp(0.0, 1.0),
    }
}

/// The shader's shade, a darkening of whatever is under it, at alpha `a`.
fn black(a: f32) -> rune::Color {
    rune::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: a.clamp(0.0, 1.0),
    }
}

#[cfg(test)]
#[path = "terrain_ripple_tests.rs"]
mod tests;
