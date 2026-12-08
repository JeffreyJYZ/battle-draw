//! Water taint: the plague's murk spreading from cell to cell.
//!
//! The bundle keeps a per-cell expiry `taint` and the time each cell first
//! caught (`taintSince`) on its water field (`c3e6031.pretty.js:11968-11971`).
//! `taintAt` (`:12140-12151`) stamps a wet cell, `spreadTaint` (`:12152-12182`)
//! runs one 8-connected pass paying a step cost per move, and the water shader
//! turns both into its blue channel (`fillTaint`, `:24577-24626`): a deep,
//! still-live cell fades in over half a second and out over its last three.

use super::{DEEP_LEVEL, WET_LEVEL, WaterField};
use crate::sim::terrain_cells::soften;
use crate::types::Vec2;

/// The spread's per-move cost, the bundle's `t` (`spreadTaint(time, 1.5)`).
pub const TAINT_SPREAD_STEP: f32 = 1.5;
/// How long one stamp lasts, the bundle's `O` (`:805`): 25 s.
pub const TAINT_LIFE: f32 = 25.0;
/// The chance gate for an orthogonal move (module 461 `S`, `:12313`).
pub const TAINT_ORTHO: f32 = 0.9;
/// The chance gate for a diagonal move (module 461 `M`, `:12314`).
pub const TAINT_DIAG: f32 = 0.6;
/// The shader's fade-in, seconds (`:24594`).
pub const TAINT_RISE: f32 = 0.5;
/// The shader's fade-out, seconds (`:24594`).
pub const TAINT_FADE: f32 = 3.0;

/// The 8-neighbour offsets (`k`, `A`, `:12311-12312`), orthogonal first.
const DX: [i32; 8] = [1, -1, 0, 0, 1, 1, -1, -1];
const DY: [i32; 8] = [0, 0, 1, -1, 1, -1, 1, -1];

impl WaterField {
    /// `taintAt` (`:12140-12151`): stamp the wet cell at `p` to expire at
    /// `expiry`, recording when it first caught. A dry cell never takes.
    pub fn taint_at(&mut self, p: Vec2, expiry: f32, time: f32) {
        let Some(i) = self.grid.index(p) else {
            return;
        };
        if self.level[i] < WET_LEVEL || self.taint[i] >= expiry {
            return;
        }
        if self.taint[i] < expiry - 1.0 {
            self.taint_version += 1;
        }
        if self.taint[i] <= time {
            self.taint_since[i] = time;
        }
        self.taint[i] = expiry;
        self.taint_ends = self.taint_ends.max(expiry);
    }

    /// The bundle's own stamp (`:908`): taint at `p` for [`TAINT_LIFE`] seconds.
    pub fn infect(&mut self, p: Vec2, time: f32) {
        self.taint_at(p, time + TAINT_LIFE, time);
    }

    /// One spread pass at the bundle's step (`:819`).
    pub fn spread(&mut self, time: f32) {
        self.spread_taint(time, TAINT_SPREAD_STEP);
    }

    /// `spreadTaint` (`:12152-12182`): one pass from every live cell, each move
    /// costing `step` (more diagonally) and gated by a hash of the target cell
    /// and the pass number, so the front is ragged but deterministic.
    pub fn spread_taint(&mut self, time: f32, step: f32) {
        if self.taint_ends <= time {
            return;
        }
        let (cols, rows) = (self.grid.cols, self.grid.rows);
        let mut next = self.taint.clone();
        let mut changed = false;
        for r in 0..rows {
            for c in 0..cols {
                let m = r * cols + c;
                if self.taint[m] - step <= time {
                    continue;
                }
                for v in 0..8 {
                    let x = c as i32 + DX[v];
                    let y = r as i32 + DY[v];
                    if x < 0 || y < 0 || x >= cols as i32 || y >= rows as i32 {
                        continue;
                    }
                    let i = y as usize * cols + x as usize;
                    let diag = DX[v] != 0 && DY[v] != 0;
                    let limit = if diag { TAINT_DIAG } else { TAINT_ORTHO };
                    if spread_hash(i, self.spread_steps) > limit {
                        continue;
                    }
                    let cost = step * if diag { std::f32::consts::SQRT_2 } else { 1.0 };
                    let t = self.taint[m] - cost;
                    if t <= time || self.level[i] < WET_LEVEL || next[i] >= t {
                        continue;
                    }
                    if next[i] <= time {
                        changed = true;
                        self.taint_since[i] = time;
                    }
                    next[i] = t;
                }
            }
        }
        self.taint.copy_from_slice(&next);
        self.spread_steps += 1;
        if changed {
            self.taint_version += 1;
        }
    }

