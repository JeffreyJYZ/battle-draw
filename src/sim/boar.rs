//! The Boar's own brain and damage hook (`c3e6031.pretty.js:22467-22760`).
//!
//! Extracted from the Boar definition: `init` `:22538-22547`, `brain`
//! `:22548-22716`, `onDamaged` `:22717-22727`; helpers `N` `:22733-22739`,
//! `P` `:22740-22743`, `H` `:22745-22760`, the water-seek `j`/`T`/`R` and the
//! wander reach `L` `:22729-22732`.
//!
//! The bundle keeps the Boar's `role`, `subState` and `timer` in the shared
//! per-unit arrays. This port keeps `role` in [`Boar`] and reuses `Unit::sub_state`
//! and `Unit::timer` the way [`super::cavalry`] does: the Boar brain is dispatched
//! before the generic state write, so `state::entry_timer` never overwrites its
//! timer. `Unit::wander` is the module-510 roam angle.
//!
//! Not ported, and why each is a no-op or unreachable here:
//! - the skittish startle helper `m.a` (module 616) reads `startle`, which no
//!   production system writes, so it is always 0 and the helper always returns
//!   false; skipping it is exact for this port's state;
//! - `h.c`'s nav branch needs a wall/mine nav grid this port lacks, so movement
//!   is the direct `toward` goal (the bundle's own non-nav branch);
//! - `r.B`'s perch stand-in and the trample's prop layer mask have no production
//!   counterpart (props are skipped explicitly), so a gore hits its target;
//! - the trample's `infectChance` arm needs an undead trampler, and neither mount
//!   brush is `look.undead` (see [`super::trample`]).

use super::state;
use super::step_move;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

#[path = "boar_advance.rs"]
mod advance;
#[path = "boar_charge.rs"]
mod charge;
#[path = "boar_idle.rs"]
mod idle;

#[path = "boar_consts.rs"]
mod consts;
pub use consts::*;

/// Extracted per-Boar state: `role[i]` (`:22546`). `subState`/`timer` are shared.
#[derive(Clone, Copy, Debug, Default)]
pub struct Boar {
    /// `ROLE_MAIN` or `ROLE_FLANK`.
    pub role: u8,
}

fn is_boar(w: &World, i: usize) -> bool {
    super::defs::UNIT_DEFS[w.units[i].def].name == "Boar"
}

fn walk(w: &World, i: usize) -> f32 {
    super::defs::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0)
}

fn run(w: &World, i: usize) -> f32 {
    super::defs::UNIT_DEFS[w.units[i].def]
        .run_speed
        .unwrap_or(100.0)
}

fn speed(w: &World, i: usize) -> f32 {
    w.units[i].vel.x.det_hypot(w.units[i].vel.y)
}

/// The bundle's `_t.b` (`:11554-11556`): set the state and reset `stateTime`
/// on a change, never touching the timer.
fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

/// The bundle's `f.a(t,i,speed,M)`: the radial trample, gated on the profile's
/// minimum speed (`trample::run` re-checks it).
fn trample_now(w: &mut World, i: usize) {
    if speed(w, i) >= MIN_SPEED {
        super::trample::run(w, i);
    }
}

/// Write a brain goal through flock steering, then integrate: the bundle's
/// steering system after the brain (`yt.c`).
fn move_goal(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    let goal = super::ai::steer(w, i, goal);
    super::motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}

fn brake_here(w: &mut World, i: usize, dt: f32) {
    step_move::brake(w, i, dt);
    step_move::integrate(w, i, dt);
}

/// Extracted `P(t,i,e)` (`:22740-22742`): raise the cohort's alarm to `e`.
fn cohort_alarm(w: &mut World, i: usize, e: f32) {
    let g = w.units[i].cohort;
    if g >= 0
        && let Some(c) = w.cohorts.get_mut(g as usize)
        && c.alert < e
    {
        c.alert = e;
    }
}

/// Extracted `N(t,i)` (`:22733-22739`): snap to `Alert` with its own hold
/// duration and alarm the cohort.
fn alert(w: &mut World, i: usize) {
    set_state(w, i, state::ALERT);
    let bravery = w.units[i].bravery;
    let draw = w.rng.next_f32();
    w.units[i].timer =
        ALERT_BASE + ALERT_BRAVERY * (ALERT_BRAVERY_CAP - bravery).max(0.0) + ALERT_JITTER * draw;
    cohort_alarm(w, i, COHORT_ALARM);
}

/// Extracted `H(t,i,e)` (`:22745-22760`): the unit direction from this body's
/// cohort centre (or its own position) to cohort `e`'s centre.
fn group_dir(w: &World, i: usize, e: usize) -> Vec2 {
    let self_group = w.units[i].cohort;
    let (ox, oy) = if self_group >= 0 {
        let c = &w.cohorts[self_group as usize];
        (c.cx, c.cy)
    } else {
        (w.units[i].pos.x, w.units[i].pos.y)
    };
    let t = &w.cohorts[e];
    let mut h = t.cx - ox;
    let mut d = t.cy - oy;
    let mut f = h.det_hypot(d);
    if f < 1.0 {
        h = t.cx - w.units[i].pos.x;
        d = t.cy - w.units[i].pos.y;
        f = h.det_hypot(d);
        if f == 0.0 {
            f = 1.0;
        }
    }
    Vec2 { x: h / f, y: d / f }
}

/// Extracted `init` (`:22538-22547`), appended after every existing brush's
/// draws so no other stream moves. The radius scale `e` is 1 here because this
/// port stamps the def radius with no jitter, so the mass/HP writes are their
/// def defaults already.
pub fn init(w: &mut World, i: usize) {
    if !is_boar(w, i) {
        return;
    }
    // `rng.int(2)` is `(next()*n)|0` (`:3259-3261`).
    w.units[i].sub_state = (w.rng.next_f32() * 2.0) as u8;
    w.units[i].timer = w.rng.range(0.0, INIT_TIMER_MAX);
    w.units[i].wander = w.units[i].facing;
    w.units[i].boar.role = if w.rng.next_f32() < FLANK_CHANCE {
        ROLE_FLANK
    } else {
        ROLE_MAIN
    };
}

#[path = "boar_brain.rs"]
mod brain_impl;

/// Extracted `onDamaged(t,i,e)` (`:22717-22727`): remember the attacker as the
/// target when it is a live enemy, alarm the cohort, and Charge out of Idle or
/// Alert. `damage::apply_cause` calls this for a Boar target only.
pub use brain_impl::on_damaged;

/// The Boar's whole brain (`:22548-22716`), dispatched from `step::step` at the
/// bundle's brain point. It owns its state, movement, trample and gore, so the
/// generic machine after the dispatch never runs for a Boar.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    brain_impl::run(w, i, target, dt);
}

#[cfg(test)]
#[path = "boar_brain_tests.rs"]
mod brain_tests;
#[cfg(test)]
#[path = "boar_tests.rs"]
mod tests;
