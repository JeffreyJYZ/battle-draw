//! The Boar's Charge arm and gore (`c3e6031.pretty.js:22649-22712`): lead
//! pursuit, the 2 s back-off, the contact gore with its toss or push.

use super::{FULL_SPEED, MIN_SPEED, cohort_alarm, move_goal, set_state, trample_now};
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `Math.min(c / k, 0.5)` (`:22674`): the lead cap in seconds.
pub const LEAD_MAX: f32 = 0.5;
/// Extracted `subState === 2` (`:22665`, `:22699`): the back-off sub-state.
pub const SUB_RETREAT: u8 = 2;
/// Extracted `u.radius[i] + u.radius[e] + 4` (`:22688`): the gore contact reach.
pub const GORE_PAD: f32 = 4.0;
/// Extracted gore numbers (`:22689-22709`): damage 14, toss gate 0.6 and 30%,
/// toss 380 up / 110 speed, push 80 / stun 0.15, cooldown 0.75, then the 45%
/// back-off with a 0.9 s hold jittered 0.8..1.25.
pub const GORE_DAMAGE: f32 = 14.0;
pub const GORE_TOSS_MIN: f32 = 0.6;
pub const GORE_TOSS_CHANCE: f32 = 0.3;
pub const GORE_TOSS_SPEED: f32 = 110.0;
pub const GORE_TOSS_UP: f32 = 380.0;
pub const GORE_PUSH: f32 = 80.0;
pub const GORE_STUN: f32 = 0.15;
pub const GORE_COOLDOWN: f32 = 0.75;
pub const GORE_BACKOFF_CHANCE: f32 = 0.45;
pub const GORE_BACKOFF_HOLD: f32 = 0.9;
pub const GORE_BACKOFF_JITTER: (f32, f32) = (0.8, 1.25);
/// Extracted undead gore infect chance factor (`:22692`): `0.5 * d`.
pub const GORE_INFECT: f32 = 0.5;

/// The Charge arm (`:22649-22711`).
pub(super) fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let Some(e) = target else {
        set_state(w, i, state::ALERT);
        w.units[i].timer = 0.3;
        return;
    };
    cohort_alarm(w, i, 3.0);
    let n = w.units[e].pos.x - w.units[i].pos.x;
    let o = w.units[e].pos.y - w.units[i].pos.y;
    let c = n.det_hypot(o);
    let c = if c == 0.0 { 0.001 } else { c };
    if w.units[i].sub_state == SUB_RETREAT {
        if w.time < w.units[i].timer {
            let speed = super::run(w, i);
            let goal = Vec2 {
                x: -n / c * speed,
                y: -o / c * speed,
            };
            trample_now(w, i);
            move_goal(w, i, goal, dt);
            return;
        }
        w.units[i].sub_state = 0;
    }
    let m = (c / FULL_SPEED).min(LEAD_MAX);
    let y = n + w.units[e].vel.x * m;
    let x = o + w.units[e].vel.y * m;
    let s = y.det_hypot(x);
    let s = if s == 0.0 { 0.001 } else { s };
    let goal = Vec2 {
        x: y / s * FULL_SPEED,
        y: x / s * FULL_SPEED,
    };
    let speed = w.units[i].vel.x.det_hypot(w.units[i].vel.y);
    if speed >= MIN_SPEED {
        trample_now(w, i);
    } else if w.units[i].cooldown <= 0.0 {
        gore(w, i, e);
    }
    move_goal(w, i, goal, dt);
}

/// Extracted gore (`:22683-22710`): a contact blow on the target, the undead
/// infect, the 30% toss or the push, the cooldown and the back-off roll.
fn gore(w: &mut World, i: usize, e: usize) {
    let n = w.units[e].pos.x - w.units[i].pos.x;
    let o = w.units[e].pos.y - w.units[i].pos.y;
    let c = n.det_hypot(o);
    let c = if c == 0.0 { 0.001 } else { c };
    if c > w.units[i].radius + w.units[e].radius + GORE_PAD {
        return;
    }
    let d = crate::sim::damage::apply(w, e, GORE_DAMAGE, i as i32);
    if w.units[i].undead {
        crate::sim::specials_apply::infect(w, e, i, GORE_INFECT * d);
    }
    let dir = Vec2 { x: n / c, y: o / c };
    if w.units[e].hp > 0.0 && d >= GORE_TOSS_MIN && w.rng.next_f32() < GORE_TOSS_CHANCE {
        crate::sim::toss::toss(w, e, dir.x, dir.y, GORE_TOSS_SPEED * d, GORE_TOSS_UP * d);
    } else {
        crate::sim::explosion::knockback(w, e, dir, GORE_PUSH, GORE_STUN);
    }
    w.units[i].cooldown = GORE_COOLDOWN;
    if w.rng.next_f32() < GORE_BACKOFF_CHANCE {
        w.units[i].sub_state = SUB_RETREAT;
        let r = w.rng.range(GORE_BACKOFF_JITTER.0, GORE_BACKOFF_JITTER.1);
        w.units[i].timer = w.time + GORE_BACKOFF_HOLD * r;
    }
    let x = w.units[i].pos.x;
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.0, x, w.w, who);
    w.units[i].stance.attack = 1.0;
}
