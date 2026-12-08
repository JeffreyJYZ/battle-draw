//! The water field's wet outline at half coverage, one loop per connected body.
//!
//! Split from [`super`] to keep each file under the repo's line cap. The crossing sits at
//! `0.5 - EDGE_OFFSET` of the raw wet channel, the shader's `t.r += 0.1` before its half-way
//! test (`water.frag`, `c3e6031.pretty.js:22220`).

use super::{EDGE_OFFSET, Lattice, cover};
use crate::sim::terrain_mask::WaterCells;

/// The 0.5 coverage crossing on one side of row `r`'s run, interpolated between cell centres.
fn span_edge(f: &WaterCells, lat: &Lattice, r: usize, c: usize, right: bool) -> [f32; 2] {
    let w = cover(f, r * lat.cols + c);
    let centre = lat.left(c) + lat.cell * 0.5;
    let has = if right { c + 1 < lat.cols } else { c > 0 };
    let n = if right { c + 1 } else { c.saturating_sub(1) };
    let nw = if has { cover(f, r * lat.cols + n) } else { 0.0 };
    let cut = 0.5 - EDGE_OFFSET;
    let t = if (w - nw).abs() > 1e-6 {
        (w - cut) / (w - nw)
    } else {
        // Two equal cells give no crossing direction: the edge is half a cell out, the shared
        // boundary of the pair.
        0.5
    };
    // No neighbour to interpolate against: the crossing can only sit on the field's own edge.
    let t = if has { t } else { t.clamp(0.0, 0.5) };
    let dx = if right { lat.cell * t } else { -lat.cell * t };
    [centre + dx, lat.top(r) + lat.cell * 0.5]
}

/// The field's wet outline at half coverage, one loop per connected body: each component's
/// right crossings walked down, then its left crossings walked up. Empty when no row is wet.
pub fn outline(f: &WaterCells, lat: &Lattice) -> Vec<Vec<[f32; 2]>> {
    let mut out = Vec::new();
    let mut seen = vec![false; lat.cols * lat.rows];
    // Per-row extremes of the component being walked, reset only on its rows.
    let mut lo = vec![usize::MAX; lat.rows];
    let mut hi = vec![0usize; lat.rows];
    let mut touched: Vec<usize> = Vec::new();
    for start in 0..seen.len() {
        if seen[start] || cover(f, start) <= 0.0 {
            continue;
        }
        seen[start] = true;
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let (c, r) = (i % lat.cols, i / lat.cols);
            if lo[r] == usize::MAX {
                touched.push(r);
            }
            lo[r] = lo[r].min(c);
            hi[r] = hi[r].max(c);
            let mut visit = |j: usize, ok: bool| {
                if ok && !seen[j] && cover(f, j) > 0.0 {
                    seen[j] = true;
                    stack.push(j);
                }
            };
            visit(i.wrapping_sub(1), c > 0);
            visit(i + 1, c + 1 < lat.cols);
            visit(i.wrapping_sub(lat.cols), r > 0);
            visit(i + lat.cols, r + 1 < lat.rows);
        }
        let (mut left, mut right) = (Vec::new(), Vec::new());
        for &r in &touched {
            left.push(span_edge(f, lat, r, lo[r], false));
            right.push(span_edge(f, lat, r, hi[r], true));
        }
        let mut l = right;
        l.extend(left.into_iter().rev());
        if l.len() >= 3 {
            l.push(l[0]);
            out.push(l);
        }
        for r in touched.drain(..) {
            lo[r] = usize::MAX;
            hi[r] = 0;
        }
    }
    out
}
