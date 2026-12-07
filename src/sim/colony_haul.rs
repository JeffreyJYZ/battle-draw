//! Topping up a corpse this colony already claims: how many haulers it wants
//! and whether enough are in flight (`c3e6031.pretty.js:4414-4418`,
//! `:4612-4620`).
//!
//! Split from `colony_pour.rs` so the pour loop and the count stay separate
//! files under the repo's cap.

use super::super::colony::Colony;
use super::super::colony_carry::hauler_count;
use super::super::colony_consts::CORPSE_MASS_FALLBACK;
use super::super::defs::UNIT_DEFS;
use super::super::world::{Unit, World};

/// A corpse this colony already claims that still wants haulers, the `Xt[q] <
/// h` arm of the extracted claim loop (`c3e6031.pretty.js:4613-4620`).
pub(super) fn understaffed(w: &World, colony: &Colony) -> Option<usize> {
    colony.hauls.iter().map(|&(c, _)| c).find(|&c| {
        let u = &w.units[c];
        !u.alive
            && !u.corpse.eaten
            && !u.corpse.gone
            && assigned(colony, c) < hauler_count(corpse_mass(u))
    })
}

/// Haulers already in flight for one body, the extracted `Xt[q]`.
fn assigned(colony: &Colony, corpse: usize) -> u32 {
    colony.hauls.iter().filter(|&&(c, _)| c == corpse).count() as u32
}

/// The extracted `O.c[type].mass`, falling back to `1` as the bank does
/// (`c3e6031.pretty.js:4416`, `:4422`).
fn corpse_mass(u: &Unit) -> f32 {
    UNIT_DEFS
        .get(u.def)
        .and_then(|d| d.mass)
        .unwrap_or(CORPSE_MASS_FALLBACK)
}
