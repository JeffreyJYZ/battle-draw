//! Flocking: separation, alignment, cohesion and the neighbour query.
//!
//! The extracted steer (`c3e6031.pretty.js:16880-16941`), split from `ai.rs` so
//! the sight/standoff/reaction helpers stay readable.

use super::defs::UNIT_DEFS;
use super::world::World;
use crate::types::Vec2;

/// Extracted separation clamp (`c3e6031.pretty.js:16948-16950`): the summed
/// separation vector is capped at `1.5` before it is weighted.
pub const SEPARATION_CAP: f32 = 1.5;

/// Extracted alignment and cohesion are divided by `idleSpread²`
/// (`:16904-16909`). An idle unit uses its own `idleSpread`, others 1.
pub const DEFAULT_SPREAD: f32 = 1.0;

/// The extracted flock steer, added on top of the goal velocity a state
/// produced. Only neighbours of the same **type** and cohort feed it, and the
/// weights come from the unit's own block indexed by its state.
///
/// The bundle resolves neighbours through the spatial grid
/// (`t.grid.queryRadius(u, x, y, r, ...)`, `c3e6031.pretty.js:16795`), which is
/// what keeps 5000 units affordable; this does the same through [`World::grid`].
pub fn steer(w: &mut World, i: usize, goal: Vec2) -> Vec2 {
    let def = &UNIT_DEFS[w.units[i].def];
    let f = def.flock();
    let weight = f.weight(w.units[i].state);
    if weight <= 0.0 && f.separation <= 0.0 {
        return goal;
    }
    let own_type = w.units[i].def;
    let cohort = w.units[i].cohort;
    let me = w.units[i].pos;
    let my_radius = w.units[i].radius;
    // The widest reach that can matter: the separation distance, or a body
    // diameter for personal space, whichever is larger.
    let reach = f
        .separation
        .max(f.personal_space * my_radius * 2.0)
        .max(my_radius * 2.0);

    let mut sep = Vec2 { x: 0.0, y: 0.0 };
    let mut align = Vec2 { x: 0.0, y: 0.0 };
    let mut coal = Vec2 { x: 0.0, y: 0.0 };
    let mut n = 0.0f32;

    for k in neighbours(w, i, reach) {
        if k == i || !w.units[k].alive {
            continue;
        }
        // The bundle filters on `u.type[r] !== u.type[i]` and, when grouped,
        // `u.group[r] !== g` (`c3e6031.pretty.js:16800-16804`).
        if w.units[k].def != own_type {
            continue;
        }
        if cohort >= 0 && w.units[k].cohort != cohort {
            continue;
        }
        let dx = me.x - w.units[k].pos.x;
        let dy = me.y - w.units[k].pos.y;
        let d = (dx * dx + dy * dy).sqrt().max(0.001);
        if d > reach {
            continue;
        }
        // Separation is `dir * (1 - d / reach)` (`:16828-16831`).
        let s = 1.0 - d / reach;
        sep.x += dx / d * s;
        sep.y += dy / d * s;
        align.x += w.units[k].vel.x;
        align.y += w.units[k].vel.y;
        coal.x += w.units[k].pos.x;
        coal.y += w.units[k].pos.y;
        n += 1.0;
    }

    // Separation is clamped, then added weighted by `separation` (`:16945-16951`).
    let sl = (sep.x * sep.x + sep.y * sep.y).sqrt();
    if sl > SEPARATION_CAP {
        sep.x *= SEPARATION_CAP / sl;
        sep.y *= SEPARATION_CAP / sl;
    }
    let mut out = Vec2 {
        x: goal.x + sep.x * f.separation,
        y: goal.y + sep.y * f.separation,
    };
    if weight > 0.0 && n > 0.0 {
        let spread = DEFAULT_SPREAD;
        let a = f.alignment * weight / (spread * spread);
        out.x += (align.x / n - goal.x) * a;
        out.y += (align.y / n - goal.y) * a;
        let c = f.cohesion * weight / (spread * spread);
        out.x += (coal.x / n - me.x) * c;
        out.y += (coal.y / n - me.y) * c;
    }
    out
}

/// Live unit indices within `reach` of unit `i`, from the spatial grid when it
/// is built and by a full scan otherwise (the bench and the unit tests drive a
/// world without a grid). Mirrors the bundle's `grid.queryRadius`
/// (`c3e6031.pretty.js:16795`).
fn neighbours(w: &World, i: usize, reach: f32) -> Vec<usize> {
    let mut out = Vec::new();
    if w.grid.is_empty() || w.grid_cell <= 0.0 {
        for k in 0..w.units.len() {
            if w.units[k].alive {
                out.push(k);
            }
        }
        return out;
    }
    let p = w.units[i].pos;
    let cols = (w.w / w.grid_cell).ceil() as usize + 1;
    let rows = (w.h / w.grid_cell).ceil() as usize + 1;
    let c0 = ((p.x - reach) / w.grid_cell).floor().max(0.0) as usize;
    let c1 = ((p.x + reach) / w.grid_cell)
        .ceil()
        .min(cols as f32 - 1.0)
        .max(0.0) as usize;
    let r0 = ((p.y - reach) / w.grid_cell).floor().max(0.0) as usize;
    let r1 = ((p.y + reach) / w.grid_cell)
        .ceil()
        .min(rows as f32 - 1.0)
        .max(0.0) as usize;
    for cy in r0..=r1 {
        for cx in c0..=c1 {
            let idx = cy * cols + cx;
            if let Some(cell) = w.grid.get(idx) {
                out.extend_from_slice(cell);
            }
        }
    }
    out
}
