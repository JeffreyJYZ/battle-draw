//! The Snake's lifecycle hooks (`c3e6031.pretty.js:20845-20872`): spawn init,
//! the stroke-facing re-layout, and the damage and death hooks.

use super::{SUB_CONSTRICT, is_snake, release};
use crate::sim::world::World;

/// Extracted `init` (`:20845-20851`): `link = -1`, `role = 0`, one uniform
/// cooldown draw, then lay the 70-long, wave-7 trail. Appended after every
/// other brush's spawn draws so no other stream moves.
pub fn init(w: &mut World, i: usize) {
    if !is_snake(w, i) {
        return;
    }
    w.units[i].snake.link = -1;
    w.units[i].snake.role = 0;
    w.units[i].cooldown = 0.7 * w.rng.next_f32();
    let (x, y, h, slot_gen) = (
        w.units[i].pos.x,
        w.units[i].pos.y,
        w.units[i].facing,
        w.units[i].generation,
    );
    w.snakes.of(slot_gen, i).lay_out(x, y, h, 70.0, 7.0, 20.0);
}

/// Extracted `faceStroke` (`:20852-20855`): re-lay the trail along the final
/// stroke heading. Called right after [`init`], as `spawnUnit` then the stroke
/// walk do (`:8847-8853`, `:8877`).
pub fn face_stroke(w: &mut World, i: usize) {
    if !is_snake(w, i) {
        return;
    }
    let (x, y, h, slot_gen) = (
        w.units[i].pos.x,
        w.units[i].pos.y,
        w.units[i].facing,
        w.units[i].generation,
    );
    w.snakes.of(slot_gen, i).lay_out(x, y, h, 70.0, 7.0, 20.0);
}

/// Extracted `onDamaged(t,i,e)` (`:20864-20872`): remember a live hostile
/// attacker and aim at it for 6 s. The amount never matters.
pub fn on_damaged(w: &mut World, i: usize, attacker: i32) {
    if attacker < 0 {
        return;
    }
    let a = attacker as usize;
    if a >= w.units.len() || !w.units[a].alive || w.units[a].team == w.units[i].team {
        return;
    }
    w.units[i].snake.last_victim = a as i32;
    w.units[i].snake.aim_gen = w.units[a].generation;
    w.units[i].timer = w.time + 6.0;
}

/// Extracted `onDeath` (`:20856-20863`): release a constricted body, clear the
/// sub-state, and record the trail in the dead FIFO unless it was eaten.
pub fn on_death(w: &mut World, i: usize) {
    if w.units[i].sub_state == SUB_CONSTRICT {
        let link = w.units[i].snake.link;
        let slot_gen = w.units[i].snake.link_gen;
        if super::is_current(w, link, slot_gen) {
            release(w, i, link as usize);
        }
    }
    w.units[i].sub_state = 0;
    if w.units[i].corpse.eaten {
        return;
    }
    let (x, y, girth, role, slot_gen, time) = (
        w.units[i].pos.x,
        w.units[i].pos.y,
        w.units[i].radius,
        w.units[i].snake.role,
        w.units[i].generation,
        w.time,
    );
    w.snakes.died(slot_gen, i, (x, y, girth, role), time);
}
