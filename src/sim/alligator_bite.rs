//! The Alligator's Engage bite (`c3e6031.pretty.js:2255-2275`): the shielded
//! source blow, the push, the undead infect, and the 30% jaw grab on a light
//! body. Split from the brain so each file stays under the repo cap.

use super::helpers::untossable;
use super::{
    ATTACK_COOLDOWN, ATTACK_DAMAGE, ATTACK_JITTER, ATTACK_PUSH, ATTACK_STUN, COOLDOWN_JITTER,
    JAWS_CHANCE, JAWS_HOLD, JAWS_MASS_MAX, JAWS_RADIUS_MAX,
};
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::kill_log::CAUSE_BLOW;
use crate::sim::world::World;
use crate::types::Vec2;

/// One bite at the contact target `e`, with `(dx, dy)` the unit direction from
/// the Alligator to it (`e / o`, `n / o` at `:2258`).
pub(super) fn bite(w: &mut World, i: usize, e: usize, dx: f32, dy: f32) {
    // Extracted `c = r.B(t, e)` (`:2259`): a perched body resolves to its tree.
    // This port has no perched unit body (trees are terrain), so `c === e`.
    let (ex, ey, eh, er) = {
        let t = &w.units[e];
        (t.pos.x, t.pos.y, t.facing, t.radius)
    };
    let origin = Vec2 {
        x: ex - eh.det_cos() * er,
        y: ey - eh.det_sin() * er,
    };
    let base = ATTACK_DAMAGE + ATTACK_JITTER * w.rng.signed();
    let m = crate::sim::damage::apply_blast(w, e, base, i as i32, CAUSE_BLOW, origin);
    if w.units[e].hp > 0.0 && w.units[e].stance.climb <= 0.0 {
        crate::sim::explosion::knockback(
            w,
            e,
            Vec2 { x: -dx, y: -dy },
            ATTACK_PUSH * m,
            ATTACK_STUN * m,
        );
    }
    if w.units[i].undead {
        crate::sim::specials_apply::infect(w, e, i, 0.5 * m);
    }
    let (x, width, who) = (w.units[i].pos.x, w.w, crate::sim::voices::who(&w.units[i]));
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.0, x, width, who);
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = ATTACK_COOLDOWN * w.rng.range(COOLDOWN_JITTER.0, COOLDOWN_JITTER.1);
    // Extracted `:2263-2272`: the grab rolls only after every light-body gate.
    if !eligible(w, i, e) || w.rng.next_f32() >= JAWS_CHANCE {
        return;
    }
    let (generation, now) = (w.units[e].generation, w.time);
    let a = &mut w.units[i].alligator;
    a.jaws = e as i32 + 1;
    a.jaws_gen = generation;
    a.jaws_until = now + JAWS_HOLD;
    w.units[e].hurled = true;
    w.units[i].cooldown = w.units[i].cooldown.max(JAWS_HOLD);
}

/// Extracted grab gates (`:2264-2271`): no jaw already held, a living victim
/// not already hurled, `radius <= 10`, `mass <= 2`, not a prop, not
/// `untossable`, and on the ground.
fn eligible(w: &World, i: usize, e: usize) -> bool {
    let v = &w.units[e];
    let def = &UNIT_DEFS[v.def];
    w.units[i].alligator.jaws == 0
        && v.hp > 0.0
        && !v.hurled
        && v.radius <= JAWS_RADIUS_MAX
        && crate::sim::motion::motion_for(v.def).mass <= JAWS_MASS_MAX
        && !v.is_prop()
        && !untossable(&def.name)
        && v.stance.climb <= 0.0
}
