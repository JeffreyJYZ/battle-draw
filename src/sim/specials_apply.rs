//! The special effects themselves, one function per extracted behaviour.
//!
//! Numbers come from [`super::specials`]; this module only routes them.

use super::damage;
use super::defs::index_of;
use super::dust::DustKind;
use super::kill_log::CAUSE_BLAST;
use super::specials::{
    self, BOAR_HEAL_BELOW, BOAR_HEAL_PUFF_SIZE, BOAR_HEAL_PUFF_TICKS, BOAR_HEAL_RATE,
    SLIME_MAX_SPLIT, ZOMBIE_INFECT,
};
use super::terrain::BANANA_SLIP;
use super::world::{Projectile, Unit, World, mk_unit};
use crate::sim::fmath::Det;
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
    w.stats.turned += 1;
    let mut z = mk_unit(0, team, index_of("Zombie"), pos);
    z.id = w.units.len() as u32;
    w.units.push(z);
}

/// Boar water heal (`c3e6031.pretty.js:1082`, gate `893-906`): Idle, wet, not
/// frozen, shallower than the deep threshold and below 85% HP; it puffs Dust
/// every 30 ticks, offset by its unit index.
pub fn water_heal(w: &mut World, i: usize, dt: f32) {
    let (alive, state, hp, max, pos) = {
        let u = &w.units[i];
        (u.alive, u.state, u.hp, u.max_hp, u.pos)
    };
    if !alive || state != super::state::IDLE || unit_name(w, i) != "Boar" {
        return;
    }
    if hp >= max * BOAR_HEAL_BELOW {
        return;
    }
    // The outer water pass's guards are `wetAt` and `!frozenAt` (`:850`), and the
    // heal adds `depthAt < 0.75` (`:894`). `depth_at` is already zero under a
    // live ice cell, so a frozen pond heals nothing and a dry dab is no water.
    let depth = w.depth_at(pos);
    if depth < super::terrain_mask::WET_LEVEL || depth >= super::terrain_mask::DEEP_LEVEL {
        return;
    }
    w.units[i].hp = (w.units[i].hp + BOAR_HEAL_RATE * dt).min(max);
    if (w.tick + i as u64) % BOAR_HEAL_PUFF_TICKS == 0 {
        let dx = 4.0 * w.rng.signed();
        let angle = w.rng.next_f32() * std::f32::consts::TAU;
        w.dust.add(
            pos.x + dx,
            pos.y,
            angle,
            BOAR_HEAL_PUFF_SIZE,
            DustKind::Dust,
        );
    }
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
    let max = w.units[i].max_hp * 0.5f32.det_powi(i32::from(generation));
    let radius = w.units[i].radius * std::f32::consts::FRAC_1_SQRT_2;
    let strength = w.units[i].strength * 0.5;
    let team = w.units[i].team;
    let pos = w.units[i].pos;
    // Extracted split sound (`:19023-19029`): `(e * sqrt2) / R.radius` at the
    // surviving body's position, where `e` is the child radius, so the product
    // is the pre-split radius over the definition's. A fresh slime splits at
    // size 1 and each generation is smaller.
    let size = w.units[i].radius / super::defs::UNIT_DEFS[w.units[i].def].radius.max(1e-6);
    let who = super::voices::who(&w.units[i]);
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
    w.sounds
        .emit_source(crate::audio::Sfx::Split, size, pos.x, w.w, who);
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
            x: yaw.det_cos() * speed,
            y: yaw.det_sin() * speed,
        },
        damage: specials::GRENADE_BLAST_DAMAGE,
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

#[cfg(test)]
#[path = "specials_apply_tests.rs"]
mod tests;
