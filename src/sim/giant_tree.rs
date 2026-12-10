//! The Giant's tree carry: sub-states `7` and `H` (`c3e6031.pretty.js:21572-21609`,
//! `:21924-21973`), and the `role` they leave behind.
//!
//! A tree is a terrain prop in this port ([`TerrainKind::Tree`]), where the
//! bundle keeps it a unit: its grid query over the `Props` layer becomes a scan
//! of `w.terrains`, its `u.hp[e] <= 0` a live `hp`, and its `u.free(e)` the
//! removal of the entry. `role` is the club the Giant then carries: 1 a green
//! tree, 2 a charred one (`:21957`). This port's terrain has no `singed` flag,
//! so only 1 is reachable.
//!
//! The search rides the brain's own cadence: every 30 ticks, a per-unit hash
//! under 0.175, and only with no target inside 140 px (`:21572-21577`). The
//! nearest live tree within `radius + C` is taken, the Giant walks at it until
//! the gap is 6 px, hoists for `F = 0.8 s`, then uproots it: four Dust puffs,
//! `role` set, the tree gone from the terrain list.

use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::step_move;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::World;
use crate::types::Vec2;

use super::{PHASE_HOIST, PHASE_NONE, PHASE_TREE};

/// Extracted `C = 110` (`:21346`): the tree search reach past both radii.
pub const TREE_QUERY: f32 = 110.0;
/// Extracted `:21940`: close enough to hoist once the gap is this small.
pub const TREE_GRAB: f32 = 6.0;
/// Extracted `F = 0.8` (`:21347`): how long the hoist takes.
pub const HOIST_TIME: f32 = 0.8;
/// Extracted `:21574`: the search cadence and its hash gate.
pub const SCAN_PERIOD: u64 = 30;
pub const SCAN_CHANCE: f32 = 0.175;
/// Extracted `:21576`: no tree hunting with a target this close, and
/// `:21928`: the hoist is dropped once a target is inside 70.
pub const BUSY_RANGE: f32 = 140.0;
pub const HOLD_RANGE: f32 = 70.0;
/// Extracted `:21959-21966`: four Dust puffs of size 0.9 at the tree.
pub const UPROOT_PUFF: f32 = 0.9;
pub const UPROOT_PUFFS: usize = 4;

/// Extracted hash `f(i, tick)` (`:10800-10805`): `Math.imul` is a wrapping
/// 32-bit multiply, so the port uses `wrapping_mul` on `u32`.
pub fn hash01(i: usize, tick: u64) -> f32 {
    let mut e = (i as u32).wrapping_add(1).wrapping_mul(374_761_393)
        ^ (tick as u32).wrapping_mul(668_265_263);
    e = (e ^ (e >> 13)).wrapping_mul(1_274_126_177);
    e ^= e >> 16;
    e as f32 / 4_294_967_296.0
}

/// The brain's tree-search gate (`:21572-21601`). Starts a hoist when it fires.
pub fn search(w: &mut World, i: usize, target: Option<usize>) -> bool {
    let u = &w.units[i];
    if u.giant.role != 0 || u.state == crate::sim::state::FLEE {
        return false;
    }
    if !(w.tick + i as u64).is_multiple_of(SCAN_PERIOD) || hash01(i, w.tick) >= SCAN_CHANCE {
        return false;
    }
    if let Some(t) = target {
        let p = w.units[t].pos;
        if (p.x - u.pos.x).det_hypot(p.y - u.pos.y) <= BUSY_RANGE {
            return false;
        }
    }
    let (gx, gy, gr) = (u.pos.x, u.pos.y, u.radius);
    let mut best = None;
    let mut best_d = f32::INFINITY;
    for (ti, t) in w.terrains.iter().enumerate() {
        if t.kind != TerrainKind::Tree || t.hp <= 0.0 {
            continue;
        }
        let d = (t.pos.x - gx).det_hypot(t.pos.y - gy);
        if d < best_d && d - gr - t.radius <= TREE_QUERY {
            best = Some(ti);
            best_d = d;
        }
    }
    let Some(ti) = best else {
        return false;
    };
    let g = &mut w.units[i].giant;
    g.phase = PHASE_TREE;
    g.held = Some(ti);
    g.aim = w.terrains[ti].pos;
    true
}

