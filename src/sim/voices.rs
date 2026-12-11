//! Filling the audio ring's `who` slot from a unit, and the magnitude each
//! reaction sound carries.
//!
//! The reference emits `u.type[i]` with every sound (`c3e6031.pretty.js:11021`,
//! `23231`, `11496`), and the audio switch branches on it (`:7499-7640`). This
//! port's unit already carries its brush as `def` and its extracted kind, so the
//! bridge is one read per emitted event.

use super::defs::UNIT_DEFS;
use super::world::{Unit, World};
use crate::audio::{Brush, Sfx, Who};

/// Extracted size reference `X.b` (`:6634`, module 410's export `b`): the
/// divisor that turns a body radius into a sound magnitude. A death passes
/// `radius / 9` (`:6634`), and the reference's ignition uses the same divisor.
pub const SOUND_RADIUS: f32 = 9.0;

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
