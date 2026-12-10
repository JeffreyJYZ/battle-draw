//! Targeting. Damage itself lives in `damage.rs`, projectile travel in
//! `projectile_step.rs`.

use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub fn dist(a: Vec2, b: Vec2) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

/// Nearest live enemy within `range`, using the spatial grid when present.
pub fn nearest_enemy(w: &World, i: usize, range: f32) -> Option<usize> {
    if w.grid.is_empty() {
        // The bench and the unit tests drive a world without a grid.
        let mut best = None;
        let mut best_d2 = range * range;
        for (j, v) in w.units.iter().enumerate() {
            if j == i || !v.alive || v.team == w.units[i].team || v.is_prop() {
                continue;
            }
            let d2 =
                (w.units[i].pos.x - v.pos.x).det_powi(2) + (w.units[i].pos.y - v.pos.y).det_powi(2);
            if d2 < best_d2 {
                best_d2 = d2;
                best = Some(j);
            }
        }
        return best;
    }
    let u = &w.units[i];
    let mut best = None;
    let mut best_d2 = range * range;
    let cols = (w.w / w.grid_cell).ceil() as usize + 1;
    let rows = (w.h / w.grid_cell).ceil() as usize + 1;
    let c0 = ((u.pos.x - range) / w.grid_cell).floor().max(0.0) as usize;
    let c1 = ((u.pos.x + range) / w.grid_cell)
        .ceil()
        .min(cols as f32 - 1.0) as usize;
    let r0 = ((u.pos.y - range) / w.grid_cell).floor().max(0.0) as usize;
    let r1 = ((u.pos.y + range) / w.grid_cell)
        .ceil()
        .min(rows as f32 - 1.0) as usize;
    for cy in r0..=r1 {
        for cx in c0..=c1 {
            let idx = cy * cols + cx;
            if idx >= w.grid.len() {
                continue;
            }
            for &j in &w.grid[idx] {
                if j == i {
                    continue;
                }
                let v = &w.units[j];
                if !v.alive || v.team == u.team {
                    continue;
                }
                let d2 = (u.pos.x - v.pos.x).det_powi(2) + (u.pos.y - v.pos.y).det_powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best = Some(j);
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::super::world::Unit;
    use super::*;
    use crate::types::Vec2;

    fn unit(id: u32, team: u8, x: f32) -> Unit {
        super::super::world::mk_unit(id, team, 0, Vec2 { x, y: 10.0 })
    }

    #[test]
    fn nearest() {
        let mut w = World::new(100.0, 100.0, 1);
        w.units.push(unit(0, 0, 10.0));
        w.units.push(unit(1, 1, 20.0));
        assert_eq!(nearest_enemy(&w, 0, 100.0), Some(1));
    }
}
