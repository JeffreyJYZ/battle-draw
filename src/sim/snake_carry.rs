//! The Snake's carry hook (`c3e6031.pretty.js:20982-21036`): track the trail
//! every tick, then pull a constricted body in and swallow it at the end.

use super::CARRY_Z;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn run(w: &mut World, i: usize) {
    let (x, y, h, slot_gen) = (
        w.units[i].pos.x,
        w.units[i].pos.y,
        w.units[i].facing,
        w.units[i].generation,
    );
    w.snakes.of(slot_gen, i).track(x, y, h);
    if w.units[i].sub_state != super::SUB_CONSTRICT {
        return;
    }
    let link = w.units[i].snake.link;
    let link_gen = w.units[i].snake.link_gen;
    let e = if super::is_current(w, link, link_gen) && w.units[link as usize].hp > 0.0 {
        Some(link as usize)
    } else {
        None
    };
    if e.is_none() || w.units[i].hp <= 0.0 || w.units[i].hurled || w.units[i].airborne() {
        if let Some(e) = e {
            super::release(w, i, e);
        }
        w.units[i].sub_state = 0;
        return;
    }
    let e = e.unwrap();
    let n = ((w.time - w.units[i].snake.link_at) / 0.8).min(1.0);
    let attacker = w.units[i].radius;
    let aim = w.units[i].snake.aim_y;
    w.units[e].radius = aim * (1.0 - 0.6 * n);
    w.units[e].pos.x =
        w.units[i].pos.x + h.cos() * (attacker + w.units[e].radius) * (1.0 - 0.6 * n);
    w.units[e].pos.y =
        w.units[i].pos.y + h.sin() * (attacker + w.units[e].radius) * (1.0 - 0.6 * n) + 1.0;
    w.units[e].z = CARRY_Z;
    w.units[e].vel = Vec2 { x: 0.0, y: 0.0 };
    w.units[e].anim.fx.spin = 0.0;
    w.units[e].stun = w.units[e].stun.max(0.3);
    if n < 1.0 {
        return;
    }
    super::bite_impl::swallow(w, i, e);
    w.units[i].sub_state = 0;
}
