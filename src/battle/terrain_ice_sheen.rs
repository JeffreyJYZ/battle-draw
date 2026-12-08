//! Ice sheen: `ice.frag`'s crossed-sine gloss, drawn as cell fills.
//!
//! The shader lays two crossed diagonal sines over the sheet and mixes white in where their
//! product is high (`:22224`). The field is smooth and long, so cell fills at its own value
//! reproduce the shader's bright crosses better than fixed straight streaks.

use super::terrain_bands::Bands;
use super::terrain_detail::{Poly, inside, smoothstep};
use super::terrain_ice::cells::{MASK_CUT, mask_at};
use crate::sim::terrain_ice::IceCells;
use rune::Shape;

/// The shader's sheen field (`ice.frag`): two crossed sines along the diagonals.
pub fn sheen(x: f32, y: f32) -> f32 {
    ((x - y * 0.6) * 0.045).sin() * ((x * 0.4 + y) * 0.013).sin()
}

/// The shader's white mix: `0.35 * smoothstep(0.55, 0.9, sheen)`.
pub fn sheen_mix(x: f32, y: f32) -> f32 {
    0.35 * smoothstep(0.55, 0.9, sheen(x, y))
}

/// The mix's ceiling, and how many alpha bands it is batched to.
const SHEEN_MAX: f32 = 0.35;
const SHEEN_BANDS: usize = 3;
/// Sampling cell, px: the sheen's shortest wavelength is ~140 px, so 8 px resolves it.
const CELL: f32 = 8.0;

/// The bright crosses of the sheen field as cell fills inside the sheet's mask.
pub fn draw(sh: &mut Shape, loops: &[Poly], area: (f32, f32, f32, f32)) {
    bands(sh, loops, area, None);
}

/// [`draw`], also skipping the cells a broken sheet has holed: the shader discards there, so
/// a sheen cross may not float over a gap.
pub fn draw_clipped(sh: &mut Shape, loops: &[Poly], area: (f32, f32, f32, f32), ice: &IceCells) {
    bands(sh, loops, area, Some(ice));
}

fn bands(sh: &mut Shape, loops: &[Poly], area: (f32, f32, f32, f32), cells: Option<&IceCells>) {
    let (x0, y0, x1, y1) = area;
    let mut bands = Bands::new(SHEEN_BANDS);
    let mut y = y0 + CELL * 0.5;
    while y < y1 {
        let mut x = x0 + CELL * 0.5;
        while x < x1 {
            let live = cells.is_none_or(|ic| mask_at(ic, [x, y]) > MASK_CUT);
            if live && inside(loops, [x, y]) {
                let m = sheen_mix(x, y);
                if m > 0.01 {
                    bands.add(
                        Bands::band(m, SHEEN_MAX, SHEEN_BANDS),
                        [
                            x - CELL * 0.5,
                            y - CELL * 0.5,
                            x + CELL * 0.5,
                            y + CELL * 0.5,
                        ],
                    );
                }
            }
            x += CELL;
        }
        y += CELL;
    }
    bands.draw(sh, |k| rune::Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: ((k as f32 + 0.5) / SHEEN_BANDS as f32 * SHEEN_MAX).clamp(0.0, 1.0),
    });
}

#[cfg(test)]
#[path = "terrain_ice_sheen_tests.rs"]
mod tests;
