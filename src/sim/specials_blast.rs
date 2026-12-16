//! The explosive specials: a Grenadier's dropped grenade and the shared blast
//! applier the Barrel's death runs. Split from [`super::specials_apply`] so both
//! files stay under the repo's per-file cap.

use super::damage;
use super::kill_log::CAUSE_BLAST;
use super::specials;
use super::world::{Projectile, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Grenadier `onDeath` drop (`c3e6031.pretty.js:5092-5124`): 25% chance of a
/// grenade thrown from the body. The fuse is the extracted `life` `0.9 *
/// rng.range(0.85, 1.15)` with a yaw throw `30 * rng.range(0.5, 1)` and 8 bits
/// of scatter; on expiry it blasts `Ee.radius` 50 for `Ee.damage` 125 with a
/// 0.2 falloff floor (`4881-4892`). Extracted `p.bounces = 0`.
pub fn grenadier_death_drop(w: &mut World, i: usize) {
    // Extracted death gate (`c3:5094`): a spent magazine or a live attack pose
    // suppresses the drop before the 25 percent roll.
    if w.units[i].ammo <= 0.0 || w.units[i].stance.attack > specials::GRENADE_DROP_ATTACK_MAX {
        return;
    }
    if w.rng.next_f32() >= specials::GRENADE_DROP_CHANCE {
        return;
    }
    let p = w.units[i].pos;
    let yaw = w.rng.next_f32() * std::f32::consts::TAU;
    let speed = 30.0 * (0.5 + w.rng.next_f32() * 0.5);
    let fuse = specials::GRENADE_FUSE * (0.85 + w.rng.next_f32() * 0.3);
    let team = w.units[i].team;
    w.projectiles.push(Projectile {
        pos: p,
        vel: Vec2 {
            x: yaw.det_cos() * speed,
            y: yaw.det_sin() * speed,
        },
        damage: specials::GRENADE_BLAST_DAMAGE + specials::GRENADE_DAMAGE_JITTER * w.rng.signed(),
        team,
        alive: true,
        life: fuse,
        max_life: fuse,
        blast: specials::GRENADE_BLAST_RADIUS,
        min_falloff: specials::GRENADE_MIN_FALLOFF,
        push: specials::GRENADE_PUSH,
        stun: specials::GRENADE_STUN,
        noise_radius: specials::GRENADE_NOISE_RADIUS,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: i as i32,
    });
    // Bundle `B.A` (`c3:5118-5124`, definition `:11206-11227`): warn bodies
    // whose reaction is shorter than the fuse at the predicted landing point.
    let q = w.projectiles.last().unwrap();
    warn_dodge(
        w,
        Vec2 {
            x: q.pos.x + q.vel.x * fuse,
            y: q.pos.y + q.vel.y * fuse,
        },
        specials::GRENADE_BLAST_RADIUS,
        fuse,
    );
}

/// The bundle's `B.A` dodge warning (`c3:11206-11227`): a body with
/// `reactTime < fuse` near the predicted landing point is told which way to run.
/// The consumer is the brain's post-brain goal override (`c3:3958-3965`,
/// `:6185`), implemented in [`super::step_move`].
pub fn warn_dodge(w: &mut World, at: Vec2, radius: f32, fuse: f32) {
    for k in 0..w.units.len() {
        if !w.units[k].alive || w.units[k].is_prop() {
            continue;
        }
        let react = w.units[k].react_time;
        if react >= fuse {
            continue;
        }
        let dx = w.units[k].pos.x - at.x;
        let dy = w.units[k].pos.y - at.y;
        let d = dx.det_hypot(dy);
        // The grid query pads the blast radius by 6 px (`c3:11209`).
        if d > radius + w.units[k].radius + 6.0 {
            continue;
        }
        let (x, y) = if d > 0.001 {
            (dx / d, dy / d)
        } else {
            let a = w.rng.next_f32() * std::f32::consts::TAU;
            (a.det_cos(), a.det_sin())
        };
        w.units[k].dodge_x = x;
        w.units[k].dodge_y = y;
        w.units[k].dodge_delay = react;
        w.units[k].dodge_time = fuse - react + specials::DODGE_WARNING_EXTRA;
    }
}

/// Extracted blast falloff: `max(minFalloff, 1 - d/r)` with the 0.2 floor
/// (`c3e6031.pretty.js:11137-11139`). `owner` is the unit credited with the
/// explosion, `-1` for a prop.
pub fn blast(w: &mut World, center: Vec2, radius: f32, base: f32, owner: i32) {
    // The same explosion the projectile path runs, so its ripple is the same:
    // a barrel or a mine is a kind-0 blast off the water and a water explosion
    // over it (`c3e6031.pretty.js:11180-11204`, `:28015-28035`).
    super::water_fx::explosion(w, center, radius, false);
    for k in 0..w.units.len() {
        if !w.units[k].alive {
            continue;
        }
        let dx = w.units[k].pos.x - center.x;
        let dy = w.units[k].pos.y - center.y;
        let d = (dx * dx + dy * dy).sqrt();
        if d <= radius {
            let fall = (1.0 - d / radius).max(0.2);
            damage::apply_cause(w, k, base * fall, owner, CAUSE_BLAST);
        }
    }
}

/// A destructible prop's death: the Barrel's extracted blast (`18086-18095`).
pub fn barrel_death(w: &mut World, pos: Vec2) {
    blast(
        w,
        pos,
        specials::BARREL_BLAST_RADIUS,
        specials::BARREL_BLAST_DAMAGE,
        -1,
    );
}
