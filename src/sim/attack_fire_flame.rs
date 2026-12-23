//! The Flamethrower's own launch closure and per-shot rolls, split from
//! `attack_fire.rs` so the fire path stays under the repo's per-file cap.
//!
//! The bundle's flame weapon is its own shot function (`c3:4844-4871`), not
//! `Lt`. `attack_fire::fire` sends the Flamethrower here instead.
//!
//! ```text
//! cooldown > 0 || reload > 0: hold                 // 4846 (cooldown is pre-gated)
//! ammo == 0: reload = 2.2, no draw                 // 4847
//! |angleDiff(heading, h)| > 0.3: hold              // 4848
//! h = atan2(dy + vy*l, dx + vx*l), l = min(d/300, 0.3)  // 4835-4836
//! a = h + 0.22 * rng.tri()                         // 4849
//! speed = 300 * rng.range(0.85, 1.1)               // 4850
//! life  = 0.5 * rng.range(0.85, 1.1)               // 4859
//! spawn (x + cos(a)*r*1.7, y + sin(a)*r*1.7)       // 4854-4865
//! splat noise 0.03 at radius 180                   // 4866
//! ammo--; Flame sound; attack = 1; cooldown = 1/30 // 4867-4870
//! ```
//!
//! The two ranges are independent draws: a fast flame is not a long one.

use super::attack_fire_geometry::angle_diff;
use super::projectile_def::ProjectileDef;
use super::world::{Projectile, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub(super) const FLAME_SPEED_BASE: f32 = 300.0;
pub(super) const FLAME_LIFE_BASE: f32 = 0.5;
pub(super) const FLAME_ROLL_LO: f32 = 0.85;
pub(super) const FLAME_ROLL_HI: f32 = 1.1;
/// The Flamethrower's empty-magazine reload is a fixed literal, not the block's
/// `reloadTime` jittered: `u.reload[i] = 2.2` with no RNG draw (`c3:4847`). Its
/// idle gate uses the same 2.2 (`:4877`).
pub(super) const EMPTY_RELOAD: f32 = 2.2;
/// `Ae = 1/30` (`c3:4766`): the fixed post-launch cooldown, no jitter draw
/// (`:4870`).
pub(super) const FLAME_COOLDOWN: f32 = 1.0 / 30.0;
/// The muzzle is `1.7 * radius` along the drawn angle on both axes, with no
/// height term (`c3:4854-4856`).
pub(super) const FLAME_MUZZLE: f32 = 1.7;
/// The lead cap in the flame brain's own aim, `min(r / 300, 0.3)`
/// (`c3:4835`), unlike the shared brain's uncapped `d / projectileSpeed`
/// (`:12904`).
pub(super) const LEAD_TIME_CAP: f32 = 0.3;
/// The closure's literal damage, `2` (`c3:4860`).
pub(super) const FLAME_DAMAGE: f32 = 2.0;
/// The flame's noise splat, `0.03` at radius `180` on the body (`c3:4866`).
pub(super) const FLAME_NOISE: f32 = 0.03;
pub(super) const FLAME_NOISE_RADIUS: f32 = 180.0;

/// The exact launch closure (`c3:4844-4871`), called by `attack_fire::fire`.
///
/// It sets no `stats.shots` and no `fired_at`: the bundle closure
/// (`:4866-4870`) has neither, unlike the shared shot (`:11492`, `:11495`).
pub(super) fn launch(w: &mut World, i: usize, t: usize, p: &ProjectileDef) {
    if w.units[i].reload > 0.0 {
        return;
    }
    if w.units[i].ammo <= 0.0 {
        w.units[i].reload = EMPTY_RELOAD;
        return;
    }
    let from = w.units[i].pos;
    let to = w.units[t].pos;
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let dist = dx.det_hypot(dy);
    let base = p.speed.unwrap_or(FLAME_SPEED_BASE).max(1.0);
    let lead = (dist / base).min(LEAD_TIME_CAP);
    let aim = (dy + w.units[t].vel.y * lead).det_atan2(dx + w.units[t].vel.x * lead);
    if angle_diff(w.units[i].facing, aim).abs() > p.aim_tolerance() {
        return;
    }
    let angle = aim + w.rng.tri() * p.spread();
    // Roll order is the bundle's: angle, speed, life (`:4849`, `:4850`, `:4859`).
    let (speed, life) = roll(w, p);
    let (cos, sin) = (angle.det_cos(), angle.det_sin());
    let r = w.units[i].radius;
    w.projectiles.push(Projectile {
        pos: Vec2 {
            x: from.x + cos * r * FLAME_MUZZLE,
            y: from.y + sin * r * FLAME_MUZZLE,
        },
        vel: Vec2 {
            x: cos * speed,
            y: sin * speed,
        },
        damage: FLAME_DAMAGE,
        team: w.units[i].team,
        alive: true,
        life,
        max_life: life,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: p.noise(),
        penetration: p.penetration(),
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: i as i32,
        apex: 0.0,
        // `c3:12708` spawn default 0: this closure (`:4844-4871`) never sets
        // `alight`. `:1986` is the Dragon's fireball, not the Flamethrower.
        alight: false,
        shuriken: false,
    });
    w.records
        .fear
        .splat_noise(from.x, from.y, FLAME_NOISE, FLAME_NOISE_RADIUS);
    w.units[i].ammo -= 1.0;
    let who = super::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Flame, 1.0, from.x, w.w, who);
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = FLAME_COOLDOWN;
}

/// The two rolls, called after the angle roll so the battle RNG advances in
/// the bundle's order (`c3:4849`, `:4850`, `:4859`).
pub(super) fn roll(w: &mut World, p: &ProjectileDef) -> (f32, f32) {
    let speed = p.speed.unwrap_or(FLAME_SPEED_BASE) * w.rng.range(FLAME_ROLL_LO, FLAME_ROLL_HI);
    let life = p.flame_life.unwrap_or(FLAME_LIFE_BASE) * w.rng.range(FLAME_ROLL_LO, FLAME_ROLL_HI);
    (speed, life)
}

#[cfg(test)]
#[path = "attack_fire_flame_launch_tests.rs"]
mod launch_tests;
