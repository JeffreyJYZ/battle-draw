//! Slime splitting and the banana peel kick, one function per extracted
//! behaviour. Split from [`super::specials_apply`] so both files stay under the
//! repo's per-file cap.

use super::defs::{UNIT_DEFS, index_of};
use super::specials::{SLIME_MAX_SPLIT, SLIME_SPLIT_IMPULSE};
use super::terrain::BANANA_SLIP;
use super::world::{Unit, World, mk_unit};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Slime `onDamaged` split (`c3e6031.pretty.js:18982-19030`): any nonlethal
/// blow after `time >= wander` halves HP, mass and radius, spawns the other
/// half one child-radius away, and stops after three generations.
pub fn split_slime(w: &mut World, i: usize) {
    let (split, hp, alive, sub_state, wander, undead) = {
        let u = &w.units[i];
        (
            u.split,
            u.hp,
            u.alive,
            u.sub_state,
            u.wander,
            u.undead || u.skeleton,
        )
    };
    if !alive
        || hp <= 0.0
        || sub_state >= SLIME_MAX_SPLIT
        || w.time < wander
        || undead
        || UNIT_DEFS[w.units[i].def].name != "Slime"
    {
        return;
    }
    let generation = split + 1;
    let new_hp = hp * 0.5;
    // Bundle `maxHp = R.maxHp * 0.5^h` from the *definition's* base (`c3:19012`):
    // compounding the already-halved current max gives 1/64 at generation 3.
    let base = UNIT_DEFS[w.units[i].def].hp;
    let max = base * 0.5f32.det_powi(i32::from(generation));
    let radius = w.units[i].radius * std::f32::consts::FRAC_1_SQRT_2;
    let strength = w.units[i].strength * 0.5;
    let team = w.units[i].team;
    let pos = w.units[i].pos;
    let facing = w.units[i].facing;
    let cohort = w.units[i].cohort;
    let target = w.units[i].target;
    let target_gen = w.units[i].generation;
    // `e = radius*SQRT1_2`, child at the perpendicular `(n, o)` (`c3:18990-18999`).
    let n = -facing.det_sin();
    let o = facing.det_cos();
    let child_pos = Vec2 {
        x: pos.x + n * radius,
        y: pos.y + o * radius,
    };
    let timer = w.time + 0.25 + 0.2 * w.rng.next_f32();
    // Extracted split sound (`:19023-19029`): `(e * sqrt2) / R.radius` at the
    // surviving body's position, where `e` is the child radius, so the product
    // is the pre-split radius over the definition's. A fresh slime splits at
    // size 1 and each generation is smaller.
    let size = w.units[i].radius / UNIT_DEFS[w.units[i].def].radius.max(1e-6);
    let who = super::voices::who(&w.units[i]);
    let mut child = mk_unit(0, team, index_of("Slime"), child_pos);
    child.id = w.units.len() as u32;
    child.hp = new_hp;
    child.max_hp = max;
    child.radius = radius;
    child.strength = strength;
    child.split = generation;
    child.facing = facing;
    child.cohort = cohort;
    child.target = target;
    child.generation = target_gen;
    set_split_state(&mut child, w.time, timer);
    child.vel = Vec2 {
        x: n * SLIME_SPLIT_IMPULSE,
        y: o * SLIME_SPLIT_IMPULSE,
    };
    set_split_state(&mut w.units[i], w.time, timer);
    w.units[i].hp = new_hp;
    w.units[i].max_hp = max;
    w.units[i].radius = radius;
    w.units[i].strength = strength;
    w.units[i].split = generation;
    w.units[i].vel = Vec2 {
        x: -n * SLIME_SPLIT_IMPULSE,
        y: -o * SLIME_SPLIT_IMPULSE,
    };
    if cohort >= 0 {
        w.join_cohort(cohort, team);
    }
    w.units.push(child);
    w.sounds
        .emit_source(crate::audio::Sfx::Split, size, pos.x, w.w, who);
}

/// The per-body state both halves take at the split (`c3:19014-19022`):
/// `wander = time + 0.25`, next hop `timer`, and a full flash.
fn set_split_state(u: &mut Unit, time: f32, timer: f32) {
    u.wander = time + 0.25;
    u.slime.next_hop = timer;
    u.slime.hop_start = -1.0;
    u.slime.leaping = false;
    u.flash = 1.0;
}

/// Banana slip: the extracted peel kick stuns 0.9 and reverses velocity
/// (`c3e6031.pretty.js:1075`, `kick(..., k=0.9)`), applied here instead of the
/// old velocity multiply so the stun is real.
pub fn peel_slip(u: &mut Unit) {
    u.stun = u.stun.max(0.9);
    u.vel.x *= BANANA_SLIP;
    u.vel.y *= BANANA_SLIP;
}
