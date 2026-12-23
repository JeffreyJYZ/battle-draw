//! Extracted shuriken fan and one shuriken spawn
//! (`c3e6031.pretty.js:23024-23057`), split from [`super::helpers`] so each file
//! stays under the repo's line cap.

use super::{SHURIKEN_DAMAGE, SHURIKEN_LIFE, SHURIKEN_MARK, SHURIKEN_SPEED};
use crate::sim::fmath::Det;
use crate::sim::world::World;
use crate::types::Vec2;

/// The fan: three shots, `0.12` apart, each jittered by `0.04 * tri()`
/// (`:23032-23033`).
pub const FAN: i32 = 3;
pub const FAN_STEP: f32 = 0.12;
pub const FAN_JITTER: f32 = 0.04;
/// The fan's recast delay and jitter (`:23057`).
pub const SHURIKEN_COOLDOWN: f32 = 1.8;
pub const SHURIKEN_AIM_SPREAD: f32 = 0.4;

/// The fan. `dx, dy` point from the Ninja to its target and `dist` is their
/// length; it leads by `dist / 520`.
pub(super) fn fan(w: &mut World, i: usize, t: usize, dx: f32, dy: f32, dist: f32) {
    let lead = dist / SHURIKEN_SPEED;
    let base = (dy + w.units[t].vel.y * lead).det_atan2(dx + w.units[t].vel.x * lead);
    let r = w.units[i].radius;
    for k in 0..FAN {
        let a = base + FAN_STEP * (k as f32 - 1.0) + FAN_JITTER * w.rng.tri();
        let (nx, ny) = (a.det_cos(), a.det_sin());
        if !spawn(w, i, nx, ny, r) {
            break;
        }
        w.stats.shots += 1;
    }
    let x = w.units[i].pos.x;
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Throw, 0.6, x, w.w, who);
    w.units[i].facing = base;
    w.units[i].ninja.sub_state |= SHURIKEN_MARK;
    w.units[i].stance.attack = 1.0;
    w.units[i].ninja.aim_y = w.time + SHURIKEN_COOLDOWN + SHURIKEN_AIM_SPREAD * w.rng.signed();
}

/// One shuriken at `pos + dir * r`, speed 520, life `228/520`, damage 6 and
/// penetration 0 (`:23037-23051`). Always true: this port's projectile store is
/// an unbounded `Vec`, so the bundle's "ring full" spawn failure cannot happen.
fn spawn(w: &mut World, i: usize, nx: f32, ny: f32, r: f32) -> bool {
    let p = w.units[i].pos;
    w.projectiles.push(super::super::world::Projectile {
        pos: Vec2 {
            x: p.x + nx * r,
            y: p.y + ny * r,
        },
        vel: Vec2 {
            x: nx * SHURIKEN_SPEED,
            y: ny * SHURIKEN_SPEED,
        },
        damage: SHURIKEN_DAMAGE,
        team: w.units[i].team,
        alive: true,
        life: SHURIKEN_LIFE,
        max_life: SHURIKEN_LIFE,
        penetration: 0.0,
        shuriken: true,
        passed: -1,
        owner: i as i32,
        ..super::super::world::Projectile::default()
    });
    true
}
