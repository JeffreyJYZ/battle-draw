//! The fluid mask's shared plumbing: the cell lattice, the chamfer distance and
//! the box soften, each ported from the bundle.
//!
//! Split from [`super::terrain_mask`] and [`super::terrain_ice`] so each file
//! keeps one responsibility and stays under the repo's line cap.

use crate::types::Vec2;

/// The bundle's fluid tile, 8 px (`c3e6031.pretty.js:11952`, module 461 `c`).
pub const TILE: f32 = 8.0;

/// A footprint's cell lattice: the bundle's tile 8 anchored at the world
/// origin, exactly as `resize` anchors it (`:11982-11985`).
pub struct Grid {
    x0: i32,
    y0: i32,
    pub cols: usize,
    pub rows: usize,
}

impl Grid {
    /// The lattice over the bounding box of a disc.
    pub fn over(pos: Vec2, radius: f32) -> Self {
        let tile = |v: f32| (v / TILE).floor() as i32;
        let x0 = tile(pos.x - radius);
        let y0 = tile(pos.y - radius);
        Self {
            x0,
            y0,
            cols: (tile(pos.x + radius) - x0 + 1) as usize,
            rows: (tile(pos.y + radius) - y0 + 1) as usize,
        }
    }

    pub fn cells(&self) -> usize {
        self.cols * self.rows
    }

    /// The centre of cell `i`, in world px.
    pub fn at(&self, i: usize) -> Vec2 {
        let c = (i % self.cols) as i32;
        let r = (i / self.cols) as i32;
        Vec2 {
            x: (self.x0 + c) as f32 * TILE + TILE * 0.5,
            y: (self.y0 + r) as f32 * TILE + TILE * 0.5,
        }
    }
}

/// The bundle's two-pass chamfer distance to the nearest dry cell, in place
/// (`shelve`'s own loops, `:12104-12127`): 8-connected steps of one, and the
/// field's border is a shore of one.
pub fn shelve(v: &mut [u8], cols: usize, rows: usize) {
    for r in 0..rows {
        for c in 0..cols {
            let i = r * cols + c;
            if v[i] == 0 {
                continue;
            }
            let mut d = v[i];
            if c > 0 {
                d = d.min(v[i - 1] + 1);
            }
            if r > 0 {
                d = d.min(v[i - cols] + 1);
            }
            if c > 0 && r > 0 {
                d = d.min(v[i - cols - 1] + 1);
            }
            if c + 1 < cols && r > 0 {
                d = d.min(v[i - cols + 1] + 1);
            }
            if c == 0 || r == 0 {
                d = d.min(1);
            }
            v[i] = d;
        }
    }
    for r in (0..rows).rev() {
        for c in (0..cols).rev() {
            let i = r * cols + c;
            if v[i] == 0 {
                continue;
            }
            let mut d = v[i];
            if c + 1 < cols {
                d = d.min(v[i + 1] + 1);
            }
            if r + 1 < rows {
                d = d.min(v[i + cols] + 1);
            }
            if c + 1 < cols && r + 1 < rows {
                d = d.min(v[i + cols + 1] + 1);
            }
            if c > 0 && r + 1 < rows {
                d = d.min(v[i + cols - 1] + 1);
            }
            if c + 1 == cols || r + 1 == rows {
                d = d.min(1);
            }
            v[i] = d;
        }
    }
}

pub fn threshold(v: &[f32], cut: f32) -> Vec<f32> {
    v.iter()
        .map(|&x| if x >= cut { 1.0 } else { 0.0 })
        .collect()
}

/// `pt` (`:24629-24644`): a 3x3 mean with the edges clamped by skipping, run
/// twice, which is the two softenings an uploaded mask gets.
pub fn soften(v: &[f32], cols: usize, rows: usize) -> Vec<f32> {
    let once = |src: &[f32]| {
        let mut out = vec![0.0; src.len()];
        for r in 0..rows {
            for c in 0..cols {
                let (mut sum, mut n) = (0.0, 0.0);
                for dr in -1i32..=1 {
                    let rr = r as i32 + dr;
                    if rr < 0 || rr >= rows as i32 {
                        continue;
                    }
                    for dc in -1i32..=1 {
                        let cc = c as i32 + dc;
                        if cc < 0 || cc >= cols as i32 {
                            continue;
                        }
                        sum += src[rr as usize * cols + cc as usize];
                        n += 1.0;
                    }
                }
                out[r * cols + c] = sum / n;
            }
        }
        out
    };
    once(&once(v))
}
