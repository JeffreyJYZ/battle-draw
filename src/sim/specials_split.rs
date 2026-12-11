//! Slime splitting and the banana peel kick, one function per extracted
//! behaviour. Split from [`super::specials_apply`] so both files stay under the
//! repo's per-file cap.

use super::defs::index_of;
use super::specials::SLIME_MAX_SPLIT;
use super::terrain::BANANA_SLIP;
use super::world::{Unit, World, mk_unit};
use crate::sim::fmath::Det;

/// Slime split when hurt past half (`c3e6031.pretty.js:18998-19030`): halve HP,
/// mass and radius, spawn the other half, stop after three generations.
pub fn split_slime(w: &mut World, i: usize) {
    let (split, ratio, alive) = {
        let u = &w.units[i];
        (u.split, u.hp_ratio(), u.alive)
    };
    if !alive
        || ratio >= 0.5
        || split >= SLIME_MAX_SPLIT
        || super::defs::UNIT_DEFS[w.units[i].def].name != "Slime"
    {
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
