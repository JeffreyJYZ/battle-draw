//! Targeting and projectile travel. Damage itself lives in `damage.rs`.

use super::damage;
use super::world::World;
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
            if j == i || !v.alive || v.team == w.units[i].team {
                continue;
            }
            let d2 = (w.units[i].pos.x - v.pos.x).powi(2) + (w.units[i].pos.y - v.pos.y).powi(2);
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
                let d2 = (u.pos.x - v.pos.x).powi(2) + (u.pos.y - v.pos.y).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best = Some(j);
                }
            }
        }
    }
    best
}

/// Move projectiles and resolve the first enemy they touch. A blast projectile
/// (a dropped grenade) detonates on expiry instead of simply vanishing
/// (`c3e6031.pretty.js:3708-3727`).
pub fn projectile_hits(w: &mut World, dt: f32) {
    let mut i = 0;
    while i < w.projectiles.len() {
        if !w.projectiles[i].alive {
            i += 1;
            continue;
        }
        let p = w.projectiles[i];
        let pos = Vec2 {
            x: p.pos.x + p.vel.x * dt,
            y: p.pos.y + p.vel.y * dt,
        };
        w.projectiles[i].pos = pos;
        w.projectiles[i].life -= dt;
        if w.projectiles[i].life <= 0.0 {
            w.projectiles[i].alive = false;
            if p.blast > 0.0 {
                super::specials_apply::grenade_expire(w, pos, p.damage, p.min_falloff);
            }
            i += 1;
            continue;
        }
        // A lobbed blast projectile (a grenade) does not direct-hit: it flies
        // over the field and detonates on expiry (`c3e6031.pretty.js:3708-3727`,
        // the blast fires from the fizzle, not a body contact). A plain
        // projectile resolves the first enemy it touches, skipping an airborne body
        // (`Et`, `11322`).
        let hit = if p.blast > 0.0 {
            None
        } else {
            w.units.iter().position(|u| {
                u.alive && u.team != p.team && !u.airborne() && dist(pos, u.pos) <= u.radius + 4.0
            })
        };
        if let Some(j) = hit {
            let dmg = p.damage;
            damage::apply(w, j, dmg, -1);
            w.sounds.emit(crate::audio::Sfx::Impact, 1.0);
            w.projectiles[i].alive = false;
        }
        i += 1;
    }
    w.projectiles.retain(|p| p.alive);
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
