//! The Ape's chest beat and Horse-mount arm (`c3e6031.pretty.js:17546-17569`,
//! `:17771-17805`), split from the brain chain.

use super::super::{
    BEAT_RADIUS, BEAT_TIME, SUB_BEAT, hold, is_current, move_goal, run_speed, set_state,
};
use super::dist;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn nearest_horse(w: &World, i: usize, reach: f32) -> Option<usize> {
    let p = w.units[i].pos;
    let mut best = None;
    let mut best_d = f32::INFINITY;
    for (k, o) in w.units.iter().enumerate() {
        if crate::sim::defs::UNIT_DEFS[o.def].name != "Horse" || o.hp <= 0.0 || o.burning > 0.0 {
            continue;
        }
        let d = (o.pos.x - p.x).det_hypot(o.pos.y - p.y);
        if d <= reach && d < best_d {
            best_d = d;
            best = Some(k);
        }
    }
    best
}

/// The chest beat (`:17546-17569`): Alert, a 1.2 s pose, the next beat clock,
/// a fear splat and a morale dip on nearby allies.
pub(super) fn beat(w: &mut World, i: usize) {
    w.units[i].sub_state = SUB_BEAT;
    w.units[i].timer = w.time + BEAT_TIME;
    let who = crate::sim::voices::who(&w.units[i]);
    let (x, y) = (w.units[i].pos.x, w.units[i].pos.y);
    w.sounds
        .emit_source(crate::audio::Sfx::ChestBeat, 1.0, x, w.w, who);
    let wait = 7.0 * w.rng.range(0.8, 1.2);
    w.units[i].ape.aim_y = w.time + BEAT_TIME + wait;
    set_state(w, i, state::ALERT);
    let team = w.units[i].team;
    w.records.fear.splat(team, x, y, 0.6, 260.0);
    for k in 0..w.units.len() {
        if k == i || w.units[k].team != team {
            continue;
        }
        if (w.units[k].pos.x - x).det_hypot(w.units[k].pos.y - y) <= BEAT_RADIUS {
            w.units[k].morale = (w.units[k].morale - 0.08).max(0.0);
        }
    }
}

/// Extracted `it` (`:17771-17805`): chase the remembered Horse. The contact
/// arm replaces the Ape with an `ApeCavalry`, a brush this port does not have,
/// so the sub-state simply ends there.
pub(super) fn mount(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    let v = w.units[i].ape.victim;
    let d = dist(w, i, target);
    let valid = is_current(w, v, w.units[i].ape.aim_gen)
        && crate::sim::defs::UNIT_DEFS[w.units[v as usize].def].name == "Horse"
        && w.units[v as usize].burning <= 0.0;
    if (target.is_some() && d < 120.0) || !valid {
        w.units[i].sub_state = 0;
        return false;
    }
    let e = v as usize;
    let dx = w.units[e].pos.x - w.units[i].pos.x;
    let dy = w.units[e].pos.y - w.units[i].pos.y;
    let len = dx.det_hypot(dy).max(0.001);
    if len > w.units[i].radius + w.units[e].radius + 4.0 {
        set_state(w, i, state::ADVANCE);
        let speed = run_speed(w, i);
        let goal = Vec2 {
            x: (dx / len) * speed,
            y: (dy / len) * speed,
        };
        move_goal(w, i, goal, dt);
        return true;
    }
    w.units[i].sub_state = 0;
    hold(w, i, dt);
    true
}
