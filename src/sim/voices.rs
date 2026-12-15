//! Filling the audio ring's `who` slot from a unit, and the magnitude each
//! reaction sound carries.
//!
//! The reference emits `u.type[i]` with every sound (`c3e6031.pretty.js:11021`,
//! `23231`, `11496`), and the audio switch branches on it (`:7499-7640`). This
//! port's unit already carries its brush as `def` and its extracted kind, so the
//! bridge is one read per emitted event.

use super::defs::UNIT_DEFS;
use super::world::{Unit, World};
use crate::audio::{Brush, FlameBed, MAX_FLAME_BEDS, Sfx, Who};

/// Extracted size reference `X.b` (`:6634`, module 410's export `b`): the
/// divisor that turns a body radius into a sound magnitude. A death passes
/// `radius / 9` (`:6634`), and the reference's ignition uses the same divisor.
pub const SOUND_RADIUS: f32 = 9.0;

/// The source identity of `u`: brush by definition name, the `prop` and
/// `undead` branches, and no water (a step sets it from the terrain).
///
/// The bundle's sound switch resolves `b = c.c[e].risenFrom ?? e` before every
/// brush-conditional arm (`c3e6031.pretty.js:7446`), so a risen unit is voiced
/// as its corpse brush while `y = j(e)` (`:7451`) still carries the undead flag.
/// A template risen unit's `def` is the Zombie type, so resolve back through
/// `risen_from` to the base; a keep-kind risen already stores the base as `def`.
pub fn who(u: &Unit) -> Who {
    let base = u.risen_from.unwrap_or(u.def);
    Who {
        brush: Brush::from_name(&UNIT_DEFS[base].name),
        prop: u.is_prop(),
        undead: u.extracted_undead(),
        wet: false,
    }
}

/// Queue a hit's reaction sound: `Death` when it killed, `Hurt` otherwise, both
/// from the victim's brush (`:11019-11021`).
///
/// `fraction` is the reference's `M / maxHp` (`:11021`): the arm turns it into
/// gain (`min(1.2, 0.7 + 2n)`) and into the quiet-hit drop under `0.4`
/// (`src/audio/route/arms.rs`), so a scratch and a near-kill no longer share a
/// level. A lethal hit takes `radius / X.b` instead (`:6634`), which gives the
/// death arm its size-scaled gain and rate.
pub fn hit(w: &mut World, target: usize, lethal: bool, fraction: f32) {
    let u = &w.units[target];
    let (who, x, radius, width) = (who(u), u.pos.x, u.radius, w.w);
    let (sfx, size) = if lethal {
        (Sfx::Death, radius / SOUND_RADIUS)
    } else {
        (Sfx::Hurt, fraction)
    };
    w.sounds.emit_source(sfx, size, x, width, who);
}

/// Extracted Alligator `onDamaged` (`c3e6031.pretty.js:2170-2184`): a gator hit
/// by an enemy while it keeps at least 20% of its health raises `Charge` at
/// size 1, which routes to `gator-hiss`. No other brush's damage hook names a
/// Charge, so every other victim stays silent here.
pub fn damaged(w: &mut World, target: usize, attacker: i32, dmg: f32) {
    if attacker < 0 {
        return;
    }
    let a = attacker as usize;
    if a >= w.units.len() || !w.units[a].alive {
        return;
    }
    let u = &w.units[target];
    if Brush::from_name(&UNIT_DEFS[u.def].name) != Brush::Alligator {
        return;
    }
    if w.units[a].team == u.team {
        return;
    }
    if u.hp - dmg < 0.2 * u.max_hp.max(1.0) {
        return;
    }
    let (x, width, who) = (u.pos.x, w.w, who(u));
    w.sounds.emit_source(Sfx::Charge, 1.0, x, width, who);
}

/// The held flame beds this tick: one per live Flamethrower whose attack pose is
/// above zero, in unit order, capped at four (`c3e6031.pretty.js:8298-8373`,
/// guard `:8317-8322`). A pure read: no rng, no unit write, so the battle digest
/// is unchanged by the audio bed.
pub fn flame_beds(w: &World) -> ([FlameBed; MAX_FLAME_BEDS], usize) {
    let mut out = [FlameBed::default(); MAX_FLAME_BEDS];
    let mut n = 0;
    for u in &w.units {
        if n == MAX_FLAME_BEDS {
            break;
        }
        if u.alive && u.stance.attack > 0.0 && UNIT_DEFS[u.def].name == "Flamethrower" {
            out[n] = FlameBed {
                owner: u.id,
                x: u.pos.x,
            };
            n += 1;
        }
    }
    (out, n)
}
