//! Filling the audio ring's `who` slot from a unit.
//!
//! The reference emits `u.type[i]` with every sound (`c3e6031.pretty.js:11021`,
//! `23231`, `11496`), and the audio switch branches on it (`:7499-7640`). This
//! port's unit already carries its brush as `def` and its extracted kind, so the
//! bridge is one read per emitted event.

use super::defs::UNIT_DEFS;
use super::world::{Unit, World};
use crate::audio::{Brush, Sfx, Who};

/// The source identity of `u`: brush by definition name, the `prop` and
/// `undead` branches, and no water (a step sets it from the terrain).
pub fn who(u: &Unit) -> Who {
    Who {
        brush: Brush::from_name(&UNIT_DEFS[u.def].name),
        prop: u.is_prop(),
        undead: u.extracted_undead(),
        wet: false,
    }
}

/// Queue a hit's reaction sound: `Death` when it killed, `Hurt` otherwise, both
/// from the victim's brush (`:11019-11021`).
pub fn hit(w: &mut World, target: usize, lethal: bool) {
    let who = who(&w.units[target]);
    let (x, width) = (w.units[target].pos.x, w.w);
    let sfx = if lethal { Sfx::Death } else { Sfx::Hurt };
    w.sounds.emit_source(sfx, 1.0, x, width, who);
}
