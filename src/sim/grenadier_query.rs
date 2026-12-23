//! The Grenadier's unit queries (`c3e6031.pretty.js:3434-3464`, `:4980-4988`,
//! `:5043`): live, non-prop bodies around a point, from the grid when present.

use crate::sim::fmath::Det;
use crate::sim::unit::Unit;
use crate::sim::world::World;
use crate::types::Vec2;

/// Live, non-prop indices within `radius` of `at` that `keep` accepts, from
/// the grid when present and by full scan otherwise, in ascending index order
/// and capped. The bundle's `queryRadius` walks cells instead; the order only
/// decides which bodies a cap of 24 keeps.
pub fn gather(
    w: &World,
    at: Vec2,
    radius: f32,
    cap: usize,
    keep: impl Fn(&Unit) -> bool,
) -> Vec<usize> {
    let r2 = radius * radius;
    let mut out = Vec::new();
    let inside = |u: &Unit| {
        u.alive
            && u.hp > 0.0
            && !u.is_prop()
            && keep(u)
            && (at.x - u.pos.x).det_powi(2) + (at.y - u.pos.y).det_powi(2) <= r2
    };
    if w.grid.is_empty() || w.grid_cell <= 0.0 {
        for (j, u) in w.units.iter().enumerate() {
            if inside(u) {
                out.push(j);
            }
        }
    } else {
        let cols = (w.w / w.grid_cell).ceil() as usize + 1;
        let rows = (w.h / w.grid_cell).ceil() as usize + 1;
        let c0 = ((at.x - radius) / w.grid_cell).floor().max(0.0) as usize;
        let c1 = ((at.x + radius) / w.grid_cell)
            .ceil()
            .min(cols as f32 - 1.0) as usize;
        let r0 = ((at.y - radius) / w.grid_cell).floor().max(0.0) as usize;
        let r1 = ((at.y + radius) / w.grid_cell)
            .ceil()
            .min(rows as f32 - 1.0) as usize;
        for cy in r0..=r1 {
            for cx in c0..=c1 {
                let idx = cy * cols + cx;
                if idx >= w.grid.len() {
                    continue;
                }
                for &j in &w.grid[idx] {
                    if inside(&w.units[j]) {
                        out.push(j);
                    }
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out.truncate(cap);
    out
}
