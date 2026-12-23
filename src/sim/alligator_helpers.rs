//! Shared reads and writes for the Alligator's brain, hooks and carry
//! (`c3e6031.pretty.js:2219-2367`).

use super::{HP_MIN, JAWS_LOCK, RECRUIT_RANGE2};
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn is_gator(w: &World, i: usize) -> bool {
    UNIT_DEFS[w.units[i].def].name == "Alligator"
}

pub(super) fn walk(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0)
}

pub(super) fn run_speed(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0)
}

/// Extracted `d.b` (`:11550-11552`): write the state, reset `stateTime` only on
/// a change, never touch the timer.
pub(super) fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

/// Extracted `r.u` (`:10920-10922`): set the target slot and its generation.
pub(super) fn set_target(w: &mut World, i: usize, e: usize) {
    w.units[i].target = Some(e);
    w.units[i].conceal.target_gen = w.units[e].generation;
}

/// Extracted `r.z` (`:10909-10918`): the target slot, valid only while the body
/// is alive, above zero HP and the same generation; an invalid slot is cleared.
pub(super) fn take_target(w: &mut World, i: usize) -> Option<usize> {
    let n = w.units[i].target?;
    let ok = w
        .units
        .get(n)
        .is_some_and(|t| t.alive && t.hp > 0.0 && t.generation == w.units[i].conceal.target_gen);
    if ok {
        Some(n)
    } else {
        w.units[i].target = None;
        None
    }
}

/// Extracted `M` (`:2344-2350`): face `e` as the victim, remembering its
/// generation, and hold the jaws lock for `dur`.
pub(super) fn mark_victim(w: &mut World, i: usize, e: usize, dur: f32) {
    set_target(w, i, e);
    let (generation, now) = (w.units[e].generation, w.time);
    let a = &mut w.units[i].alligator;
    a.last_victim = e as i32;
    a.aim_gen = generation;
    w.units[i].sub_state = JAWS_LOCK;
    w.units[i].timer = now + dur;
}

/// Extracted `E` (`:2352-2359`): every same-faction Alligator within 300 px
/// that is idle, healthy and hostile to `e` is put on the same victim.
pub(super) fn recruit(w: &mut World, i: usize, e: usize, dur: f32) {
    let n = w.units.len();
    let (xi, yi) = (w.units[i].pos.x, w.units[i].pos.y);
    let team = w.units[i].team;
    let mut picked = Vec::new();
    for o in 0..n {
        if o == i || !w.units[o].alive || !is_gator(w, o) {
            continue;
        }
        if w.units[o].team != team || w.units[o].team == w.units[e].team {
            continue;
        }
        let u = &w.units[o];
        if u.sub_state != 0 || u.hp < HP_MIN * u.max_hp {
            continue;
        }
        let dx = u.pos.x - xi;
        let dy = u.pos.y - yi;
        if dx * dx + dy * dy > RECRUIT_RANGE2 {
            continue;
        }
        picked.push(o);
    }
    for o in picked {
        mark_victim(w, o, e, dur);
    }
}

/// Extracted `O(t,i,e)` (`:2362-2365`): the nearest wet cell within `reach`,
/// only when the field has water at all.
pub(super) fn wet_within(w: &World, i: usize, reach: f32) -> Option<Vec2> {
    if w.water.cells() == 0 {
        return None;
    }
    step_move::nearest_wet(w, w.units[i].pos, reach)
}

/// Extracted `inward` (`:12198-12215`): the highest-shore cell centre in the
/// 5x5 window around `p`, or `None` when no neighbour beats its own cell.
pub(super) fn inward(w: &World, p: Vec2) -> Option<Vec2> {
    const TILE: f32 = crate::sim::terrain_cells::TILE;
    let g = w.water.grid();
    let c = (p.x / TILE).floor() as i32;
    let r = (p.y / TILE).floor() as i32;
    let mut best = w.water.shore_at(p);
    let mut out = None;
    for dy in -2..=2 {
        for dx in -2..=2 {
            let (h, d) = (c + dx, r + dy);
            if h < g.x0 || d < g.y0 || h >= g.x0 + g.cols as i32 || d >= g.y0 + g.rows as i32 {
                continue;
            }
            let centre = Vec2 {
                x: (h as f32 + 0.5) * TILE,
                y: (d as f32 + 0.5) * TILE,
            };
            let s = w.water.shore_at(centre);
            if s > best {
                best = s;
                out = Some(centre);
            }
        }
    }
    out
}

/// The steering every brain goal goes through: flock, then motion, then the
/// position step (`yt.c` after the brain).
pub(super) fn move_goal(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    let goal = super::super::ai::steer(w, i, goal);
    super::super::motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}

/// Extracted `t.sounds.emit(Charge, x, y, 1, type)` (`:2183`, `:2317`).
pub(super) fn charge_sound(w: &mut World, i: usize) {
    let (x, width, who) = (
        w.units[i].pos.x,
        w.w,
        super::super::voices::who(&w.units[i]),
    );
    w.sounds
        .emit_source(crate::audio::Sfx::Charge, 1.0, x, width, who);
}

/// Extracted `untossable: !0` declarations (`:1442` Dragon, `:2103` Alligator).
pub(crate) fn untossable(name: &str) -> bool {
    matches!(name, "Alligator" | "Dragon")
}

/// Extracted `u.face[i] = Math.atan2(n, e)` (`:2257`), written to this port's
/// one drawn angle.
pub(super) fn face(w: &mut World, i: usize, dx: f32, dy: f32) {
    w.units[i].facing = dy.det_atan2(dx);
}
