//! The Snake's bite, constrict arm and the swallow helper
//! (`c3e6031.pretty.js:20911-20960`, `:21014-21035`, module 508 `c`).

use super::{MAX_RADIUS, RADIUS_GROWTH, SUB_CONSTRICT, clear_perch, size_ratio};
use crate::sim::damage;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::explosion;
use crate::sim::snake_body::MAX_LENGTH;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `:20912-20959`: the attack pose and cooldown, the side flip, the
/// bite damage `14 * j`, and either the constrict arm or the pushed blow.
pub(super) fn bite(w: &mut World, i: usize, e: usize) {
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = 0.7 * w.rng.range(0.85, 1.15);
    let slot_gen = w.units[i].generation;
    {
        let body = w.snakes.of(slot_gen, i);
        body.sidle = -body.sidle;
    }
    let j = size_ratio(w, i);
    let n = 14.0 * j;
    let soft = w.units[e].hp <= 0.35 * w.units[e].max_hp || w.units[e].hp <= n;
    if soft && eligible(w, i, e) {
        w.units[i].sub_state = SUB_CONSTRICT;
        w.units[i].snake.link = e as i32;
        w.units[i].snake.link_gen = w.units[e].generation;
        w.units[i].snake.link_at = w.time;
        w.units[i].snake.aim_y = w.units[e].radius;
        w.units[e].hurled = true;
        clear_perch(w, e);
        return;
    }
    // `c.B(t,e)` resolves to `e`: no unit can perch on another body here.
    let dx = w.units[e].pos.x - w.units[i].pos.x;
    let dy = w.units[e].pos.y - w.units[i].pos.y;
    let d = dx.hypot(dy);
    let d = if d == 0.0 { 1.0 } else { d };
    let f = damage::apply(w, e, n, i as i32);
    explosion::knockback(
        w,
        e,
        Vec2 {
            x: dx / d,
            y: dy / d,
        },
        40.0 * f,
        0.1,
    );
    let (x, width, who) = (w.units[i].pos.x, w.w, crate::sim::voices::who(&w.units[i]));
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, j, x, width, who);
}

/// Extracted eligible predicate (`:20921-20935`).
fn eligible(w: &World, i: usize, e: usize) -> bool {
    let v = &w.units[e];
    let def = &UNIT_DEFS[v.def];
    v.alive
        && v.hp > 0.0
        && !v.hurled
        && def.name != "Snake"
        && v.radius <= 1.9 * w.units[i].radius
        && !v.is_prop()
        && !super::super::alligator::untossable(&def.name)
        && v.stance.climb <= 0.0
        && !v.airborne()
}

/// Extracted `y.c` (`:13646-13658`): the swallow's side effects, then lethal
/// damage. `eaten` is this port's `corpse.eaten`.
pub(super) fn swallow_victim(w: &mut World, i: usize, e: usize) {
    if w.units[e].burning > 0.0 {
        super::super::fire::kindle(w, e, 4.0);
    }
    if w.units[e].undead || w.units[e].infection > 0.0 {
        super::super::specials_apply::infect(w, e, i, 1.0);
    }
    if w.units[e].plague > 0.0 || UNIT_DEFS[w.units[e].def].plague_carrier {
        super::super::plague::infect(w, e);
    }
    w.units[e].hurled = false;
    w.units[e].infection = 0.0;
    w.units[e].corpse.eaten = true;
    let hp = w.units[e].hp;
    damage::apply(w, e, hp + 1000.0, i as i32);
    w.units[e].hp = w.units[e].hp.min(0.0);
}

/// Extracted `:21014-21033`: grow the trail, max HP and radius, record the meal.
pub(super) fn swallow(w: &mut World, i: usize, e: usize) {
    let victim_max = w.units[e].max_hp;
    let slot_gen = w.units[i].generation;
    {
        let body = w.snakes.of(slot_gen, i);
        body.length = MAX_LENGTH.min(body.length + 12.0 + 0.15 * victim_max);
    }
    let gain = 0.5 * victim_max;
    w.units[i].max_hp += gain;
    w.units[i].hp = w.units[i].max_hp.min(w.units[i].hp + gain);
    let old = w.units[i].radius;
    let cap = 3.0 * UNIT_DEFS[w.units[i].def].radius;
    w.units[i].radius = cap
        .min(MAX_RADIUS)
        .min(old * (1.04 + victim_max * RADIUS_GROWTH));
    // `u.mass[i] += 0.3 * u.mass[e]` has no per-unit mass field here; mass is a
    // definition property (`motion_for`), so it is not changed.
    let size = 0.9f32.min((UNIT_DEFS[w.units[e].def].radius / w.units[i].radius) * 0.6);
    let time = w.time;
    w.snakes.of(slot_gen, i).swallowed(time, size);
    swallow_victim(w, i, e);
}
