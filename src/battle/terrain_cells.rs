//! The per-cell fluid field as drawable geometry: its lattice, its wet outline and its depth
//! runs batched into rectangles.
//!
//! `water.frag` (`fbb34fa.js`) samples a per-cell texture over the footprint's quad: red is
//! coverage, green the depth. [`WaterCells`] publishes those channels plus the bundle's own
//! `level`, so the renderer draws the real field instead of a fixed inset ramp. Everything here
//! is batched: a run of like cells is one rectangle, merged down the rows while it stays
//! identical, so a solid band costs one contour, never one per cell.

use crate::sim::terrain_mask::WaterCells;
use crate::types::Vec2;

/// Coverage bands a run is quantised to for its alpha.
pub const WET_BANDS: u32 = 4;

/// The shore is cut this much past half coverage: the water shader adds it to
/// the red channel before its half-way test (`t.r += 0.1`, `c3e6031.pretty.js:22220`),
/// so the two box blurs do not shrink a small dab.
pub const EDGE_OFFSET: f32 = 0.1;

/// The lattice a field sits on, in world points. The sim anchors it at the world origin
/// (`terrain_cells::Grid::over`: `floor((pos - radius) / cell)`), so the renderer recovers the
/// same lattice from the footprint the field was built for.
#[derive(Clone, Copy, Debug)]
pub struct Lattice {
    pub x0: f32,
    pub y0: f32,
    pub cell: f32,
    pub cols: usize,
    pub rows: usize,
}

impl Lattice {
    /// The lattice of `f` over a footprint at `pos` with `radius`.
    pub fn of(f: &WaterCells, pos: Vec2, radius: f32) -> Self {
        let cell = if f.cell > 0.0 { f.cell } else { 8.0 };
        Self {
            x0: ((pos.x - radius) / cell).floor() * cell,
            y0: ((pos.y - radius) / cell).floor() * cell,
            cell,
            cols: usize::from(f.cols),
            rows: usize::from(f.rows),
        }
    }

    /// The cell's left and top edges, in world points.
    pub fn left(&self, c: usize) -> f32 {
        self.x0 + c as f32 * self.cell
    }

    pub fn top(&self, r: usize) -> f32 {
        self.y0 + r as f32 * self.cell
    }
}

/// A cell's coverage: the published wet channel, or 1 for a wet level when the channel is
/// absent, so a field built from `level` alone still draws.
fn cover(f: &WaterCells, i: usize) -> f32 {
    match f.wet.get(i) {
        Some(&w) => w.clamp(0.0, 1.0),
        None if f.level_at(i) > 0.0 => 1.0,
        None => 0.0,
    }
}

/// The 0.5 coverage crossing on one side of row `r`'s run, interpolated between cell centres.
/// The cut sits at `0.5 - EDGE_OFFSET` of the raw wet channel, as the shader's `t.r += 0.1` does.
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

/// The field's wet outline at half coverage, as one loop: each row's right crossing walked
/// down, then its left crossing walked up. Empty when no row is wet.
pub fn outline(f: &WaterCells, lat: &Lattice) -> Vec<[f32; 2]> {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for r in 0..lat.rows {
        let (mut lo, mut hi) = (None, None);
        for c in 0..lat.cols {
            if cover(f, r * lat.cols + c) > 0.0 {
                hi = Some(c);
                lo.get_or_insert(c);
            }
        }
        if let (Some(lo), Some(hi)) = (lo, hi) {
            left.push(span_edge(f, lat, r, lo, false));
            right.push(span_edge(f, lat, r, hi, true));
        }
    }
    let mut out = right;
    out.extend(left.into_iter().rev());
    if out.len() >= 3 {
        out.push(out[0]);
    }
    out
}

/// One drawable run: a rectangle in world points sharing one quantised band key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    /// `level band | wet band << 8`, the colour this run is drawn in.
    key: u32,
    /// `[x0, y0, x1, y1]`.
    pub rect: [f32; 4],
}

impl Run {
    pub fn key(&self) -> u32 {
        self.key
    }

    /// The deep-channel mix this run samples, 0..1: the middle of its band.
    /// `water.frag` mixes the shore band to the deep colour by `m.g`, the
    /// softened deep mask (`c3e6031.pretty.js:22220`), so this is that channel,
    /// not the raw level.
    pub fn depth(&self, bands: u32) -> f32 {
        ((self.key & 0xff) as f32 / bands.max(1) as f32).clamp(0.0, 1.0)
    }

    /// The coverage this run draws at, 0..1: the middle of its band.
    pub fn wet(&self) -> f32 {
        (((self.key >> 8) as f32 + 0.5) / WET_BANDS as f32).clamp(0.0, 1.0)
    }
}

/// The band key of cell `i` at `bands` deep-channel steps: the shader's green
/// mix in the low byte, its red coverage in the high one.
fn key_of(f: &WaterCells, i: usize, bands: u32) -> u32 {
    let g = (f.deep_at(i).clamp(0.0, 1.0) * bands as f32).round() as u32;
    let w = (cover(f, i) * WET_BANDS as f32) as u32;
    g.min(bands) | (w.min(WET_BANDS - 1) << 8)
}

/// The field's wet cells batched: horizontal runs sharing a key, merged down the rows while
/// the run stays identical, so a solid band is one rectangle instead of one per cell.
pub fn runs(f: &WaterCells, lat: &Lattice, bands: u32) -> Vec<Run> {
    let bands = bands.max(1);
    let mut done = Vec::new();
    let mut open: Vec<Run> = Vec::new();
    for r in 0..lat.rows {
        let mut next: Vec<Run> = Vec::new();
        let mut c = 0;
        while c < lat.cols {
            // The shader discards where its coverage channel is zero, so a dry cell is
            // never a run, whatever depth the softened mask carries there.
            if cover(f, r * lat.cols + c) <= 0.0 {
                c += 1;
                continue;
            }
            let key = key_of(f, r * lat.cols + c, bands);
            let start = c;
            c += 1;
            while c < lat.cols
                && cover(f, r * lat.cols + c) > 0.0
                && key_of(f, r * lat.cols + c, bands) == key
            {
                c += 1;
            }
            let (x0, x1) = (lat.left(start), lat.left(c));
            let above = open
                .iter()
                .position(|o| o.key == key && o.rect[0] == x0 && o.rect[2] == x1);
            match above {
                Some(k) => {
                    let mut o = open.swap_remove(k);
                    o.rect[3] = lat.top(r + 1);
                    next.push(o);
                }
                None => next.push(Run {
                    key,
                    rect: [x0, lat.top(r), x1, lat.top(r + 1)],
                }),
            }
        }
        done.append(&mut open);
        open = next;
    }
    done.append(&mut open);
    done
}

#[cfg(test)]
#[path = "terrain_cells_tests.rs"]
mod tests;
