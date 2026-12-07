//! The special effects themselves, one function per extracted behaviour.
//!
//! Numbers come from [`super::specials`]; this module only routes them.

use super::damage;
use super::defs::index_of;
use super::specials::{self, BOAR_HEAL_BELOW, BOAR_HEAL_RATE, SLIME_MAX_SPLIT, ZOMBIE_INFECT};
use super::terrain::BANANA_SLIP;
use super::world::{Projectile, Unit, World, mk_unit};
use crate::types::Vec2;

fn unit_name(w: &World, i: usize) -> String {
    super::defs::UNIT_DEFS[w.units[i].def].name.clone()
}

/// Zombie bite: infect on a hit (extracted `c3e6031:15320`).
///
/// `infection = 1/0` because a zombifying unit sets `turnsWhenKilled`
/// (`11049`), so the timer never reaches zero on its own.
pub fn infect(w: &mut World, target: usize, attacker: usize) {
    if !w.units[target].alive || w.units[target].infection > 0.0 {
        return;
    }
    if w.rng.next_f32() >= ZOMBIE_INFECT {
        return;
    }
    w.units[target].infection = f32::INFINITY;
    w.units[target].infect_team = w.units[attacker].team;
}

/// Raise an infected corpse as a Zombie on the infecting team, then clear it
/// (the extracted lifecycle pass, `c3e6031.pretty.js:6606-6630`).
pub fn raise_if_infected(w: &mut World, i: usize) {
    let (alive, infection, team, pos) = {
        let u = &w.units[i];
        (u.alive, u.infection, u.infect_team, u.pos)
    };
    if alive || infection <= 0.0 {
        return;
    }
    w.units[i].infection = 0.0;
    let mut z = mk_unit(0, team, index_of("Zombie"), pos);
    z.id = w.units.len() as u32;
    w.units.push(z);
}

/// Boar water heal (`c3e6031.pretty.js:1082`, gate `893`): Idle, wet, below 85%.
pub fn water_heal(w: &mut World, i: usize, dt: f32) {
    let (alive, state, hp, max) = {
        let u = &w.units[i];
        (u.alive, u.state, u.hp, u.max_hp)
    };
    if !alive || state != super::state::IDLE || unit_name(w, i) != "Boar" {
        return;
    }
    if hp >= max * BOAR_HEAL_BELOW || !damage::wet(w, i) {
        return;
    }
    w.units[i].hp = (w.units[i].hp + BOAR_HEAL_RATE * dt).min(max);
}

/// Slime split when hurt past half (`c3e6031.pretty.js:18998-19030`): halve HP,
/// mass and radius, spawn the other half, stop after three generations.
pub fn split_slime(w: &mut World, i: usize) {
    let (split, ratio, alive) = {
        let u = &w.units[i];
        (u.split, u.hp_ratio(), u.alive)
    };
    if !alive || ratio >= 0.5 || split >= SLIME_MAX_SPLIT || unit_name(w, i) != "Slime" {
        return;
    }
    let generation = split + 1;
    let hp = w.units[i].hp * 0.5;
    let max = w.units[i].max_hp * 0.5f32.powi(i32::from(generation));
    let radius = w.units[i].radius * std::f32::consts::FRAC_1_SQRT_2;
    let strength = w.units[i].strength * 0.5;
    let team = w.units[i].team;
    let pos = w.units[i].pos;
    let mut child = mk_unit(0, team, index_of("Slime"), pos);
    child.id = w.units.len() as u32;
    child.hp = hp;
    child.max_hp = max;
    child.radius = radius;
    child.strength = strength;
    child.split = generation;
    w.units[i].hp = hp;
    w.units[i].max_hp = max;
    w.units[i].radius = radius;
    w.units[i].strength = strength;
    w.units[i].split = generation;
    w.units.push(child);
}

/// Banana slip: the extracted peel kick stuns 0.9 and reverses velocity
/// (`c3e6031.pretty.js:1075`, `kick(..., k=0.9)`), applied here instead of the
/// old velocity multiply so the stun is real.
pub fn peel_slip(u: &mut Unit) {
    u.stun = u.stun.max(0.9);
    u.vel.x *= BANANA_SLIP;
    u.vel.y *= BANANA_SLIP;
}

/// Grenadier `onDeath` drop (`c3e6031.pretty.js:5092-5124`): 25% chance of a
/// grenade thrown from the body. The fuse is the extracted `life` `0.9 *
/// rng.range(0.85, 1.15)` with a yaw throw `30 * rng.range(0.5, 1)` and 8 bits
/// of scatter; on expiry it blasts `Ee.radius` 50 for `Ee.damage` 125 with a
/// 0.2 falloff floor (`4881-4892`). Extracted `p.bounces = 0`.
pub fn grenadier_death_drop(w: &mut World, i: usize) {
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
            x: yaw.cos() * speed,
            y: yaw.sin() * speed,
        },
        damage: specials::GRENADE_BLAST_DAMAGE,
        team,
        alive: true,
        life: fuse,
        blast: specials::GRENADE_BLAST_RADIUS,
        min_falloff: specials::GRENADE_MIN_FALLOFF,
        bounces: 0,
    });
}

/// One grenade's expiry: the extracted blast, radius 50, damage 125, falloff
/// floor 0.2, no source unit (`c3e6031.pretty.js:11137-11139`). Called from the
/// projectile step when a blast-carrying projectile's `life` runs out.
pub fn grenade_expire(w: &mut World, center: Vec2, damage: f32, min_falloff: f32) {
    let radius = specials::GRENADE_BLAST_RADIUS;
    for k in 0..w.units.len() {
        if !w.units[k].alive {
            continue;
        }
        let dx = w.units[k].pos.x - center.x;
        let dy = w.units[k].pos.y - center.y;
        let d = (dx * dx + dy * dy).sqrt();
        if d <= radius {
            let fall = (1.0 - d / radius).max(min_falloff);
            damage::apply(w, k, damage * fall, -1);
        }
    }
}

/// Extracted blast falloff: `max(minFalloff, 1 - d/r)` with the 0.2 floor
/// (`c3e6031.pretty.js:11137-11139`).
pub fn blast(w: &mut World, center: Vec2, radius: f32, base: f32) {
    for k in 0..w.units.len() {
        if !w.units[k].alive {
            continue;
        }
        let dx = w.units[k].pos.x - center.x;
        let dy = w.units[k].pos.y - center.y;
        let d = (dx * dx + dy * dy).sqrt();
        if d <= radius {
            let fall = (1.0 - d / radius).max(0.2);
            damage::apply(w, k, base * fall, -1);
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
    );
}

#[cfg(test)]
#[path = "specials_apply_tests.rs"]
mod tests;
