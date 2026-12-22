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

/// Bodies needed for the `amb-march` bed, `A >= 4` (`c3e6031.pretty.js:8630`).
pub const MARCH_MIN: u32 = 4;
/// Bodies needed for `amb-march-crowd`, `A >= 11` (`:8639`).
pub const MARCH_CROWD_MIN: u32 = 11;

/// The heard-march read of one tick: the count `A` and what it switches on.
///
/// Extracted `A` (`:8613-8627`) counts every alive unit whose type is Roman, whose
/// cohort is real (`group >= 0`), and whose cohort is marching but not charging.
/// `marchHeard` (`:8628-8639`) is `A >= 4` and a decoded `amb-march` buffer; this
/// port always synthesises that loop, so the buffer term is constant true. The
/// bundle samples it every 0.25 s from the audio clock (`:7758`, `:8246`); this
/// read is immediate, the only divergence, and it only moves the on/off edge by
/// up to that sampling interval under a 0.6 s fade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct March {
    /// Extracted `A`.
    pub count: u32,
}

impl March {
    /// Count the marching Roman bodies once; a pure read of the world.
    pub fn read(w: &World) -> Self {
        let count = w
            .units
            .iter()
            .filter(|u| u.alive && is_roman(u) && in_marching_cohort(w, u))
            .count() as u32;
        Self { count }
    }

    /// Extracted `marchHeard`: the `amb-march` bed is wanted (`:8629-8637`).
    pub fn heard(self) -> bool {
        self.count >= MARCH_MIN
    }

    /// The two bed targets: `amb-march` at `A >= 4`, `amb-march-crowd` at `A >= 11`
    /// (`:8638-8639`).
    pub fn beds(self) -> (bool, bool) {
        (self.heard(), self.count >= MARCH_CROWD_MIN)
    }

    /// Extracted Roman footstep skip (`:8417-8424`): while the march is heard, a
    /// Roman in a marching, non-charging cohort asks for no step voice at all.
    pub fn skips_step(self, w: &World, i: usize) -> bool {
        self.heard()
            && w.units
                .get(i)
                .is_some_and(|u| is_roman(u) && in_marching_cohort(w, u))
    }
}

/// The bundle's `u.type[i] === Roman` test, on this port's own definition.
fn is_roman(u: &Unit) -> bool {
    Brush::from_name(&UNIT_DEFS[u.def].name) == Brush::Roman
}

/// Extracted `g >= 0 && marching[g] === 1 && charging[g] === 0` (`:8621-8623`).
fn in_marching_cohort(w: &World, u: &Unit) -> bool {
    u.cohort >= 0
        && w.cohorts
            .get(u.cohort as usize)
            .is_some_and(|c| c.marching && !c.charging)
}

#[cfg(test)]
#[path = "voices_tests.rs"]
mod tests;