    /// `taintedAt` (`:12183-12190`): wet and still live at `time`.
    pub fn tainted_at(&self, p: Vec2, time: f32) -> bool {
        if self.taint_ends <= time {
            return false;
        }
        self.grid
            .index(p)
            .is_some_and(|i| self.level[i] >= WET_LEVEL && self.taint[i] > time)
    }

    /// The shader's blue channel over the whole grid (`fillTaint`,
    /// `:24577-24626`): deep, still-live cells fade in over [`TAINT_RISE`] and
    /// out over [`TAINT_FADE`], then `soften` runs the shader's two 3x3 mean
    /// passes over the result.
    pub fn taint_channel(&self, time: f32) -> Vec<f32> {
        let (cols, rows) = (self.grid.cols, self.grid.rows);
        let n = self.grid.cells();
        if time >= self.taint_ends + TAINT_FADE {
            return vec![0.0; n];
        }
        // The shader tracks the dirty box of non-zero cells and only writes
        // blue inside it (`:24589-24626`); everything outside is cleared.
        let (mut c0, mut r0, mut c1, mut r1) = (cols, rows, 0usize, 0usize);
        let mut raw = vec![0.0f32; n];
        for r in 0..rows {
            for c in 0..cols {
                let i = r * cols + c;
                let end = self.taint[i];
                if end <= time || self.level[i] < DEEP_LEVEL {
                    continue;
                }
                let rise = (time - self.taint_since[i]) / TAINT_RISE;
                let fade = (end - time) / TAINT_FADE;
                raw[i] = 1.0f32.min(rise).min(fade);
                if raw[i] != 0.0 {
                    c0 = c0.min(c);
                    r0 = r0.min(r);
                    c1 = c1.max(c);
                    r1 = r1.max(r);
                }
            }
        }
        if r1 < r0 || c1 < c0 {
            return vec![0.0; n];
        }
        let mut out = soften(&raw, cols, rows);
        for r in 0..rows {
            for c in 0..cols {
                if r < r0 || r > r1 || c < c0 || c > c1 {
                    out[r * cols + c] = 0.0;
                }
            }
        }
        out
    }

    /// The latest expiry anywhere, 0 when nothing ever caught (`taintEnds`).
    pub fn taint_ends(&self) -> f32 {
        self.taint_ends
    }

    /// The expiry at cell `i`, 0 when it never caught.
    pub fn taint_at_index(&self, i: usize) -> f32 {
        self.taint.get(i).copied().unwrap_or(0.0)
    }

    /// The time cell `i` first caught its current taint.
    pub fn taint_since_at(&self, i: usize) -> f32 {
        self.taint_since.get(i).copied().unwrap_or(0.0)
    }

    /// The upload version (`taintVersion`), bumped on every visible change.
    pub fn taint_version(&self) -> u32 {
        self.taint_version
    }
}

/// The spread hash `E` (`:12315-12322`): a 32-bit mix of the cell index and
/// the pass number, in `[0, 1)`.
fn spread_hash(cell: usize, step: u32) -> f32 {
    let a = (cell as i32).wrapping_add(1).wrapping_mul(374761393);
    let b = (step as i32).wrapping_add(7).wrapping_mul(668265263);
    let mut n = a ^ b;
    n = (n ^ ((n as u32) >> 13) as i32).wrapping_mul(1274126177);
    n ^= ((n as u32) >> 16) as i32;
    (n as u32) as f32 / 4294967296.0
}

#[cfg(test)]
#[path = "terrain_mask_taint_tests.rs"]
mod tests;
