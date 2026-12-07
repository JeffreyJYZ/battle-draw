//! Marching squares over a cell field: the iso-line where a scalar crosses a value.
//!
//! `water.frag` (`fbb34fa.js`) draws a thin line where the mask's depth channel is half
//! (`drop`, the `abs(t.y - 0.5)` term). The depth channel is a per-cell field, so its
//! half-depth line is exact geometry between cell centres, not a fixed ring.

use super::terrain_cells::Lattice;
use super::terrain_detail::{inside, line};
use crate::sim::terrain_mask::RippleView;

/// One polyline of a contour, in world points.
pub type Line = Vec<[f32; 2]>;

/// The ripple's lit slope at a point, the shader's `light` (`water.frag`): the height
/// gradient over a texel and a half either way, dotted with the light direction
/// `(-0.6, -0.8)` and divided by that span.
pub fn ripple_light(v: &RippleView, x: f32, y: f32) -> f32 {
    let d = v.cell * 1.5;
    let hl = v.sample(x - d, y);
    let hr = v.sample(x + d, y);
    let hu = v.sample(x, y - d);
    let hd = v.sample(x, y + d);
    ((hr - hl) * -0.6 + (hd - hu) * -0.8) / 1.5
}

/// The light at which the shader starts drawing a crest, and where it stops.
pub const RIPPLE_CREST: f32 = 0.1;
/// The light at which its back starts to shade.
pub const RIPPLE_SHADE: f32 = -0.1;

/// A ripple's crest and its shaded back as iso-lines of the lit height field: the same
/// contour pass the depth line uses, over the shader's `light` instead of a mask channel.
/// One line per crossing, in the crest's white and the deep's shade.
pub fn ripple_lines(sh: &mut rune::Shape, outline: &[[f32; 2]], v: &RippleView) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in outline {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let cell = v.cell.max(1.0);
    let cols = (((x1 - x0) / cell).ceil() as usize + 1).max(2);
    let rows = (((y1 - y0) / cell).ceil() as usize + 1).max(2);
    let lat = Lattice {
        x0,
        y0,
        cell,
        cols,
        rows,
    };
    let mut light = Vec::with_capacity(cols * rows);
    let rim: Vec<[f32; 2]> = outline.to_vec();
    for r in 0..rows {
        for c in 0..cols {
            let p = [lat.left(c) + cell * 0.5, lat.top(r) + cell * 0.5];
            let l = ripple_light(v, p[0], p[1]);
            // Off the water's own outline the field is not lit, as the shader discards there.
            light.push(if inside(std::slice::from_ref(&rim), p) {
                l
            } else {
                0.0
            });
        }
    }
    for l in iso_lines(&light, &lat, RIPPLE_CREST) {
        line(sh, &l, 1.2, crest_colour());
    }
    for l in iso_lines(&light, &lat, RIPPLE_SHADE) {
        line(sh, &l, 1.2, shade_colour());
    }
}

fn crest_colour() -> rune::Color {
    rune::Color {
        r: 0.95,
        g: 0.99,
        b: 1.0,
        a: 0.6,
    }
}

fn shade_colour() -> rune::Color {
    rune::Color {
        r: 0.34 * 0.86,
        g: 0.68 * 0.86,
        b: 0.87 * 0.86,
        a: 0.5,
    }
}

#[cfg(test)]
#[path = "terrain_contour_tests.rs"]
mod tests;

/// The iso-lines of `channel` at `iso` over `lat`, chained end to end: a closed ring is one
/// polyline, not one segment per cell. A shared edge point is computed from the same two cell
/// values in the same order by both cells, so the points compare exactly and the chain never
/// splits on a rounding difference.
pub fn iso_lines(channel: &[f32], lat: &Lattice, iso: f32) -> Vec<Line> {
    let v = |c: usize, r: usize| channel.get(r * lat.cols + c).copied().unwrap_or(0.0);
    let x = |i: usize| lat.left(i) + lat.cell * 0.5;
    let y = |i: usize| lat.top(i) + lat.cell * 0.5;
    let t = |p: f32, q: f32| {
        if (q - p).abs() > 1e-9 {
            ((iso - p) / (q - p)).clamp(0.0, 1.0)
        } else {
            0.5
        }
    };
    let mut segs: Vec<([f32; 2], [f32; 2])> = Vec::new();
    for r in 0..lat.rows.saturating_sub(1) {
        for c in 0..lat.cols.saturating_sub(1) {
            let (a, b) = (v(c, r), v(c + 1, r));
            let (d, e) = (v(c, r + 1), v(c + 1, r + 1));
            let idx = u8::from(a > iso)
                | u8::from(b > iso) << 1
                | u8::from(e > iso) << 2
                | u8::from(d > iso) << 3;
            if idx == 0 || idx == 15 {
                continue;
            }
            // Canonical order per edge: top and bottom left to right, sides top to bottom.
            let top = [x(c) + lat.cell * t(a, b), y(r)];
            let right = [x(c + 1), y(r) + lat.cell * t(b, e)];
            let bottom = [x(c) + lat.cell * t(d, e), y(r + 1)];
            let left = [x(c), y(r) + lat.cell * t(a, d)];
            // A saddle is resolved by the cell's mean, so the two crossings agree with their
            // neighbours instead of picking a fixed pairing.
            let mid = (a + b + d + e) * 0.25;
            match idx {
                1 | 14 => segs.push((left, top)),
                2 | 13 => segs.push((top, right)),
                3 | 12 => segs.push((left, right)),
                4 | 11 => segs.push((right, bottom)),
                6 | 9 => segs.push((top, bottom)),
                7 | 8 => segs.push((left, bottom)),
                5 if mid > iso => {
                    segs.push((left, bottom));
                    segs.push((top, right));
                }
                5 => {
                    segs.push((left, top));
                    segs.push((right, bottom));
                }
                10 if mid > iso => {
                    segs.push((left, top));
                    segs.push((right, bottom));
                }
                10 => {
                    segs.push((left, bottom));
                    segs.push((top, right));
                }
                _ => {}
            }
        }
    }
    chain(segs)
}

/// Join segments that share an endpoint into polylines. The segment count is the crossed
/// cells' count, so the linear scans stay small.
fn chain(mut segs: Vec<([f32; 2], [f32; 2])>) -> Vec<Line> {
    let mut lines = Vec::new();
    while let Some((a, b)) = segs.pop() {
        let mut line = vec![a, b];
        loop {
            let head = line[0];
            let tail = *line.last().unwrap_or(&head);
            let mut grew = false;
            if let Some(k) = segs.iter().position(|s| s.0 == tail || s.1 == tail) {
                let s = segs.swap_remove(k);
                line.push(if s.0 == tail { s.1 } else { s.0 });
                grew = true;
            }
            if let Some(k) = segs.iter().position(|s| s.0 == head || s.1 == head) {
                let s = segs.swap_remove(k);
                line.insert(0, if s.0 == head { s.1 } else { s.0 });
                grew = true;
            }
            if !grew {
                break;
            }
        }
        lines.push(line);
    }
    lines
}
