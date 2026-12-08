//! Marching squares over a cell field: the iso-line where a scalar crosses a value.
//!
//! `water.frag` (`fbb34fa.js`) draws a thin line where the mask's depth channel is half
//! (`drop`, the `abs(t.y - 0.5)` term). The depth channel is a per-cell field, so its
//! half-depth line is exact geometry between cell centres, not a fixed ring.

use super::terrain_cells::Lattice;

/// One polyline of a contour, in world points.
pub type Line = Vec<[f32; 2]>;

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
