//! The water rim and drop as smoothstep bands, like the ice rim (`terrain_ice_rim.rs`).
//!
//! `water.frag` (`c3:22220`) mixes `vec3(0.16, 0.42, 0.55)` by
//! `0.8 * (1 - smoothstep(0, 1.4 * fw.r, t.r - 0.5))` just inside the shore contour, and
//! `deep * 0.8` by `0.6 * (1 - smoothstep(0, 1.4 * fw.g, abs(t.g - 0.5)))` either side of the
//! half-depth contour. Rune strokes take a flat colour, so each ramp is sampled at the centres
//! of four disjoint 0.35 px bands. The bands tile the ramp, so each carries its own alpha
//! directly without stacking.

use super::super::terrain_detail::line;
use super::{RIM, WATER_DEEP, lit, wobble};
use rune::Shape;

/// The shader's ramp width: `1.4 * fw` is 1.4 screen px in `c3:22220`.
pub const RAMP: f32 = 1.4;
/// Band width: four of these tile the 1.4 px ramp (RAMP / 4 = 0.35).
pub const BAND_W: f32 = RAMP / 4.0;

/// Shore: centre distance inside the 0.5 coverage contour and `0.8 * (1 - smoothstep)` there.
pub const SHORE_BANDS: [(f32, f32); 4] = [
    (0.175, 0.766),
    (0.525, 0.547),
    (0.875, 0.253),
    (1.225, 0.034),
];
/// Drop: same centres, `0.6 * (1 - smoothstep)`, drawn on both sides of `abs(t.g - 0.5)`.
pub const DROP_BANDS: [(f32, f32); 4] = [
    (0.175, 0.574),
    (0.525, 0.410),
    (0.875, 0.190),
    (1.225, 0.026),
];

/// The shore's four wobbled bands, inset from the half-coverage outline. The wobble shifts
/// the contour in the shader (`t.r += wob`), so it shifts each band's inset too.
pub fn shore(sh: &mut Shape, outer: &[[f32; 2]]) {
    let (mut mx, mut my) = (0.0, 0.0);
    for p in outer {
        mx += p[0];
        my += p[1];
    }
    let n = outer.len() as f32;
    let c = [mx / n, my / n];
    for (d, a) in SHORE_BANDS {
        let mut band = Vec::with_capacity(49);
        for i in 0..=48 {
            let src = outer[(i * outer.len() / 48).min(outer.len() - 1)];
            let (dx, dy) = (src[0] - c[0], src[1] - c[1]);
            let len = dx.hypot(dy).max(0.01);
            let inset = wobble(src[0], src[1]) + d;
            let k = (len - inset).max(0.0) / len;
            band.push([c[0] + dx * k, c[1] + dy * k]);
        }
        line(sh, &band, BAND_W, lit(RIM, 1.0, a));
    }
}

/// Move a polyline `d` px along its averaged vertex normal. Ends use one side; a closed ring
/// wraps. Only sub-pixel offsets are used, so a simple averaged normal is enough here.
fn offset(loop_: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let n = loop_.len();
    if n < 2 {
        return loop_.to_vec();
    }
    let closed =
        n > 2 && (loop_[0][0] - loop_[n - 1][0]).hypot(loop_[0][1] - loop_[n - 1][1]) < 1e-6;
    (0..n)
        .map(|i| {
            let prev = if closed || i > 0 {
                loop_[(i + n - 1) % n]
            } else {
                loop_[i]
            };
            let next = if closed || i + 1 < n {
                loop_[(i + 1) % n]
            } else {
                loop_[i]
            };
            let (dx, dy) = (next[0] - prev[0], next[1] - prev[1]);
            let len = dx.hypot(dy).max(1e-6);
            [loop_[i][0] - dy / len * d, loop_[i][1] + dx / len * d]
        })
        .collect()
}

/// The half-depth line's eight bands: four centres on each side of the 0.5 depth contour.
pub fn drop(sh: &mut Shape, line_: &[[f32; 2]]) {
    for (d, a) in DROP_BANDS {
        for side in [1.0, -1.0] {
            let band = offset(line_, d * side);
            line(sh, &band, BAND_W, lit(WATER_DEEP, 0.8, a));
        }
    }
}

#[cfg(test)]
#[path = "terrain_water_rim_tests.rs"]
mod tests;
