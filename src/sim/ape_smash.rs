//! The Ape's smash wind-up and strike (`c3e6031.pretty.js:17429-17506`),
//! split from the brain chain so each file stays small.

use super::{
    RAGE_SPEED, SMASH_DAMAGE, SMASH_REACH, SMASH_SPEED, SMASH_STRIKE_AT, SMASH_TIME, SMASH_TRAMPLE,
    SUB_SMASH, SUB_STRIKE, hold, move_goal, push, rage, run_speed, set_state,
};
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `:17429-17506`: face and close on the target during the wind-up,
/// land the strike at 60% of it, and clear the sub-state on the timer.
pub(super) fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    set_state(w, i, state::ENGAGE);
    let mut moved = false;
    if let Some(e) = target
        && w.units[i].sub_state == SUB_SMASH
    {
        let dx = w.units[e].pos.x - w.units[i].pos.x;
        let dy = w.units[e].pos.y - w.units[i].pos.y;
        let d = dx.det_hypot(dy).max(0.001);
        w.units[i].facing = dy.det_atan2(dx);
        if d > w.units[i].radius + w.units[e].radius + 3.5 {
            let scale = if w.units[i].ape.rage > w.time {
                RAGE_SPEED
            } else {
                1.0
            };
            let speed = run_speed(w, i) * SMASH_SPEED * scale;
            let goal = Vec2 {
                x: (dx / d) * speed,
                y: (dy / d) * speed,
            };
            move_goal(w, i, goal, dt);
            moved = true;
        }
    }
    if !moved {
        hold(w, i, dt);
    }
    let p = 1.0 - (w.units[i].timer - w.time) / SMASH_TIME;
    if w.units[i].sub_state == SUB_SMASH && p >= SMASH_STRIKE_AT {
        w.units[i].sub_state = SUB_STRIKE;
        strike(w, i);
    }
    if w.time >= w.units[i].timer {
        w.units[i].sub_state = 0;
    }
}

/// Extracted `:17453-17502`: the radial punch in front of the body.
fn strike(w: &mut World, i: usize) {
    let rad = w.units[i].radius;
    let cx = w.units[i].pos.x + w.units[i].facing.det_cos() * rad * SMASH_REACH;
    let cy = w.units[i].pos.y + w.units[i].facing.det_sin() * rad * SMASH_REACH;
    let reach = 1.25 * rad;
    let undead = w.units[i].undead;
    let mut best = 0.0f32;
    for e in 0..w.units.len() {
        if e == i || w.units[e].hp <= 0.0 || w.units[e].airborne() {
            continue;
        }
        let dx = w.units[e].pos.x - cx;
        let dy = w.units[e].pos.y - cy;
        let d = dx.det_hypot(dy).max(0.001);
        if d > reach + w.units[e].radius {
            continue;
        }
        // `r.B` redirects a blow at a climber to its tree; a perch is terrain
        // here, so the body itself is the target.
        let v = e;
        let hit = w.rng.signed();
        let shield = crate::sim::damage::apply(w, v, SMASH_DAMAGE + 6.0 * hit, i as i32);
        best = best.max(shield);
        if v == e && w.units[e].hp > 0.0 {
            push(
                w,
                e,
                Vec2 {
                    x: dx / d,
                    y: dy / d,
                },
                150.0 * shield,
                0.4 * shield,
            );
        }
        if w.units[v].hp <= 0.0 {
            rage(w, i);
        }
        if undead {
            crate::sim::specials_apply::infect(w, v, i, 0.5 * shield);
        }
    }
    for _ in 0..3 {
        let ox = w.rng.signed();
        let oy = w.rng.signed();
        let angle = w.rng.next_f32() * std::f32::consts::PI * 2.0;
        w.dust.add(
            cx + ox * rad * 0.5,
            cy + oy * rad * 0.3,
            angle,
            1.1,
            DustKind::Dust,
        );
    }
    w.blasts
        .add(cx, cy, super::SLAM_BLAST, w.time, super::SLAM_BLAST_KIND);
    // `E.a(H) = H / 20`, and `E.c` folds `(damage - 1) * 0.3` into ice harm.
    let ice = (SMASH_DAMAGE / 20.0 - 1.0) * 0.3;
    w.ice.harm(Vec2 { x: cx, y: cy }, reach, ice, 0.5);
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.0, cx, w.w, who);
    if best > 0.0 {
        w.sounds.emit_source(
            crate::audio::Sfx::Trample,
            SMASH_TRAMPLE * best,
            cx,
            w.w,
            who,
        );
    }
    w.units[i].stance.attack = 1.0;
}
