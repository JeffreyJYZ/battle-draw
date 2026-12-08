//! Water taint: the plague's murk over the water, `water.frag`'s blue channel `t.b`.
//!
//! The shader reads the taint texture (already faded in over 0.5 s, out over 3 s and
//! softened twice, `c3e6031.pretty.js:24577-24626`) and mixes a sickly green cloud over the
//! water by it: a slowly swirling edge and a 0.7 ceiling, with the deep cells taking the
//! darker of the two murk colours (`:22220`). The port draws the same mix as a band fill per
//! run of like cells, so the water's own ramp stays under it instead of being replaced.

use crate::battle::terrain_cells::{Lattice, Run, runs_with};
use crate::battle::terrain_detail::{alpha, mix, smoothstep};
use crate::sim::terrain_mask::{DEEP_LEVEL, WaterCells};
use rune::Shape;

/// The murk's colour over the shallow band, `vec3(0.46, 0.55, 0.32)` (`:22220`).
pub const TAINT_SHALLOW: (f32, f32, f32) = (0.46, 0.55, 0.32);
/// The murk's colour over the deep, `vec3(0.3, 0.4, 0.24)` (`:22220`).
pub const TAINT_DEEP: (f32, f32, f32) = (0.3, 0.4, 0.24);
/// How much of the murk covers the water at full strength, the shader's `0.7 * murk`.
pub const TAINT_MIX: f32 = 0.7;
/// Bands the taint channel is quantised to for batching.
pub const TAINT_BANDS: u32 = 8;
/// Bands the deep channel is quantised to for the murk colour.
pub const TAINT_DEEP_BANDS: u32 = 8;

/// The shader's swirl: two sines of the position, beating against each other in time.
pub fn swirl(x: f32, y: f32, time: f32) -> f32 {
    0.14 * (x * 0.09 + y * 0.05 + time * 0.5).sin() * (y * 0.11 - x * 0.03 - time * 0.4).sin()
}

/// The shader's murk amount: `smoothstep(0.12, 0.6, taint + swirl * taint)`, so the cloud's
/// edge is soft and it thickens with the taint rather than switching on.
pub fn murk(taint: f32, swirl: f32) -> f32 {
    smoothstep(0.12, 0.6, taint + swirl * taint)
}

/// Draw the taint over the field: one fill per run of like (taint, deep) cells, at the
/// shader's colour mix and alpha. Only cells past the deep level carry taint at all
/// (`fillTaint` writes zero where `level < r.d`, `:24592`), so a shallow cell never tints.
pub fn draw(sh: &mut Shape, f: &WaterCells, lat: &Lattice, time: f32) {
    if f.taint.iter().all(|&v| v <= 0.0) {
        return;
    }
    let rs = runs_with(
        lat,
        |i| f.level_at(i) >= DEEP_LEVEL && f.taint_at(i) > 0.0,
        |i| {
            let t = (f.taint_at(i).clamp(0.0, 1.0) * TAINT_BANDS as f32).round() as u32;
            let d = (f.deep_at(i).clamp(0.0, 1.0) * TAINT_DEEP_BANDS as f32).round() as u32;
            t.min(TAINT_BANDS) | (d.min(TAINT_DEEP_BANDS) << 8)
        },
    );
    let mut keys: Vec<u32> = rs.iter().map(Run::key).collect();
    keys.sort_unstable();
    keys.dedup();
    for key in keys {
        let band = rs.iter().filter(|r| r.key() == key);
        let (mut cx, mut cy, mut n) = (0.0, 0.0, 0.0);
        let mut path = rune::shape::Path::new();
        for r in band {
            let [x0, y0, x1, y1] = r.rect;
            cx += (x0 + x1) * 0.5;
            cy += (y0 + y1) * 0.5;
            n += 1.0;
            path = path.polygon(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
        }
        let t = (key & 0xff) as f32 / TAINT_BANDS as f32;
        let d = (key >> 8) as f32 / TAINT_DEEP_BANDS as f32;
        let m = murk(t, swirl(cx / n, cy / n, time));
        let c = mix(TAINT_SHALLOW, TAINT_DEEP, d);
        if m > 0.0 {
            *sh = std::mem::take(sh).fill_path_with(
                &path,
                rune::shape::FillRule::NonZero,
                alpha(c, TAINT_MIX * m),
            );
        }
    }
}

#[cfg(test)]
#[path = "terrain_water_taint_tests.rs"]
mod tests;
