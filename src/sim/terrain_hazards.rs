//! Solids, fluids and hazard blasts. Split from terrain.rs to stay small.

use super::damage;
use super::specials;
use super::specials_apply;
use super::terrain::{ICE_FRICTION, MINE_DAMAGE, MINE_RADIUS, TerrainKind, WATER_PACE, blocks};
use super::world::World;
use crate::types::Vec2;

pub fn apply_solids(w: &mut World) {
    for i in 0..w.units.len() {
        if !w.units[i].alive {
            continue;
        }
        for tr in &w.terrains {
            if !blocks(tr.kind) {
                continue;
            }
            let dx = w.units[i].pos.x - tr.pos.x;
            let dy = w.units[i].pos.y - tr.pos.y;
            let d = (dx * dx + dy * dy).sqrt();
            let min_d = tr.radius + w.units[i].radius;
            if d < min_d && d > 1e-6 {
                let push = (min_d - d) + 0.5;
                w.units[i].pos.x += dx / d * push;
                w.units[i].pos.y += dy / d * push;
            }
        }
    }
}

fn in_circle(p: Vec2, c: Vec2, r: f32) -> bool {
    (p.x - c.x).powi(2) + (p.y - c.y).powi(2) <= r * r
}

pub fn apply_fluids(w: &mut World) {
    for i in 0..w.units.len() {
        if !w.units[i].alive {
            continue;
        }
        let p = w.units[i].pos;
        let mut on_water = false;
        let mut on_ice = false;
        let mut on_banana = false;
        let br = w.units[i].radius;
        for tr in &w.terrains {
            match tr.kind {
                TerrainKind::Water if in_circle(p, tr.pos, tr.radius) => on_water = true,
                TerrainKind::Ice if in_circle(p, tr.pos, tr.radius) => on_ice = true,
                TerrainKind::Banana if in_circle(p, tr.pos, tr.radius + br) => on_banana = true,
                _ => {}
            }
        }
        if on_water {
            w.units[i].water_pace = WATER_PACE;
        } else {
            w.units[i].water_pace = 1.0;
        }
        if on_ice {
            // Slippery: less of the velocity is bled each tick.
            w.units[i].vel.x *= ICE_FRICTION;
            w.units[i].vel.y *= ICE_FRICTION;
        }
        if on_banana {
            // The extracted peel kick stuns 0.9 and reverses motion.
            specials_apply::peel_slip(&mut w.units[i]);
        }
    }
}

pub fn apply_barrels(w: &mut World) {
    let mut exploded: Vec<usize> = Vec::new();
    let mut changed = true;
    while changed {
        changed = false;
        for ti in 0..w.terrains.len() {
            if w.terrains[ti].kind != TerrainKind::Barrel || exploded.contains(&ti) {
                continue;
            }
            let c = w.terrains[ti].pos;
            let mut trigger = w
                .units
                .iter()
                .any(|u| u.alive && in_circle(u.pos, c, w.terrains[ti].radius + 8.0));
            if !trigger {
                // Chained: a barrel inside another's blast goes up too.
                trigger = exploded
                    .iter()
                    .any(|&ei| in_circle(c, w.terrains[ei].pos, specials::BARREL_BLAST_RADIUS));
            }
            if trigger {
                exploded.push(ti);
                // The extracted barrel blast: radius 70, damage 110, with the
                // 0.2 falloff floor (`c3e6031.pretty.js:11137`, `18086-18095`).
                specials_apply::barrel_death(w, c);
                changed = true;
            }
        }
    }
    let mut idxs = exploded;
    idxs.sort();
    idxs.reverse();
    for &ti in &idxs {
        w.terrains.remove(ti);
    }
}

pub fn apply_mines(w: &mut World) {
    let mut to_remove: Vec<usize> = Vec::new();
    for (ti, tr) in w.terrains.iter().enumerate() {
        if tr.kind != TerrainKind::Mines {
            continue;
        }
        let c = tr.pos;
        if !w
            .units
            .iter()
            .any(|u| u.alive && in_circle(u.pos, c, MINE_RADIUS))
        {
            continue;
        }
        to_remove.push(ti);
    }
    for &ti in &to_remove {
        let c = w.terrains[ti].pos;
        for k in 0..w.units.len() {
            if w.units[k].alive && in_circle(w.units[k].pos, c, MINE_RADIUS) {
                damage::apply(w, k, MINE_DAMAGE, -1);
            }
        }
    }
    for &ti in to_remove.iter().rev() {
        w.terrains.remove(ti);
    }
}

/// All terrain effects in one pass.
pub fn apply(w: &mut World) {
    apply_solids(w);
    apply_fluids(w);
    apply_barrels(w);
    apply_mines(w);
}