/// One tick of sub-state `7` or `H` (`$`, `:21924-21973`). Returns true while
/// the carry owns the body; a lost tree puts it back to the ordinary brain.
pub fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    let Some(ti) = w.units[i].giant.held else {
        w.units[i].giant.phase = PHASE_NONE;
        return false;
    };
    let (gx, gy, gr, phase, aim, alive, hp) = {
        let u = &w.units[i];
        (
            u.pos.x,
            u.pos.y,
            u.radius,
            u.giant.phase,
            u.giant.aim,
            u.alive,
            u.hp,
        )
    };
    let tree = w
        .terrains
        .get(ti)
        .filter(|t| {
            t.kind == TerrainKind::Tree
                && t.hp > 0.0
                && (t.pos.x - aim.x).abs() < 1e-3
                && (t.pos.y - aim.y).abs() < 1e-3
        })
        .map(|t| (t.pos, t.radius));
    let busy = target.is_some_and(|t| {
        let p = w.units[t].pos;
        (p.x - gx).det_hypot(p.y - gy) < HOLD_RANGE
    });
    let Some((tp, tr)) = tree else {
        drop_carry(w, i);
        return false;
    };
    if busy || !alive || hp <= 0.0 {
        drop_carry(w, i);
        return false;
    }
    let dx = tp.x - gx;
    let dy = tp.y - gy;
    let d = dx.det_hypot(dy).max(0.001);
    w.units[i].facing = dy.det_atan2(dx);
    if phase == PHASE_TREE {
        if d - gr - tr > TREE_GRAB {
            let speed = crate::sim::defs::UNIT_DEFS[w.units[i].def]
                .walk_speed
                .unwrap_or(60.0);
            motion::apply(
                w,
                i,
                Vec2 {
                    x: dx / d * speed,
                    y: dy / d * speed,
                },
                dt,
            );
            step_move::integrate(w, i, dt);
            return true;
        }
        w.units[i].giant.phase = PHASE_HOIST;
        w.units[i].giant.timer = w.time + HOIST_TIME;
    }
    if w.time < w.units[i].giant.timer {
        step_move::brake(w, i, dt);
        step_move::integrate(w, i, dt);
        return true;
    }
    uproot(w, i, ti, dt);
    true
}

/// The end of the hoist (`:21956-21971`): `role` from the tree's fire state,
/// four Dust puffs, then `u.free(e)`.
fn uproot(w: &mut World, i: usize, ti: usize, dt: f32) {
    let tp = w.terrains[ti].pos;
    // `:21957`: `role = singed !== 1 || burning ? 1 : 2`, and a burning tree
    // kindles the Giant. Terrain carries neither flag in this port.
    for _ in 0..UPROOT_PUFFS {
        let x = tp.x + 8.0 * w.rng.signed();
        let y = tp.y + 4.0 * w.rng.signed();
        let angle = w.rng.next_f32() * std::f32::consts::TAU;
        w.dust
            .add(x, y, angle, UPROOT_PUFF, crate::sim::dust::DustKind::Dust);
    }
    w.terrains.remove(ti);
    let g = &mut w.units[i].giant;
    g.role = 1;
    g.phase = PHASE_NONE;
    g.held = None;
    step_move::brake(w, i, dt);
    step_move::integrate(w, i, dt);
}

/// `subState = 0` on a lost tree: the bundle does not clear the uprooted club,
/// only the hoist that had not finished.
fn drop_carry(w: &mut World, i: usize) {
    w.units[i].giant.phase = PHASE_NONE;
    w.units[i].giant.held = None;
}
