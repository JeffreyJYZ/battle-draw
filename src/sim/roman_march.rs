//! Extracted Roman drilled-cohort marching (`c3e6031.pretty.js:5679-5710`) and
//! the stride phase it forces (`:23934-23944`).
//!
//! `marching` is the cohort wheel's own state (`formation_wheel`), set when the
//! cohort has an object, is out of contact, is aligned on it and is more than
//! 24 px away. The bundle's drilled brain reads it after the close-contact
//! Engage and Charge branches: a non-marching cohort stands `Idle` (or
//! `Advance` while a member is engaged), while a marching one walks along its
//! front, or toward the wheel's object when a wall or a mine lies between.
//!
//! The heard-march beds are ported: [`super::voices::March`] counts the marching
//! Roman bodies and `src/audio` holds the `amb-march`/`amb-march-crowd` loops
//! (`docs/reports/2026-12-23-heard-march.md`); [`super::step_sound`] drops a
//! marching Roman's footstep while the march is heard. The stamp size-bob is
//! ported: [`track_stamp`] keeps the animation system's per-cohort `marching`
//! copy and stamps the clock a march stops at, and [`stamp_dip_at`] publishes
//! the 0.22 s bob the renderer shrinks by.

use super::defs::UNIT_DEFS;
use super::fmath::Det;
use super::state;
use super::terrain::TerrainKind;
use super::world::{Cohort, World};
use crate::types::Vec2;

/// Extracted `r.a` (`c3e6031.pretty.js:14405`, module 526's `h`): the margin a
/// mine's blocking test adds to the body radius.
pub const MINE_REACH: f32 = 32.908;

/// The drilled formation branch (`:5679-5710`). Returns true when it owns the
/// body, so the caller skips the generic per-state movement.
///
/// Preserved before it: stun (the caller returns), Flee (`:5610`), close
/// contact Engage (`:5632-5660`) and the Charge branch (`:5663-5678`).
pub fn drilled(w: &mut World, i: usize, next: u8, dt: f32) -> bool {
    if !UNIT_DEFS[w.units[i].def].drilled {
        return false;
    }
    let cohort = w.units[i].cohort;
    if cohort < 0 {
        return false;
    }
    let g = cohort as usize;
    let Some(c) = w.cohorts.get(g) else {
        return false;
    };
    if c.charging
        || next == state::FLEE
        || next == state::ENGAGE
        || next == state::CHARGE
        || w.units[i].state == state::FLEE
        || w.units[i].dodge_time > 0.0
    {
        return false;
    }
    let (front, marching, in_contact) = (c.front, c.marching, c.in_contact);
    let obj = Vec2 {
        x: c.obj_x,
        y: c.obj_y,
    };
    // `u.pathing[i] = 0` runs before the brain (`:6182`), and this branch sets
    // no nav route, so nothing forces the body here.
    w.units[i].pathing = false;
    w.units[i].facing = front;
    if !marching {
        let s = if in_contact {
            state::ADVANCE
        } else {
            state::IDLE
        };
        set_state(w, i, s);
        super::step_move::brake(w, i, dt);
        super::step_move::integrate(w, i, dt);
        return true;
    }
    set_state(w, i, state::ADVANCE);
    let p = w.units[i].pos;
    let walk = UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0);
    let wall = w.terrains.iter().any(|t| t.kind == TerrainKind::Wall);
    let blocked = (wall && !super::giant_attack::line_clear(w, p, obj))
        || mine_blocks(w, p, obj, w.units[i].radius + MINE_REACH);
    let want = if blocked {
        super::step_move::toward(w, i, obj, 1.0, walk)
    } else {
        Vec2 {
            x: front.det_cos() * walk,
            y: front.det_sin() * walk,
        }
    };
    let goal = super::ai::steer(w, i, want);
    super::motion::apply(w, i, goal, dt);
    super::step_move::integrate(w, i, dt);
    true
}

/// The bundle's `marching[g]` gate on the stride phase (`:23934-23940`): the
/// clock the forced phase reads, or `None` for the normal distance-driven walk.
///
/// The bundle also requires the brush's gait `inStep` flag (`:5592`). Only the
/// Roman declares it, and only the Roman declares `drilled` (`:5547`), so the
/// port's `drilled` trait is an exact stand-in for `inStep` on every reachable
/// brush, not an approximation; the port carries no gait table.
pub fn stride_clock(w: &World, i: usize) -> Option<f32> {
    if !UNIT_DEFS[w.units[i].def].drilled {
        return None;
    }
    let g = w.units[i].cohort;
    if g < 0 {
        return None;
    }
    w.cohorts
        .get(g as usize)
        .filter(|c| c.marching)
        .map(|_| w.time)
}

/// The stamp's bob window in seconds, `0.22` (`c3e6031.pretty.js:24174`).
pub const STAMP_WINDOW: f32 = 0.22;
/// The size a stamp takes off at its deepest, `0.07` (`:24174`).
pub const STAMP_DIP: f32 = 0.07;

/// The size a stopped march takes off, the bundle's
/// `gt -= 0.07 * sin(PI * t / 0.22)` while `0 <= t < 0.22` (`:24172-24175`),
/// `t` being seconds since the cohort's `stampAt`. Zero outside the window,
/// including before the stamp.
pub fn stamp_dip(t: f32) -> f32 {
    if (0.0..STAMP_WINDOW).contains(&t) {
        STAMP_DIP * (std::f32::consts::PI * t / STAMP_WINDOW).sin()
    } else {
        0.0
    }
}

/// Advance the animation system's per-cohort copy (`:23836-23846`): the latch
/// is `alive && drilled && marching`, and the tick it falls while the cohort is
/// not charging stamps the clock the size bob counts from.
pub fn track_stamp(c: &mut Cohort, alive: bool, drilled: bool, now: f32) {
    let live = alive && drilled && c.marching;
    if c.march_live && !live && !c.charging {
        c.march_stamp = Some(now);
    }
    c.march_live = live;
}

/// The stamp size bob for one unit (`:24172-24175`): the bundle gates it on the
/// brush's gait `inStep` and a cohort (`g >= 0`), and `drilled` is `inStep`'s
/// exact stand-in (see [`stride_clock`]). Zero for anyone else or before a stamp.
pub fn stamp_dip_at(w: &World, i: usize) -> f32 {
    let u = &w.units[i];
    if !UNIT_DEFS[u.def].drilled || u.cohort < 0 {
        return 0.0;
    }
    match w.cohorts.get(u.cohort as usize).and_then(|c| c.march_stamp) {
        Some(stamp) => stamp_dip(w.time - stamp),
        None => 0.0,
    }
}

fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(s, w.time);
    }
}

/// Extracted `mines.blocks(x, y, ex, ey, radius + r.a)` (`:14521-14558`): true
/// when the segment passes within `reach` of a live mine's centre.
fn mine_blocks(w: &World, a: Vec2, b: Vec2, reach: f32) -> bool {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len2 = dx * dx + dy * dy;
    w.terrains
        .iter()
        .filter(|t| t.kind == TerrainKind::Mines)
        .any(|t| {
            let s = if len2 <= 0.0 {
                0.0
            } else {
                (((t.pos.x - a.x) * dx + (t.pos.y - a.y) * dy) / len2).clamp(0.0, 1.0)
            };
            let px = a.x + dx * s - t.pos.x;
            let py = a.y + dy * s - t.pos.y;
            px * px + py * py < reach * reach
        })
}

#[path = "roman_reaction.rs"]
pub mod reaction;

#[cfg(test)]
#[path = "roman_march_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "stamp_at_tests.rs"]
mod stamp_tests;
