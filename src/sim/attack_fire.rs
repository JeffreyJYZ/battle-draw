//! The ranged shot itself, split from [`super::attack`] so both stay under the
//! repo's per-file cap.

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
/// if ammo == 0: reload = reloadTime * rng.range(0.9, 1.15)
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
        let reload = p.reload();
        if reload > 0.0 {
            w.units[i].reload = reload * w.rng.range(0.9, 1.15);
        } else {
            w.units[i].ammo = p.magazine();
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
    let scale = p.spread_scale(morale, moving, walk);
    let angle = aim + w.rng.tri() * p.spread() * scale;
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
    let dist = (to.x - from.x).det_hypot(to.y - from.y);
    let speed = p.speed_at(dist);
    let (shot, jitter) =
        super::projectile_def::shot_damage(&def.name, p, def.damage_per_hit, def.damage_jitter);
    let damage = shot + w.rng.signed() * jitter;
    let life = p.life_for(def.attack_range.unwrap_or(200.0), dist);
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
    });
    // Extracted shot noise (`c3:11493`): 0.4 into the noise layer at the shooter.
    w.records.fear.splat_noise(from.x, from.y, 0.4, p.noise());
    let who = super::voices::who(&w.units[i]);
    // Extracted launch sound: `Shot` for a gun (`:11496`), but the Archer's own
    // brain emits `Bow` at size 1 (`:22398`). They are different reference names
    // with different rows, so an arrow must not play the rifle preset.
    let launch = if def.name == "Archer" {
        crate::audio::Sfx::Bow
    } else {
        crate::audio::Sfx::Launch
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

/// The drawn muzzle of a ranged brush, in body radii: forward distance along
/// the aim, and height above the feet (negative is up, the painter's frame).
///
/// The sim owns this offset because the sim owns the projectile position: the
/// same `pos` is drawn and collides, and the snapshot carries no owner for the
/// painter to find a muzzle from. Forward is the foremost point of the
/// brush's weapon layer in `assets/data/unit-geometry.json` (the rifle tip,
/// the bow front, the bomb, the staff orb), and height is the hand the weapon
/// pivots on (`HAND.y` -0.795 in the painter's frame): every held weapon sits
/// at that height, so a flat shot's path stays inside the target's hit circle
/// (centred on its feet, one radius across) instead of passing a full weapon
/// height over it. Two exceptions are measured, not guessed: a prone Sniper's
/// rifle lies at its drawn tip height, and a Mage's orb rides 2.7 radii up,
/// which would put a plasma bolt's whole path outside every hit circle, so
/// its forward distance is the orb's and its height is the hand's. A brush
/// with no drawn weapon layer (the Flamethrower) keeps the extracted 1.6.
fn muzzle_offset(name: &str, prone: bool) -> (f32, f32) {
    match name {
        "Soldier" => (1.61, -0.80),
        "Sniper" if prone => (2.39, -0.44),
        "Sniper" => (1.89, -0.75),
        "Archer" => (1.95, -0.80),
        "Grenadier" => (1.18, -0.81),
        "Mage" => (1.35, -0.80),
        _ => (1.6, -0.80),
    }
}

/// The extracted shortest angular difference `r.b` (`c3e6031.pretty.js:380`).
fn angle_diff(a: f32, b: f32) -> f32 {
    (a - b + std::f32::consts::PI).det_rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

#[cfg(test)]
#[path = "attack_fire_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "attack_fire_muzzle_tests.rs"]
mod muzzle_tests;
