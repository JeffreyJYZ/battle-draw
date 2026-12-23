//! Projectile identity and owner credit, split from `projectile_step.rs` so
//! the travel step stays under the repo's per-file cap.
//!
//! The bundle dispatches by the projectile's own kind (`P.a.Flame`, `P.a.Arrow`,
//! `c3:6280-6291`); this port mirrors that with explicit per-shot markers
//! ([`Projectile::shuriken`]) where one exists, and a live owner's brush for the
//! flame and arrow, which carry none.

use super::defs::UNIT_DEFS;
use super::projectile::Projectile;
use super::terrain::TerrainKind;
use super::world::World;
use crate::types::Vec2;

/// Does this shot come from the Flamethrower (`c3:6280-6282`)?
pub(super) fn flame(w: &World, p: &Projectile) -> bool {
    let owner = owner_of(w, p);
    owner >= 0 && UNIT_DEFS[w.units[owner as usize].def].name == "Flamethrower"
}

/// Does this shot come from the Archer? The reference dispatches by the
/// projectile's own kind (`P.a.Arrow`); this port stores no kind field, so a
/// live owner's brush is the identity. (`:6399` is the *Shuriken* hit-sound
/// test, not the arrow's: see [`shuriken`].)
pub(super) fn arrow(w: &World, p: &Projectile) -> bool {
    let owner = owner_of(w, p);
    owner >= 0 && UNIT_DEFS[w.units[owner as usize].def].name == "Archer"
}

/// Is this shot a Ninja shuriken?
///
/// The bundle dispatches by the projectile's own `kind` enum (`P.a`,
/// `:12581-12588`); this port mirrors it with the explicit [`Projectile::shuriken`]
/// flag, set only by the shuriken spawn (`:23037-23051`). Never infer it from
/// `penetration`: that is mutable flight state, spent on every hit and halved by
/// deflection, and a fresh default shot starts at 0 too, so a grenade would read
/// as a shuriken. The owner is not the identity either: a shuriken outlives its
/// thrower, so a dead owner must not untag it.
pub fn shuriken(_w: &World, p: &Projectile) -> bool {
    p.shuriken
}

pub(super) fn at_kind(w: &World, p: Vec2, kind: TerrainKind) -> bool {
    w.terrains.iter().any(|t| t.kind == kind && t.contains(p))
}

/// The owner a projectile's hit or blast credits: the extracted
/// `isCurrent(owner, ownerGen)` check (`c3e6031.pretty.js:3615-3616`,
/// `3696-3697`). A unit slot is never reused here, so being alive is the whole
/// test; a grenade dropped by a dying body therefore credits nobody.
pub fn owner_of(w: &World, p: &Projectile) -> i32 {
    if p.owner >= 0 && (p.owner as usize) < w.units.len() && w.units[p.owner as usize].alive {
        p.owner
    } else {
        -1
    }
}
