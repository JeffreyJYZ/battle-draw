//! The fluid lattice: one cell grid in world space, shared by the water, ice and
//! ripple fields.
//!
//! The bundle keeps a grid per layer over the whole battle map, `tile = 8` px
//! anchored at the world origin (`c3e6031.pretty.js:11982-11985`). A footprint's
//! window is that same lattice cropped to its bounding box, so a field built
//! over the world and one built over a single dab agree cell for cell.

use crate::sim::terrain_cells::TILE;
use crate::types::Vec2;

/// A rectangular cell lattice: `cols x rows` cells of [`TILE`] px, the first
/// cell's corner at `(x0 * TILE, y0 * TILE)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldGrid {
    pub x0: i32,
    pub y0: i32,
    pub cols: usize,
    pub rows: usize,
}

impl FieldGrid {
    /// The whole battle map, anchored at the origin: the reference's `resize`
    /// (`:11982-11985`).
    pub fn world(w: f32, h: f32) -> Self {
        Self {
            x0: 0,
            y0: 0,
            cols: tiles(w),
            rows: tiles(h),
        }
    }

    /// The lattice over a disc's bounding box, the same anchor rule as the
    /// world grid.
    pub fn over(pos: Vec2, radius: f32) -> Self {
        Self::around(pos, radius, 0.0)
    }

    /// [`over`](Self::over) widened by `margin` px on every side, so a field
    /// read near the edge is not cut by its own window's shore.
    pub fn around(pos: Vec2, radius: f32, margin: f32) -> Self {
        // A local window past this is all interior: the shore distance
        // saturates after three cells, so more cells carry no information and
        // only cost memory.
        let r = radius.clamp(0.0, MAX_LOCAL_RADIUS) + margin.max(0.0);
        let x0 = tile(pos.x - r);
        let y0 = tile(pos.y - r);
        Self {
            x0,
            y0,
            cols: (tile(pos.x + r) as i64 - x0 as i64 + 1).max(1) as usize,
            rows: (tile(pos.y + r) as i64 - y0 as i64 + 1).max(1) as usize,
        }
    }

    pub fn cells(&self) -> usize {
        self.cols * self.rows
    }

    pub fn is_empty(&self) -> bool {
        self.cells() == 0
    }

    /// The centre of cell `i`, in world px.
    pub fn centre(&self, i: usize) -> Vec2 {
        self.centre_at(i % self.cols.max(1), i / self.cols.max(1))
    }

    pub fn centre_at(&self, c: usize, r: usize) -> Vec2 {
        Vec2 {
            x: (self.x0 + c as i32) as f32 * TILE + TILE * 0.5,
            y: (self.y0 + r as i32) as f32 * TILE + TILE * 0.5,
        }
    }

    /// The cell holding `p`, if the lattice covers it.
    pub fn index(&self, p: Vec2) -> Option<usize> {
        // i64 for the same reason as [`span`]: a saturated `tile` minus an
        // opposite-saturated origin would overflow i32.
        let c = tile(p.x) as i64 - self.x0 as i64;
        let r = tile(p.y) as i64 - self.y0 as i64;
        if c < 0 || r < 0 || c >= self.cols as i64 || r >= self.rows as i64 {
            None
        } else {
            Some(r as usize * self.cols + c as usize)
        }
    }

    /// The window of a footprint inside this lattice as
    /// `(col0, row0, cols, rows)`, clamped to the lattice.
    pub fn window(&self, pos: Vec2, radius: f32) -> (usize, usize, usize, usize) {
        let r = radius.max(0.0);
        // i64: an infinite or absurd radius saturates `tile` at the i32 bounds,
        // and the subtraction in i32 would overflow.
        let c0 = span(pos.x - r, self.x0, self.cols, 0);
        let r0 = span(pos.y - r, self.y0, self.rows, 0);
        let c1 = span(pos.x + r, self.x0, self.cols, 1);
        let r1 = span(pos.y + r, self.y0, self.rows, 1);
        (c0, r0, c1.saturating_sub(c0), r1.saturating_sub(r0))
    }

    /// True when a footprint's bounding box shares any cell with this lattice.
    pub fn touches(&self, pos: Vec2, radius: f32) -> bool {
        let (_, _, cols, rows) = self.window(pos, radius);
        cols > 0 && rows > 0
    }
}

fn tile(v: f32) -> i32 {
    (v / TILE).floor() as i32
}

/// A local lattice never spans more than this radius: the shore distance
/// saturates after three cells, so a bigger window is all interior.
const MAX_LOCAL_RADIUS: f32 = 1024.0;

/// `tile(v)` as an offset from `base`, clamped to `0..=n` and shifted by `plus`.
fn span(v: f32, base: i32, n: usize, plus: i64) -> usize {
    (tile(v) as i64 - base as i64 + plus).clamp(0, n as i64) as usize
}

fn tiles(v: f32) -> usize {
    ((v / TILE).ceil() as usize).max(1)
}
