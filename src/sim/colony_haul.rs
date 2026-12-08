//! Topping up a corpse this colony already claims: how many haulers it wants
//! and whether enough are in flight (`c3e6031.pretty.js:4414-4418`,
//! `:4612-4620`).
//!
//! Split from `colony_pour.rs` so the pour loop and the count stay separate
//! files under the repo's cap.

use super::super::colony::Colony;
use super::super::colony_carry::wanted;
use super::super::world::World;

/// A corpse this colony already claims that still wants haulers, the `Xt[q] <
/// h` arm of the extracted claim loop (`c3e6031.pretty.js:4613-4620`).
pub(super) fn understaffed(w: &World, colony: &Colony) -> Option<usize> {
    colony.hauls.iter().map(|&(c, _)| c).find(|&c| {
        let u = &w.units[c];
        !u.alive && !u.corpse.eaten && !u.corpse.gone && assigned(colony, c) < wanted(w, c)
    })
}

/// Haulers already in flight for one body, the extracted `Xt[q]`.
fn assigned(colony: &Colony, corpse: usize) -> u32 {
    colony.hauls.iter().filter(|&&(c, _)| c == corpse).count() as u32
}
