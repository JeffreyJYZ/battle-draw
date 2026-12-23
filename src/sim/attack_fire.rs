//! The ranged shot itself, split from [`super::attack`] so both stay under the
//! repo's per-file cap.

use super::attack_fire_flame as flame_roll;
use super::attack_fire_geometry::{angle_diff, muzzle_offset};
use super::defs::UNIT_DEFS;
use super::projectile_def::ProjectileDef;
use super::world::{Projectile, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// One ranged shot: the extracted `Lt` (`c3e6031.pretty.js:11437-11495`)
/// behind the magazine and aim gates of `N` (`:12939-12958`).
///
/// ```text
/// if reload > 0: hold
/// if ammo == 0: reload = empty_shot_reload (per gun, see below)
/// if |angleDiff(heading, aim)| > aimTolerance: hold
/// angle = aim + rng.tri() * spread * (1 + 1.2*(1-morale) + speed/walk*movingPenalty)
/// spawn at the drawn muzzle (see `muzzle_offset`), speed along dir,
/// life = 1.3*range/speed
/// damage = block.damage + rng.signed() * damageJitter
/// ammo--; cooldown += rng.next() * cooldownJitter
/// ```
pub fn fire(w: &mut World, i: usize, t: usize, p: &ProjectileDef, cd: f32) {
    if w.units[i].reload > 0.0 {
        return;
    }
    if w.units[i].ammo <= 0.0 {
        if let Some(reload) = empty_shot_reload(w, i, p) {
            w.units[i].reload = reload;
        }
        return;
    }
    let from = w.units[i].pos;
    let to = w.units[t].pos;
    // Extracted lead (`c3e6031.pretty.js:12904-12906`): the aim point is the
    // target's position advanced by its own velocity over the flight time
    // `m = d / projectileSpeed`, then `atan2(dy + vy*m, dx + vx*m)`. Firing at
    // where the target stands now made every arrow trail a moving target, so a
    // ranged mirror could trade shots forever without a hit.
    let flight = (to.x - from.x).det_hypot(to.y - from.y)
        / p.speed_at((to.x - from.x).det_hypot(to.y - from.y))
            .max(1.0);
    let vx = w.units[t].vel.x;
    let vy = w.units[t].vel.y;
    let aim = (to.y - from.y + vy * flight).det_atan2(to.x - from.x + vx * flight);
    // Extracted aim gate (`c3:12949`): no shot until the body faces the aim.
    if angle_diff(w.units[i].facing, aim).abs() > p.aim_tolerance() {
        return;
    }
    let morale = w.units[i].morale;
    let moving = (w.units[i].vel.x * w.units[i].vel.x + w.units[i].vel.y * w.units[i].vel.y).sqrt();
    let def = &UNIT_DEFS[w.units[i].def];
    let walk = def.walk_speed.unwrap_or(0.0);
    // Extracted `Flame` (`c3:4868`, `:1639`, `:1855`): the flame weapon's own
    // breath event rides beside the shot every projectile also emits
    // (`:11496`). The magnitude is per brush: the Flamethrower's nozzle is 1,
    // the Dragon's breath 3.
    let flame = match def.name.as_str() {
        "Flamethrower" => Some(1.0),
        "Dragon" => Some(3.0),
        _ => None,
    };
    let is_flame = def.name == "Flamethrower";
    // The bundle's flame weapon uses its own raw 0.22 scatter, not the `N`
    // morale/movement scale a bullet pays (`c3:4849` against `:12954`).
    let scale = if is_flame {
        1.0
    } else {
        p.spread_scale(morale, moving, walk)
    };
    let angle = aim + w.rng.tri() * p.spread() * scale;
    let dist = (to.x - from.x).det_hypot(to.y - from.y);
    // Roll order matters: angle, speed, life (`c3:4849`, `:4850`, `:4859`).
    let (speed, life) = if is_flame {
        flame_roll::roll(w, p)
    } else {
        (
            p.speed_at(dist),
            p.life_for(def.attack_range.unwrap_or(200.0), dist),
        )
    };
    let dir = Vec2 {
        x: angle.det_cos(),
        y: angle.det_sin(),
    };
    let r = w.units[i].radius;
    let (forward, height) = muzzle_offset(&def.name, w.units[i].stance.prone >= 0.5);
    let pos = Vec2 {
        x: from.x + dir.x * forward * r,
        y: from.y + dir.y * forward * r + height * r,
    };
    let (shot, jitter) =
        super::projectile_def::shot_damage(&def.name, p, def.damage_per_hit, def.damage_jitter);
    // The flame's damage is the fixed 2 of `c3:4860`; it rolls no jitter.
    let damage = if is_flame {
        shot
    } else {
        shot + w.rng.signed() * jitter
    };
    let blast = p.blast();
    let plasma = p.plasma();
    let bounces = if blast > 0.0 && !plasma {
        w.rng
            .next_i32_range(0, super::projectile::GRENADE_BOUNCES - 1) as u8
    } else {
        0
    };
    w.projectiles.push(Projectile {
        pos,
        vel: Vec2 {
            x: dir.x * speed,
            y: dir.y * speed,
        },
        damage,
        team: w.units[i].team,
        alive: true,
        life,
        max_life: life,
        blast,
        min_falloff: p.min_falloff(),
        push: p.push(),
        stun: p.stun(),
        noise_radius: p.noise(),
        penetration: p.penetration(),
        passed: -1,
        bounces,
        scale: 1.0,
        plasma,
        trail: p.tracer(),
        owner: i as i32,
        apex: super::projectile::shot_apex(&def.name, dist),
        alight: if def.name == "Flamethrower" {
            true
        } else if def.name == "Archer" {
            w.units[i].kindled
        } else {
            false
        },
        shuriken: false,
    });
    // Extracted shot noise (`c3:11493`): 0.4 into the noise layer at the shooter.
    w.records.fear.splat_noise(from.x, from.y, 0.4, p.noise());
    let who = super::voices::who(&w.units[i]);
    // Extracted launch sound: `Shot` for a gun (`:11496`), the Archer's own
    // `Bow` at size 1 (`:22398`), and a Grenadier's launch `Throw` (`c3:5080`)
    // whose arm names `grenade-pin` beside `throw` (`:7529-7533`).
    let launch = match def.name.as_str() {
        "Archer" => crate::audio::Sfx::Bow,
        "Grenadier" => crate::audio::Sfx::Throw,
        _ => crate::audio::Sfx::Launch,
    };
    w.sounds.emit_source(launch, 1.0, from.x, w.w, who);
    if let Some(size) = flame {
        // Extracted `Flame` magnitude is per brush (`c3:4868` Flamethrower 1,
        // `c3:1639`/`:1855` Dragon 3); the ring keeps it raw and the mixer
        // clamps the gain.
        w.sounds
            .emit_source(crate::audio::Sfx::Flame, size, from.x, w.w, who);
    }
    w.stats.shots += 1;
    w.units[i].ammo -= 1.0;
    // Extracted `u.firedAt[i] = t.time` (`c3e6031.pretty.js:11492`).
    w.units[i].fired_at = w.time;
    w.units[i].cooldown = cd + w.rng.next_f32() * def.attack_cooldown_jitter.unwrap_or(0.0);
}

/// Empty-magazine reload, per gun (`c3e6031.pretty.js`). The Flamethrower's
/// own brain fixes it at 2.2 s with no RNG draw (`:4847`); the shared ranged
/// brain draws `reloadTime * rng.range(0.9, 1.15)` (`:12948`) and the
/// Grenadier draws `4 * rng.range(0.9, 1.15)` (`:5032`), which is its block's
/// `reloadS` 4. A block with no reload refills at once instead.
fn empty_shot_reload(w: &mut World, i: usize, p: &ProjectileDef) -> Option<f32> {
    if UNIT_DEFS[w.units[i].def].name == "Flamethrower" {
        return Some(flame_roll::EMPTY_RELOAD);
    }
    let reload = p.reload();
    if reload > 0.0 {
        Some(reload * w.rng.range(0.9, 1.15))
    } else {
        w.units[i].ammo = p.magazine();
        None
    }
}

#[cfg(test)]
#[path = "attack_fire_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "attack_fire_muzzle_tests.rs"]
mod muzzle_tests;

#[cfg(test)]
#[path = "magazine_reload_tests.rs"]
mod magazine_reload_tests;

#[cfg(test)]
#[path = "empty_shot_tests.rs"]
mod empty_shot_tests;
