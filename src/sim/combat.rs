//! Targeting. Damage itself lives in `damage.rs`, projectile travel in
//! `projectile_step.rs`.

use super::defs::UNIT_DEFS;
use super::defs_flags::sees_lurkers_for;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub fn dist(a: Vec2, b: Vec2) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

/// Nearest live enemy within `range`, using the spatial grid when present.
///
/// A prop is not excluded: the bundle acquires over the enemy faction mask with
/// no prop test (`c3e6031.pretty.js:6061`), and the hill carries its colony's
/// faction (`:4501`, `:6920`), so the hill is a legal nearest enemy.
pub fn nearest_enemy(w: &World, i: usize, range: f32) -> Option<usize> {
    nearest_enemy_masked(w, i, range, None)
}

/// The perception scan's `findNearest(..., L)` (`c3e6031.pretty.js:6060-6061`):
/// the nearest enemy within `range`, skipping a candidate that is concealed
/// beyond its radius. A `seesLurkers` searcher reads `unseenBySeers` instead of
/// `unseen`, so a lurker does not hide from it.
pub fn nearest_enemy_seen(w: &World, i: usize, range: f32) -> Option<usize> {
    let seers = sees_lurkers_for(&UNIT_DEFS[w.units[i].def].name);
    nearest_enemy_masked(w, i, range, Some(seers))
}

/// The concealment radius of `j` as `i` reads it (`:3423`): a candidate is
/// skipped when `unseen[j] > 0 && dist^2 > unseen[j]^2`.
fn concealed(w: &World, i: usize, j: usize, seers: bool) -> bool {
    let c = &w.units[j].conceal;
    let m = if seers { c.unseen_by_seers } else { c.unseen };
    if m <= 0.0 {
        return false;
    }
    let dx = w.units[i].pos.x - w.units[j].pos.x;
    let dy = w.units[i].pos.y - w.units[j].pos.y;
    dx * dx + dy * dy > m * m
}

fn nearest_enemy_masked(w: &World, i: usize, range: f32, seers: Option<bool>) -> Option<usize> {
    let skipped = |j: usize| seers.is_some_and(|s| concealed(w, i, j, s));
    if w.grid.is_empty() {
        // The bench and the unit tests drive a world without a grid.
        let mut best = None;
        let mut best_d2 = range * range;
        for (j, v) in w.units.iter().enumerate() {
            if j == i || !v.alive || v.team == w.units[i].team {
                continue;
            }
            let d2 =
                (w.units[i].pos.x - v.pos.x).det_powi(2) + (w.units[i].pos.y - v.pos.y).det_powi(2);
            if d2 < best_d2 && !skipped(j) {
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
                if d2 < best_d2 && !skipped(j) {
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

    /// A hill body: the only prop the port models (`Y.e.AntHill`).
    fn hill(id: u32, team: u8, x: f32) -> Unit {
        super::super::world::mk_unit(
            id,
            team,
            super::super::defs::index_of("AntHill"),
            Vec2 { x, y: 10.0 },
        )
    }

    /// The same world through both paths of the one function: the no-grid
    /// answer first, then the grid answer after [`World::rebuild_grid`].
    fn both_paths(w: &mut World, i: usize, range: f32) -> (Option<usize>, Option<usize>) {
        let no_grid = nearest_enemy(w, i, range);
        w.rebuild_grid();
        (no_grid, nearest_enemy(w, i, range))
    }

    #[test]
    fn nearest() {
        let mut w = World::new(100.0, 100.0, 1);
        w.units.push(unit(0, 0, 10.0));
        w.units.push(unit(1, 1, 20.0));
        assert_eq!(nearest_enemy(&w, 0, 100.0), Some(1));
    }

    #[test]
    fn an_enemy_hill_is_the_same_nearest_enemy_with_and_without_the_grid() {
        let mut w = World::new(200.0, 200.0, 1);
        w.units.push(unit(0, 0, 10.0));
        w.units.push(hill(1, 1, 30.0));
        w.units.push(unit(2, 1, 60.0));
        assert_eq!(both_paths(&mut w, 0, 100.0), (Some(1), Some(1)));
    }

    #[test]
    fn a_hill_of_the_own_team_is_never_an_enemy() {
        let mut w = World::new(200.0, 200.0, 1);
        w.units.push(unit(0, 0, 10.0));
        w.units.push(hill(1, 0, 30.0));
        w.units.push(unit(2, 1, 60.0));
        assert_eq!(both_paths(&mut w, 0, 100.0), (Some(2), Some(2)));
    }

    #[test]
    fn a_farther_hill_does_not_beat_a_nearer_enemy() {
        let mut w = World::new(200.0, 200.0, 1);
        w.units.push(unit(0, 0, 10.0));
        w.units.push(unit(1, 1, 30.0));
        w.units.push(hill(2, 1, 60.0));
        assert_eq!(both_paths(&mut w, 0, 100.0), (Some(1), Some(1)));
    }
}
