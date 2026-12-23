//! Fire: the extracted burn pass (`c3e6031.pretty.js:13679-13727`).
//!
//! ```text
//! for each body with burn[i] > 0:
//!   burn[i] = max(0, burn[i] - dt)
//!   hp[i]  -= m * dt          // m = 18
//!   morale[i] -= w * dt       // w = 1.2, only where morale canBreak
//!   spread: every body within radius[i] + radius[c] + 3 + fireReach
//!           is kindled for f * dt chance, f = 4
//! ```
//!
//! A body is kindled by `I` (`:11062-11083`): if its `flammability` is zero it
//! cannot burn; a wet body does not light unless it is already burning; and the
//! timer becomes `burnTime * rng.range(0.5, 1)`, taking `burnTime` from the
//! definition when it declares one.
//!
//! On first ignition a non-prop body also re-aims its burn wander at its current
//! heading (`c3:11080`, `o.prop || (u.wander[e] = u.heading[e])`); a prop keeps
//! its wander.
//!
//! Ported here because the hill has `flammability 0.35` and `burnTime 8`
//! (`module527.txt:421-422`) and the bundle lets fire kill it: the extracted
//! damage pass drains a burning body's HP, and the hill's death is read from its
//! HP alone (`:4562`). Without this pass a hill could only ever be shot.

use super::damage;
use super::defs::UNIT_DEFS;
use super::morale;
use super::world::World;
use crate::sim::fmath::Det;

/// Extracted HP drain per second while burning, `m = 18`
/// (`c3e6031.pretty.js:13675`).
pub const BURN_HP_PER_SEC: f32 = 18.0;

/// Extracted morale drain per second while burning, `w = 1.2`
/// (`c3e6031.pretty.js:13678`).
pub const BURN_MORALE_PER_SEC: f32 = 1.2;

/// Extracted spread padding, `y = 3` (`c3e6031.pretty.js:13677`): the burn reaches
/// `radius + neighbour radius + 3 + fireReach`.
pub const BURN_REACH: f32 = 3.0;

/// Extracted spread rate, `f = 4` (`c3e6031.pretty.js:13674`): a neighbour is
/// kindled on `4 * dt` of probability per tick.
pub const BURN_SPREAD: f32 = 4.0;

/// The burn duration an ignite gets when the body's definition declares none,
/// the extracted `W.a = 4` (`c3e6031.pretty.js:13674`, passed at `:4426` and
/// `:13724`). A hill overrides it with its own `burnTime 8`.
pub const IGNITE_SECONDS: f32 = 4.0;

/// Extracted kindle jitter, `P = 0.5` (`c3e6031.pretty.js:11061`): the timer is
/// `burnTime * rng.range(P, 1)`.
pub const KINDLE_MIN: f32 = 0.5;

/// One tick of the fire system. Bodies that burn out or run out of HP are left
/// dead for the death pass; a hill's death then stops its colony.
pub fn tick(w: &mut World, dt: f32) {
    let n = w.units.len();
    for i in 0..n {
        if !w.units[i].alive || w.units[i].burning <= 0.0 {
            continue;
        }
        w.units[i].burning = (w.units[i].burning - dt).max(0.0);
        w.units[i].hp -= BURN_HP_PER_SEC * dt;
        w.units[i].hit_at = w.time;
        // Burn drain is not a `T` hit: no jolt impulse (`:11012-11015`).
        w.units[i].anim.fx.hit_pow = 0.0;
        w.units[i].anim.fx.hit_dx = 0.0;
        let block = morale::for_unit(&UNIT_DEFS[w.units[i].def].name);
        if block.can_break {
            w.units[i].morale = (w.units[i].morale - BURN_MORALE_PER_SEC * dt).max(0.0);
        }
        if w.units[i].hp <= 0.0 {
            w.units[i].hp = 0.0;
            w.units[i].alive = false;
            // The burn pass is a death source of its own: the bundle stamps
            // `Fire` before lifecycle records it (`c3e6031.pretty.js:13689`).
            super::records::record_death(w, i, super::kill_log::CAUSE_FIRE, -1);
        }
    }
    // Spread runs off the bodies that were burning at the start of the tick, so a
    // fire cannot leapfrog the whole field inside one tick.
    for i in 0..n {
        if w.units[i].burning <= 0.0 || !w.units[i].alive {
            continue;
        }
        let from = w.units[i].pos;
        let reach = w.units[i].radius + BURN_REACH;
        for j in 0..n {
            if j == i || !w.units[j].alive || w.units[j].burning > 0.0 {
                continue;
            }
            let gap = (w.units[j].pos.x - from.x).det_hypot(w.units[j].pos.y - from.y);
            if gap > reach + w.units[j].radius {
                continue;
            }
            let f = UNIT_DEFS[w.units[j].def].flammability;
            if f > 0.0 && w.rng.next_f32() < BURN_SPREAD * dt * f {
                kindle(w, j, IGNITE_SECONDS);
            }
        }
    }
}

/// Extracted `I` (`c3e6031.pretty.js:11062-11083`): kindle one body for
/// `seconds * rng.range(0.5, 1)`, overridden by the definition's own `burnTime`
/// when it declares one. Returns false when the body cannot burn: no
/// `flammability`, or a wet body that is not already alight.
pub fn kindle(w: &mut World, i: usize, seconds: f32) -> bool {
    let def = &UNIT_DEFS[w.units[i].def];
    if def.flammability <= 0.0 {
        return false;
    }
    // `:11066`: a wet body does not catch unless the fire is already on it.
    if damage::wet(w, i) && w.units[i].burning <= 0.0 {
        return false;
    }
    w.units[i].kindled = true;
    // `void 0 !== o.burnTime && (n = o.burnTime)`: a definition that declares
    // its own burn time wins over the caller's (`:11068`).
    let seconds = if def.burn_time > 0.0 {
        def.burn_time
    } else {
        seconds
    };
    if seconds <= 0.0 {
        return false;
    }
    let timer = seconds * w.rng.range(KINDLE_MIN, 1.0);
    let was = w.units[i].burning;
    if w.units[i].burning < timer {
        w.units[i].burning = timer;
    }
    // Extracted Ignite (`c3e6031.pretty.js:11071-11079`): only a body that was
    // not already burning emits, with its own brush so the switch can pick
    // `scream` or `boar-hit` (`:7542-7549`).
    if was <= 0.0 {
        w.stats.ignitions += 1;
        let who = super::voices::who(&w.units[i]);
        let (x, width) = (w.units[i].pos.x, w.w);
        w.sounds
            .emit_source(crate::audio::Sfx::Ignite, 1.0, x, width, who);
        // `c3:11080`: `o.prop || (u.wander[e] = u.heading[e])` inside the
        // first-ignite branch. A non-prop body re-aims its burn wander at its
        // current heading; a prop keeps its wander. `is_prop` is the port's
        // `o.prop` (`unit_kind.rs:30`) and `facing` is the port's `heading`.
        if !w.units[i].kind.is_prop() {
            w.units[i].wander = w.units[i].facing;
        }
    }
    true
}

#[cfg(test)]
#[path = "fire_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "fire_kindle_wander_tests.rs"]
mod kindle_wander_tests;
