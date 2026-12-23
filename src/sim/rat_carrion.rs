//! The Rat's carrion search, orbit and bite (`c3e6031.pretty.js:13918-13990`),
//! adapted from the bundle's ghost carrion list onto this port's dead-unit
//! corpses.

use super::{BITE_COOLDOWN, ORBIT_SPEED, WANDER_SCALE, set_state, walk};
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `o = 250` (`:13924`): the carrion search radius.
pub(super) const SEARCH: f32 = 250.0;
/// Extracted `+ 3` (`:13937`): the mouth reach pad over both radii.
pub(super) const REACH_PAD: f32 = 3.0;
/// Extracted `c - 2` (`:13943-13944`): the orbit inset inside that reach.
pub(super) const ORBIT_INSET: f32 = 2.0;
/// Extracted `hp + 1.5` capped at `maxHp` (`:13960`).
pub(super) const HEAL: f32 = 1.5;
/// Extracted `0.25` (`:13963`): the Strike roll on a bite.
pub(super) const STRIKE_CHANCE: f32 = 0.25;
/// Extracted `0.5` (`:13967`): the Strike size on a bite, at the carrion.
pub(super) const STRIKE_SIZE: f32 = 0.5;
/// Extracted `x.c = 0.3` (module 547, `:15396`, read at `:15502` and `:27633`):
/// a body starts with `0.3 * radius * radius` meat units.
pub(super) const MEAT_PER_RADIUS2: f32 = 0.3;

/// The extracted `R(t,s)` carrion filter (`:14119-14128`) adapted: a dead body
/// on the ground that no colony claimed, nothing raised, and with meat left.
///
/// The bundle also requires `z < 4` and `scavenged || kept`. This port keeps `z`
/// but has no `scavenged`/`kept` flags: `kept` is set for every corpse lying
/// `0.7 s` (`:18360`, `:15522`), so treating every eligible corpse as carrion is
/// the `kept` arm after that delay, with the delay itself not stored.
pub(super) fn is_carrion(u: &crate::sim::world::Unit) -> bool {
    !u.alive
        && u.z < 4.0
        && u.corpse.meat > 0.0
        && !u.corpse.eaten
        && !u.corpse.gone
        && !u.corpse.raised
        && u.corpse.claimed_by == 0
}

/// The extracted carrion branch (`:13918-13990`). Returns true when it handled
/// the body (found carrion), false when there was none.
pub(super) fn run(w: &mut World, i: usize, goal: &mut Vec2) -> bool {
    let p = w.units[i].pos;
    let mut best: Option<usize> = None;
    let mut best_d = SEARCH;
    for (k, u) in w.units.iter().enumerate() {
        if !is_carrion(u) {
            continue;
        }
        let d = (u.pos.x - p.x).det_hypot(u.pos.y - p.y);
        if d < best_d {
            best_d = d;
            best = Some(k);
        }
    }
    let Some(s) = best else {
        return false;
    };
    let l = w.units[s].pos.x - p.x;
    let d = w.units[s].pos.y - p.y;
    let reach = w.units[s].radius + w.units[i].radius + REACH_PAD;
    if best_d > reach {
        set_state(w, i, state::ADVANCE);
        // Orbit goal at `c - 2`, angled from the carrion back toward the Rat
        // plus the wander offset.
        let a = (-d).det_atan2(-l) + w.units[i].wander * WANDER_SCALE;
        let tx = w.units[s].pos.x + a.det_cos() * (reach - ORBIT_INSET) - p.x;
        let ty = w.units[s].pos.y + a.det_sin() * (reach - ORBIT_INSET) - p.y;
        let g = tx.det_hypot(ty).max(0.001);
        let speed = walk(w, i) * ORBIT_SPEED;
        *goal = Vec2 {
            x: (tx / g) * speed,
            y: (ty / g) * speed,
        };
        return true;
    }
    // Close enough: Engage, clear the goal and face the carrion.
    set_state(w, i, state::ENGAGE);
    *goal = Vec2 { x: 0.0, y: 0.0 };
    w.units[i].facing = d.det_atan2(l);
    if w.units[i].cooldown > 0.0 {
        return true;
    }
    bite(w, i, s);
    true
}

/// The bite arm (`:13959-13970`): one meat unit off, eaten at zero, `+1.5` HP,
/// the attack pose, the `M*rng.range(0.8,1.25)` cooldown and the 25% Strike.
fn bite(w: &mut World, i: usize, s: usize) {
    let radius = w.units[s].radius;
    // One bundle meat unit out of the body's `0.3*r^2` total, as a fraction of
    // this port's 0..1 remaining-meat field.
    let bite = if radius > 0.0 {
        1.0 / (MEAT_PER_RADIUS2 * radius * radius)
    } else {
        1.0
    };
    let meat = (w.units[s].corpse.meat - bite).max(0.0);
    w.units[s].corpse.meat = meat;
    if meat <= 0.0 {
        w.units[s].corpse.eaten = true;
    }
    w.units[i].hp = (w.units[i].hp + HEAL).min(w.units[i].max_hp);
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = BITE_COOLDOWN * w.rng.range(0.8, 1.25);
    let roll = w.rng.next_f32();
    if roll < STRIKE_CHANCE {
        let x = w.units[s].pos.x;
        let who = crate::sim::voices::who(&w.units[i]);
        w.sounds
            .emit_source(crate::audio::Sfx::MeleeHit, STRIKE_SIZE, x, w.w, who);
    }
}
