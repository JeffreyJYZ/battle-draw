//! Barrel and mine blasts: the extracted props that explode on contact.
//!
//! Split from `terrain_hazards.rs` so the continuous passes (solids, fluids) and
//! the discrete explosions stay separate.

use super::damage;
use super::specials;
use super::specials_apply;
use super::terrain::{MINE_RADIUS, TerrainKind};
use super::world::World;
use crate::sim::fmath::Det;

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
            let trigger = w
                .units
                .iter()
                .any(|u| u.alive && !u.airborne() && w.terrains[ti].contains_inflated(u.pos, 8.0));
            let chain = exploded.iter().any(|&ei| {
                let a = w.terrains[ei].pos;
                (c.x - a.x).det_powi(2) + (c.y - a.y).det_powi(2)
                    <= specials::BARREL_BLAST_RADIUS * specials::BARREL_BLAST_RADIUS
            });
            if trigger || chain {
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
        // Bundle mine guard is `hp <= 0 || reach < dist || z[n] > 0`
        // (`c3e6031.pretty.js:1679`): only height excludes a body, so a unit
        // at z = 0 with vz > 0 (the first tick of a hop) still triggers.
        if !w
            .units
            .iter()
            .any(|u| u.alive && u.z <= 0.0 && tr.contains_inflated(u.pos, MINE_RADIUS))
        {
            continue;
        }
        to_remove.push(ti);
    }
    for &ti in &to_remove {
        for k in 0..w.units.len() {
            if w.units[k].alive && w.terrains[ti].contains_inflated(w.units[k].pos, MINE_RADIUS) {
                damage::apply_cause(
                    w,
                    k,
                    super::terrain::MINE_DAMAGE,
                    -1,
                    super::kill_log::CAUSE_BLAST,
                );
            }
        }
    }
    for &ti in to_remove.iter().rev() {
        w.terrains.remove(ti);
    }
}

pub fn apply_barrel_shot(w: &mut World, seed: usize) {
    if seed >= w.terrains.len() || w.terrains[seed].kind != TerrainKind::Barrel {
        return;
    }
    const R: f32 = specials::BARREL_BLAST_RADIUS;
    let mut exploded: Vec<usize> = vec![seed];
    specials_apply::barrel_death(w, w.terrains[seed].pos);
    let mut changed = true;
    while changed {
        changed = false;
        for ti in 0..w.terrains.len() {
            if w.terrains[ti].kind != TerrainKind::Barrel || exploded.contains(&ti) {
                continue;
            }
            let c = w.terrains[ti].pos;
            let chain = exploded.iter().any(|&ei| {
                let a = w.terrains[ei].pos;
                (c.x - a.x).det_powi(2) + (c.y - a.y).det_powi(2) <= R * R
            });
            if chain {
                exploded.push(ti);
                specials_apply::barrel_death(w, c);
                changed = true;
            }
        }
    }
    let mut idxs = exploded;
    idxs.sort();
    idxs.reverse();
    for &ti in &idxs {
        if ti < w.terrains.len() {
            w.terrains.remove(ti);
        }
    }
}
