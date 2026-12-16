//! Plague, the module the extraction calls `d = n(489)`.
//!
//! The bundle's `T` damage applier carries the branch
//! `o >= 0 && Object(d.e)(u, o, t.time) && (n *= d.c)`
//! (`c3e6031.pretty.js:10990-11027`). `d.c` is that module's exported `y = 0.7`
//! (`:12423`, `:12452`) and `d.e` is its exported `R()`, the onset predicate
//! `plague > 0 && time - plagueAt >= d` (`:12501`, `d = 4`). So the branch is a
//! **30% damage penalty on a plague carrier past its 4 s onset**, not a buff.
//!
//! The earlier port read the same branch as an attacker buff and shipped
//! `ATTACKER_BUFF = 1.2` on every attack, which is both the wrong sign and the
//! wrong scope. That constant is gone; this module replaced it.
//!
//! Carrier state lives on the unit (`Unit::plague`, `Unit::plague_at`,
//! `Unit::plague_free`, `Unit::burning`) and is ticked by [`tick`].

use super::defs::UNIT_DEFS;
use super::world::World;

/// Extracted `d`: the onset delay before a plague starts biting
/// (`c3e6031.pretty.js:12456`, `const d = 4`).
pub const ONSET: f32 = 4.0;

/// Extracted `f`: the infection duration the onset is added to
/// (`c3e6031.pretty.js:12457`, `const f = 24`).
pub const DURATION: f32 = 24.0;

/// Extracted `m`: duration jitter, applied as `rng.range(1 - m, 1 + m)`
/// (`c3e6031.pretty.js:12458`, `const m = 0.3`).
pub const DURATION_JITTER: f32 = 0.3;

/// The module's `d.c` export: the damage multiplier a carrier past onset takes
/// (`c3e6031.pretty.js:12452`, `y = 0.7`).
pub const DAMAGE_MULT: f32 = 0.7;

/// Extracted `w = 2`: HP drained per second past onset (`:12449`).
pub const HP_DRAIN: f32 = 2.0;

/// Extracted `x = 0.05`: morale drained per second past onset (`:12450`).
pub const MORALE_DRAIN: f32 = 0.05;

/// Extracted `k = 0.25` past onset, and `k * A` with `A = 0.5` before it
/// (`c3e6031.pretty.js:12444`, `:12501-12502`).
pub const SPREAD_PAST_ONSET: f32 = 0.25;
pub const SPREAD_BEFORE: f32 = 0.125;

/// Extracted `S = 0.15` (`c3:12457`): declared carriers spread at this rate
/// from the first tick; they never pay the onset or the `k * A` reduction.
pub const CARRIER_SPREAD: f32 = 0.15;

/// The rate a declared carrier uses, exposed for the production gate test.
pub fn carrier_spread_rate() -> f32 {
    CARRIER_SPREAD
}

/// The rate the extracted `N()` passes to `I()` (`c3:12493`, `:12504`): a
/// carrier's `S`, otherwise `k` past onset and `k*A` before it.
pub(super) fn spread_rate(carrier: bool, onset: bool) -> f32 {
    if carrier {
        CARRIER_SPREAD
    } else if onset {
        SPREAD_PAST_ONSET
    } else {
        SPREAD_BEFORE
    }
}

/// Extracted `M = 3`: the contact radius a carrier spreads within (`:12454`).
pub const SPREAD_RADIUS: f32 = 3.0;

/// Extracted `R()`, exported as `d.e`: past onset once infected for [`ONSET`].
pub fn past_onset(w: &World, i: usize) -> bool {
    let u = &w.units[i];
    u.plague > 0.0 && w.time - u.plague_at >= ONSET
}

/// Extracted `T(u, i)`: whether a unit can catch the plague. Immune while
/// already infected, once recovered, and for the undead, props and declared
/// carriers (`c3e6031.pretty.js:12466-12473`).
pub fn infectable(w: &World, i: usize) -> bool {
    let u = &w.units[i];
    let def = &UNIT_DEFS[u.def];
    // The extracted immunity list names props directly (`:12466-12473`).
    u.plague <= 0.0
        && !u.plague_free
        && !def.plague_carrier
        && !u.extracted_undead()
        && !u.is_prop()
}

