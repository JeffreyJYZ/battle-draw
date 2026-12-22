//! Flocking: separation, alignment, cohesion and the neighbour query.
//!
//! The extracted steer (`c3e6031.pretty.js:16713-16945`), split from `ai.rs` so
//! the sight/standoff/reaction helpers stay readable.

use std::sync::LazyLock;

use super::defs::UNIT_DEFS;
use super::world::{UnitKind, World};
use crate::sim::state;
use crate::types::Vec2;

/// Extracted separation clamp (`c3e6031.pretty.js:16929-16931`): the summed
/// separation vector is capped at `1.5` before it is weighted.
pub const SEPARATION_CAP: f32 = 1.5;

/// Bundle divisor for alignment and cohesion when `idleSpread` is absent
/// (`:16935`, `:16938`, `:16940`).
pub const DEFAULT_SPREAD: f32 = 1.0;

/// The bundle's grid query radius `r.k = 44` (`:16767`, module 380's `k` at
/// `:10870-10873`). Same-cohort neighbours inside it feed alignment and
/// cohesion even when they are too far to push apart.
pub const FLOCK_QUERY_RADIUS: f32 = 44.0;

/// The neighbour's `z > X` cut (`c3:16710`, applied at `:16834`).
const NEIGHBOUR_Z_MAX: f32 = 6.0;

/// Widest brush radius, so the grid query covers every legal separation reach
/// `personalSpace * (ownRadius + neighbourRadius)` (`:16863-16865`).
static MAX_RADIUS: LazyLock<f32> =
    LazyLock::new(|| UNIT_DEFS.iter().map(|d| d.radius).fold(0.0, f32::max));

/// The extracted flock steer, added on top of the goal velocity a state
/// produced. Separation feels every neighbour the shared filters admit; only
/// alignment and cohesion are gated on the same type/cohort
/// (`c3e6031.pretty.js:16836-16842`). Weights come from the unit's own block
/// indexed by its state.
///
/// The bundle resolves neighbours through the spatial grid
/// (`t.grid.queryRadius(u, x, y, r, ...)`, `c3e6031.pretty.js:16795`), which is
/// what keeps 5000 units affordable; this does the same through [`World::grid`].
pub fn steer(w: &mut World, i: usize, goal: Vec2) -> Vec2 {
    let def = &UNIT_DEFS[w.units[i].def];
    let f = def.flock();
    let state = w.units[i].state;
    let weight = f.weight(state);
    if weight <= 0.0 && f.separation <= 0.0 {
        return goal;
    }
    let me = w.units[i].pos;
    let my_radius = w.units[i].radius;
    let my_colony = w.units[i].colony;
    // Bundle early-out (`:16780-16784`): a rising, leaping or climbing body
    // contributes no push at all.
    if w.units[i].z > 0.0
        || w.units[i].vz > 0.0
        || w.units[i].slime.leaping
        || w.units[i].stance.climb > 0.0
    {
        return goal;
    }
    let cohort = w.units[i].cohort;
    let reach = (f.personal_space * (my_radius + *MAX_RADIUS)).max(FLOCK_QUERY_RADIUS);

    let mut sep = Vec2 { x: 0.0, y: 0.0 };
    let mut align = Vec2 { x: 0.0, y: 0.0 };
    let mut coal = Vec2 { x: 0.0, y: 0.0 };
    let mut n = 0.0f32;
    let q2 = FLOCK_QUERY_RADIUS * FLOCK_QUERY_RADIUS;

    for k in neighbours(w, i, reach) {
        if k == i || !w.units[k].alive {
            continue;
        }
        let nb = &w.units[k];
        if nb.z > NEIGHBOUR_Z_MAX || nb.slime.leaping || nb.stance.climb > 0.0 {
            continue;
        }
        let dx = me.x - nb.pos.x;
        let dy = me.y - nb.pos.y;
        let d2 = dx * dx + dy * dy;
        // Same-cohort neighbours feed alignment and cohesion *before* the
        // personal-space reach is tested (`:16836-16842` before `:16863`).
        if d2 <= q2 && cohort >= 0 && nb.cohort == cohort {
            align.x += nb.vel.x;
            align.y += nb.vel.y;
            coal.x += nb.pos.x;
            coal.y += nb.pos.y;
            n += 1.0;
        }
        // The bundle also skips a different-faction neighbour when one body is
        // underfoot and the radius ratio exceeds `T = 6` (`:16843-16847`), and
        // a low-lying body against an ordinary one except props (`:16849-16854`).
        // Neither flag is carried on this port's definitions; only the colony
        // and hill test (`:16855-16862`) has a counterpart here. The bundle's
        // indoors test `nt(mt,u,i)` has no state in this port either.
        if my_colony != 0
            && nb.colony == my_colony
            && (w.units[i].kind == UnitKind::AntHill || nb.kind == UnitKind::AntHill)
        {
            continue;
        }
        // Separation reach is personal space times *both* radii (`:16863`),
        // not the weight and not a multiple of the own radius alone.
        let pair = my_radius + nb.radius;
        let sep_reach = pair * f.personal_space;
        if d2 >= sep_reach * sep_reach {
            continue;
        }
        let d = d2.sqrt().max(0.001);
        let s = 1.0 - d / sep_reach;
        sep.x += dx / d * s;
        sep.y += dy / d * s;
    }

    // `qt += Nt*c.separation` runs before the alignment read (`:16929-16932`),
    // so the alignment baseline is the post-separation goal, not the entry.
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
        let spread = if state == state::IDLE {
            f.idle_spread.unwrap_or(DEFAULT_SPREAD)
        } else {
            DEFAULT_SPREAD
        };
        let div = spread * spread;
        let a = f.alignment * weight / div;
        out.x += (align.x / n - out.x) * a;
        out.y += (align.y / n - out.y) * a;
        let c = f.cohesion * weight / div;
        out.x += (coal.x / n - me.x) * c;
        out.y += (coal.y / n - me.y) * c;
    }
    // Formation force (`c3e6031:16943-16963`), only while no forced goal owns
    // the body (`0 === u.pathing[i]`).
    if !w.units[i].pathing {
        let fd = super::formation::formation_delta(w, i, me, cohort, state, f);
        out.x += fd.x;
        out.y += fd.y;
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
