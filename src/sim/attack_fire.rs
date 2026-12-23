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
    // The Flamethrower's launch is its own closure (`c3:4844-4871`), not
    // `Lt`: capped lead, `1.7*radius` muzzle with no height, fixed damage 2,
    // its own noise splat, no `Shot`, no jitter draw, no shots/firedAt.
    if UNIT_DEFS[w.units[i].def].name == "Flamethrower" {
        flame_roll::launch(w, i, t, p);
        return;
    }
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
    let scale = p.spread_scale(morale, moving, walk);
    let angle = aim + w.rng.tri() * p.spread() * scale;
    let dist = (to.x - from.x).det_hypot(to.y - from.y);
    let speed = p.speed_at(dist);
    let life = p.life_for(def.attack_range.unwrap_or(200.0), dist);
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
    let damage = shot + w.rng.signed() * jitter;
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
        alight: def.name == "Archer" && w.units[i].kindled,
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
    // Extracted `u.attack[i] = 1` (`c3:11494`): the pose starts on a real
    // launch only, never on an empty magazine, a running reload or a held aim.
    w.units[i].stance.attack = 1.0;
    w.stats.shots += 1;
    w.units[i].ammo -= 1.0;
    // Extracted `u.firedAt[i] = t.time` (`c3e6031.pretty.js:11492`).
    w.units[i].fired_at = w.time;
    w.units[i].cooldown = cd + w.rng.next_f32() * def.attack_cooldown_jitter.unwrap_or(0.0);
}

/// Empty-magazine reload, per gun (`c3e6031.pretty.js`). The shared ranged
/// brain draws `reloadTime * rng.range(0.9, 1.15)` (`:12948`) and the
/// Grenadier draws `4 * rng.range(0.9, 1.15)` (`:5032`), which is its block's
/// `reloadS` 4. A block with no reload refills at once instead. The
/// Flamethrower never reaches here: its own closure fixes 2.2 with no draw
/// (`:4847`, `attack_fire_flame::launch`).
fn empty_shot_reload(w: &mut World, i: usize, p: &ProjectileDef) -> Option<f32> {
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