/// Extracted `L(u, i)`: start an infection, `4 + 24 * rng.range(0.7, 1.3)`
/// seconds long, stamped at the current time (`c3e6031.pretty.js:12479-12483`).
pub fn infect(w: &mut World, i: usize) -> bool {
    if !infectable(w, i) {
        return false;
    }
    let scale = w.rng.range(1.0 - DURATION_JITTER, 1.0 + DURATION_JITTER);
    let u = &mut w.units[i];
    u.plague = ONSET + DURATION * scale;
    u.plague_at = w.time;
    u.plague_free = false;
    w.stats.infections += 1;
    true
}

/// The extracted plague system pass, `N(t)` (`c3e6031.pretty.js:12488-12530`):
/// burn suppresses it, the timer drains, recovery sets `plagueFree`, and past
/// onset it drains HP and morale while staying contagious at the higher rate.
pub fn tick(w: &mut World, dt: f32) {
    let n = w.units.len();
    for i in 0..n {
        if w.units[i].alive && w.units[i].plague > 0.0 && w.units[i].burning > 0.0 {
            // `if (u.burn[i] > 0) { plague = 0; continue }` (`:12494-12497`).
            w.units[i].plague = 0.0;
        }
    }
    for i in 0..n {
        if !w.units[i].alive || w.units[i].hp <= 0.0 {
            continue;
        }
        let carrier = UNIT_DEFS[w.units[i].def].plague_carrier;
        if !carrier && w.units[i].plague <= 0.0 {
            continue;
        }
        if !carrier {
            w.units[i].plague -= dt;
            if w.units[i].plague <= 0.0 {
                w.units[i].plague = 0.0;
                w.units[i].plague_free = true;
                continue;
            }
        }
        let onset = past_onset(w, i);
        if onset && !carrier {
            w.units[i].hp = (w.units[i].hp - HP_DRAIN * dt).max(0.0);
            // Extracted `n.morale.canBreak` guard (`c3:12508-12509`): a victim
            // whose own block cannot break keeps its morale through the plague.
            if super::morale::for_unit(&UNIT_DEFS[w.units[i].def].name).can_break {
                w.units[i].morale = (w.units[i].morale - MORALE_DRAIN * dt).max(0.0);
            }
            // `e - coughAt > O && rng < E*dt && P(t, i)` (`:12510`).
            super::plague_cough::maybe(w, i, dt);
            if w.units[i].hp <= 0.0 {
                w.units[i].alive = false;
                w.units[i].hp = 0.0;
                // The infection drain is a death source of its own: the bundle
                // stamps `Plague` before lifecycle records it (`c3:12507`).
                super::records::record_death(w, i, super::kill_log::CAUSE_PLAGUE, -1);
            }
        }
        spread(w, i, SPREAD_RADIUS, spread_rate(carrier, onset) * dt);
    }
}

/// Extracted `I(t, i, radius, chance)`: every infectable neighbour inside
/// `radius + both body radii` catches it on a roll (`c3e6031.pretty.js:12522-12536`).
/// The cough's `I(t, i, 16, 0.25)` uses the same helper at a bigger radius.
pub(super) fn spread(w: &mut World, i: usize, radius: f32, chance: f32) {
    let x = w.units[i].pos.x;
    let y = w.units[i].pos.y;
    let r = w.units[i].radius;
    let mut hit: Vec<usize> = Vec::new();
    for k in 0..w.units.len() {
        if k == i || w.units[k].hp <= 0.0 {
            continue;
        }
        let reach = r + w.units[k].radius + radius;
        let dx = w.units[k].pos.x - x;
        let dy = w.units[k].pos.y - y;
        if dx * dx + dy * dy > reach * reach {
            continue;
        }
        if infectable(w, k) {
            hit.push(k);
        }
    }
    for k in hit {
        if w.rng.next_f32() < chance {
            infect(w, k);
        }
    }
}

#[cfg(test)]
#[path = "plague_tests.rs"]
mod tests;
