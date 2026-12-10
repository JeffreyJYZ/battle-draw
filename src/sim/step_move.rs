//! Per-state movement: the goal each state asks for, through standoff and flock.
//!
//! Split from `step.rs` so the decision path and the movement path stay separate.

use super::defs::UNIT_DEFS;
use super::motion;
use super::state;
use super::world::{Unit, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub(super) fn move_by_state(
    w: &mut World,
    i: usize,
    target: Option<usize>,
    goal: Option<Vec2>,
    dt: f32,
) {
    // The Slime's leap owns the body while airborne: the extracted brain returns
    // before it steers (`c3e6031.pretty.js:18757-18758`).
    if super::slime::steers(w, i, dt) {
        return;
    }
    let st = w.units[i].state;
    // A goal produced by the state, before flock and standoff are layered on.
    let seek = |w: &mut World, want: Vec2, dt: f32| {
        // Standoff first: a ranged unit holds `minDistance` instead of walking
        // into contact (`minDistance` is per unit, e.g. 120 for a Soldier).
        let hold = match target {
            Some(t) => super::ai::standoff_goal(w, i, t, want),
            None => want,
        };
        // Then the flock steer, weighted by this unit's own block.
        let goal = super::ai::steer(w, i, hold);
        motion::apply(w, i, goal, dt);
    };
    match st {
        // A hold that has outlived [`HOLD_PATIENCE`] closes on its target
        // instead of standing forever. This is the port's one divergence here:
        // the bundle leaves such a unit with no goal (`:12976-12995`), so two
        // units in the band between weapon reach and sight stand at each other
        // for the rest of the round.
        state::ALERT
            if holds_ground(&w.units[i]) && w.time - w.units[i].fired_at >= HOLD_PATIENCE =>
        {
            match target {
                Some(t) => {
                    let p = w.units[t].pos;
                    let speed = step_speed(&w.units[i]);
                    let want = toward(w, i, p, 1.0, speed);
                    seek(w, want, dt);
                }
                None => brake(w, i, dt),
            }
        }
        // Extracted `holdsGround` (`c3e6031.pretty.js:12898-12901`): a unit that holds its ground
        // does not walk at its target at all. `z()` (`:12976-12995`) gives it no goal unless the
        // target is inside `minDistance`, where it backs off; otherwise it stands and faces its
        // enemy. That standing still is what lets its brain's no-goal gate open.
        // A holds-ground unit in `Engage` stands and fights. In `Advance` it
        // walks its target down like anyone else: that only happens when the
        // hold has expired (see `HOLD_PATIENCE`), which is this port's one
        // deliberate divergence from the bundle, whose `z()`
        // (`c3e6031.pretty.js:12976-12995`) never sets a closing goal.
        state::ENGAGE if holds_ground(&w.units[i]) => match target {
            // A target inside weapon range: stand, or back off if it is inside the hold.
            Some(t) => {
                let p = w.units[t].pos;
                match hold_position(w, i, p) {
                    Some(want) => seek(w, want, dt),
                    None => brake(w, i, dt),
                }
                let dx = p.x - w.units[i].pos.x;
                let dy = p.y - w.units[i].pos.y;
                if dx.abs() > 1e-3 || dy.abs() > 1e-3 {
                    w.units[i].facing = dy.det_atan2(dx);
                }
            }
            // No target yet: it still has to close on the enemy centroid to reach its own
            // `sightRange`. The hold starts the moment it has something to shoot at, which is the
            // `h >= 0` branch of the bundle brain (`:12888`).
            None => match goal {
                Some(g) => {
                    let speed = step_speed(&w.units[i]);
                    let want = toward(w, i, g, 1.0, speed);
                    seek(w, want, dt);
                    let dx = g.x - w.units[i].pos.x;
                    let dy = g.y - w.units[i].pos.y;
                    w.units[i].facing = dy.det_atan2(dx);
                }
                None => brake(w, i, dt),
            },
        },
        state::ADVANCE | state::ENGAGE => match target {
            Some(t) => {
                let p = w.units[t].pos;
                let speed = step_speed(&w.units[i]);
                let want = toward(w, i, p, 1.0, speed);
                seek(w, want, dt);
            }
            // Nothing local: close on the enemy centroid so two drawn teams
            // still meet, without the renderer moving anyone.
            None => {
                if let Some(g) = goal {
                    let speed = step_speed(&w.units[i]);
                    let want = toward(w, i, g, 1.0, speed);
                    seek(w, want, dt);
                    let dx = g.x - w.units[i].pos.x;
                    let dy = g.y - w.units[i].pos.y;
                    w.units[i].facing = dy.det_atan2(dx);
                } else {
                    brake(w, i, dt);
                }
            }
        },
        state::CHARGE => {
            if let Some(t) = target {
                let p = w.units[t].pos;
                let speed = step_speed(&w.units[i]) * 1.5;
                let want = toward(w, i, p, 1.0, speed);
                seek(w, want, dt);
            }
        }
        state::FLEE => {
            // Retreat: away from the threat when one is known, otherwise away
            // from the enemy centroid (`c3e6031.pretty.js:11504`, `-threatX`).
            let away = target
                .map(|t| w.units[t].pos)
                .or(goal)
                .unwrap_or(Vec2 { x: 0.0, y: 0.0 });
            let speed = step_speed(&w.units[i]);
            let want = flee_goal(w, i, away, speed);
            seek(w, want, dt);
        }
        _ => brake(w, i, dt),
    }
    integrate(w, i, dt);
}

/// Extracted flee goal (`c3e6031.pretty.js:11500-11535`): away from the threat,
/// then pushed back inside a 90 px band at each edge and renormalised, so a
/// routing unit turns along the boundary instead of walking into the field
/// clamp and stopping there. The bundle adds the same bias for every edge
/// (`r < y`, `r > width - y`, and the same on the other axis, `y = 90`).
pub(super) fn flee_goal(w: &World, i: usize, away: Vec2, speed: f32) -> Vec2 {
    /// Extracted `y` (`:11526`): the edge band the bias reaches in from.
    const BAND: f32 = 90.0;
    let p = w.units[i].pos;
    let mut h = p.x - away.x;
    let mut d = p.y - away.y;
    let len = (h * h + d * d).sqrt();
    if len < 1e-3 {
        // No usable direction (standing on the threat): keep facing outward.
        h = w.units[i].facing.det_cos();
        d = w.units[i].facing.det_sin();
    }
    let len = (h * h + d * d).sqrt().max(1e-6);
    h /= len;
    d /= len;
    if p.x < BAND {
        h += (BAND - p.x) / BAND;
    } else if p.x > w.w - BAND {
        h -= (p.x - (w.w - BAND)) / BAND;
    }
    if p.y < BAND {
        d += (BAND - p.y) / BAND;
    } else if p.y > w.h - BAND {
        d -= (p.y - (w.h - BAND)) / BAND;
    }
    let n = (h * h + d * d).sqrt().max(1e-6);
    Vec2 {
        x: h / n * speed,
        y: d / n * speed,
    }
}

/// A velocity of `speed` toward `p`, or away from it when `sign` is `-1`.
pub(super) fn toward(w: &World, i: usize, p: Vec2, sign: f32, speed: f32) -> Vec2 {
    let dx = (p.x - w.units[i].pos.x) * sign;
    let dy = (p.y - w.units[i].pos.y) * sign;
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    Vec2 {
        x: dx / len * speed,
        y: dy / len * speed,
    }
}

/// Extracted `holdsGround` (`c3e6031.pretty.js:20460`): the Sniper alone declares it.
pub(super) fn holds_ground(u: &Unit) -> bool {
    UNIT_DEFS[u.def].name == "Sniper"
}

/// How long a holds-ground unit will stand in `Alert` without getting a shot
/// off before it walks in.
///
/// Measured from the unit's last attack (`fired_at`, the extracted
/// `u.firedAt[i]`), never from the time spent in the state: a Sniper firing
/// every cooldown keeps resetting it and holds its ground indefinitely, exactly
/// as the bundle does. Only a unit whose target sits outside its reach can
/// reach this age.
///
/// This is a **deliberate divergence**. The bundle's `z()`
/// (`c3e6031.pretty.js:12976-12995`) sets no goal for a holds-ground unit once
/// its target is past `minDistance`, and the brain leaves it in `Alert`
/// (`:12898-12901`), so two such units in the band between weapon reach and
/// sight stand at each other forever and the round never ends. The port keeps
/// the hold, which is the visible behaviour a player expects from a Sniper,
/// but it expires: past this patience the unit advances, closes to its
/// standoff and fights. Six seconds is comfortably longer than a reload
/// (`Sniper` 3.6 s) and a couple of shots, so a normal exchange never trips
/// it, while a dead stand-off ends inside the round's budget.
pub const HOLD_PATIENCE: f32 = 6.0;

/// Extracted `:12893-12903`: with a target a holds-ground unit holds in `Alert` until the target is
/// inside its weapon range, then `Engage`. It never walks a target down (`Advance`), which is what
/// the bundle's `holdsGround` arm skips. Without a target it keeps the state machine's answer,
/// the `Advance` that brings it into sight range in the first place.
///
pub(super) fn ground_state(next: u8, has_target: bool, in_range: bool) -> u8 {
    if has_target && !in_range && next == state::ADVANCE {
        state::ALERT
    } else {
        next
    }
}

/// Port of `z()` (`c3e6031.pretty.js:12976-12995`): the goal a holds-ground unit gets, `None`
/// when it should stand.
///
/// Inside `minDistance` it backs off at `walkSpeed * 0.5` (`:12993`, `D` = 0.5); at or beyond it
/// the bundle sets no goal at all. The charge sidestep above that (`:12981-12990`) needs a charge
/// speed this port does not route through a holds-ground unit, so it is not reachable here.
pub(super) fn hold_position(w: &World, i: usize, p: Vec2) -> Option<Vec2> {
    let def = &UNIT_DEFS[w.units[i].def];
    let dx = p.x - w.units[i].pos.x;
    let dy = p.y - w.units[i].pos.y;
    let d = (dx * dx + dy * dy).sqrt().max(0.001);
    // The bundle measures centre to centre against `minDistance`.
    if d >= def.min_distance {
        return None;
    }
    let speed = def.walk_speed.unwrap_or(60.0) * HOLD_BACK;
    Some(Vec2 {
        x: -dx / d * speed,
        y: -dy / d * speed,
    })
}

/// Extracted `D` (`c3e6031.pretty.js:12975`): a holds-ground unit backs off at `walkSpeed * 0.5`.
const HOLD_BACK: f32 = 0.5;

pub(super) fn brake(w: &mut World, i: usize, dt: f32) {
    let m = motion::motion_for(w.units[i].def);
    let drop = m.decel * dt;
    let speed = (w.units[i].vel.x.det_powi(2) + w.units[i].vel.y.det_powi(2)).sqrt();
    if speed <= drop || speed < 1e-6 {
        w.units[i].vel.x = 0.0;
        w.units[i].vel.y = 0.0;
    } else {
        w.units[i].vel.x -= w.units[i].vel.x / speed * drop;
        w.units[i].vel.y -= w.units[i].vel.y / speed * drop;
    }
}

pub(super) fn step_speed(u: &Unit) -> f32 {
    let def = &UNIT_DEFS[u.def];
    def.run_speed
        .unwrap_or(100.0)
        .min(def.max_speed.unwrap_or(120.0))
}

pub(super) fn integrate(w: &mut World, i: usize, dt: f32) {
    // Water pace is set by terrain() after the move, so this uses last tick's.
    let pace = w.units[i].water_pace;
    w.units[i].pos.x += w.units[i].vel.x * dt * pace;
    w.units[i].pos.y += w.units[i].vel.y * dt * pace;
    w.units[i].pos.x = w.units[i].pos.x.clamp(0.0, w.w);
    w.units[i].pos.y = w.units[i].pos.y.clamp(0.0, w.h);
    if w.units[i].cooldown > 0.0 {
        w.units[i].cooldown -= dt;
    }
}
