//! Who a queued sound came from: the reference ring's `who` slot.
//!
//! The bundle's ring stores one `who` per event (`c3e6031.pretty.js:11650-11677`,
//! `who[c] = r` from `emit`'s fifth argument), and every brush-conditional arm of
//! the sound switch (`:7499-7640`) branches on it. [`Brush`] is that unit type
//! (`h.e`, `:10651-10704`) reduced to the members this port can spawn; [`Who`]
//! adds the two classifications the switch also reads, `prop` (`T(e)`,
//! `:7409-7415`) and `undead` (`j(e)`, `:7401-7408`), plus whether the body is
//! standing in water, which picks the `wade` footstep (`:8425-8438`).

/// The bundle's unit type (`h.e`, `:10651-10704`), reduced to this port's brushes
/// plus the members the cited sound arms name.
#[allow(dead_code)] // a vocabulary wider than what this port spawns
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brush {
    Soldier,
    Boar,
    Zombie,
    Flamethrower,
    Sniper,
    Roman,
    Grenadier,
    Archer,
    Slime,
    Cavalry,
    Knight,
    Horse,
    Mage,
    Frog,
    Giant,
    Rat,
    Ant,
    SoldierAnt,
    Ape,
    ApeCavalry,
    Alligator,
    Piranha,
    Dragon,
    Snake,
    Necromancer,
    Ninja,
    Cheetah,
    /// Extracted `AntHill` (`h.e.AntHill`, `:10686`): a prop, not a combatant.
    Hill,
    /// No source identity: a ring entry from a caller with no unit (effects, tests).
    Unknown,
}

impl Brush {
    /// Resolve one of this port's unit definition names. A name the sound table
    /// does not branch on is [`Brush::Unknown`], so it never invents a brush.
    pub fn from_name(name: &str) -> Self {
        match name {
            "Soldier" => Self::Soldier,
            "Flamethrower" => Self::Flamethrower,
            "Sniper" => Self::Sniper,
            "Roman" => Self::Roman,
            "Grenadier" => Self::Grenadier,
            "Archer" => Self::Archer,
            "Cavalry" => Self::Cavalry,
            "Ninja" => Self::Ninja,
            "Boar" => Self::Boar,
            "Rat" => Self::Rat,
            "Ant" => Self::Ant,
            "SoldierAnt" => Self::SoldierAnt,
            "Ape" => Self::Ape,
            "Alligator" => Self::Alligator,
            "Piranha" => Self::Piranha,
            "Snake" => Self::Snake,
            "Cheetah" => Self::Cheetah,
            "Zombie" => Self::Zombie,
            "Slime" => Self::Slime,
            "Mage" => Self::Mage,
            "Giant" => Self::Giant,
            "Dragon" => Self::Dragon,
            "Necromancer" => Self::Necromancer,
            "AntHill" => Self::Hill,
            _ => Self::Unknown,
        }
    }

    /// The reference's people set `w` (`:7357-7368`), shared by `Hurt`'s
    /// `grunt`, `Cough`, and the `zombie-bite` arm of `Strike`.
    pub fn people(self) -> bool {
        matches!(
            self,
            Self::Soldier
                | Self::Sniper
                | Self::Flamethrower
                | Self::Grenadier
                | Self::Archer
                | Self::Roman
                | Self::Knight
                | Self::Cavalry
                | Self::Mage
                | Self::Ninja
        )
    }
}

/// The reference's per-event source: brush plus the branches that do not follow
/// from it alone. `Copy`, so a ring slot stays a fixed array write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Who {
    pub brush: Brush,
    /// Extracted `T(e)` (`:7409-7415`): `prop` is true for scenery.
    pub prop: bool,
    /// Extracted `j(e)` (`:7401-7408`): the Zombie or anything `look.undead`.
    pub undead: bool,
    /// In water this tick: the `wade` step voice (`:8425-8438`).
    pub wet: bool,
}

impl Who {
    /// No source identity. Brush-conditional silences are waived for it, because
    /// there is no brush to hold to the reference's branch.
    pub const NONE: Who = Who {
        brush: Brush::Unknown,
        prop: false,
        undead: false,
        wet: false,
    };

    #[cfg(test)]
    pub fn new(brush: Brush) -> Self {
        Self {
            brush,
            ..Self::NONE
        }
    }

    /// The brush is known, so the reference's brush-conditional arms apply.
    pub fn known(self) -> bool {
        self.brush != Brush::Unknown
    }

    pub fn people(self) -> bool {
        self.brush.people()
    }

    /// The small-`Splash` silence set at `c3:7663-7670`: `E(e)` is the people
    /// set minus Cavalry and Ninja (`:7357-7368`, `:7392-7394`), `k(e) > 0`
    /// names Giant, Dragon and Boar (`:7370-7375`), `A(e)` the mounted set
    /// (`:7377-7385`) and `S(e)` Ape (`:7386-7388`). Risen variants ride the
    /// `undead` flag on the same brush, so each base brush covers both arms.
    /// An unknown source takes the bundle's `e < 0` branch and stays audible.
    pub fn splash_silent(self) -> bool {
        self.known()
            && ((self.people() && self.brush != Brush::Cavalry && self.brush != Brush::Ninja)
                || matches!(
                    self.brush,
                    Brush::Giant
                        | Brush::Dragon
                        | Brush::Boar
                        | Brush::Cavalry
                        | Brush::Horse
                        | Brush::ApeCavalry
                        | Brush::Ape
                ))
    }

    /// Extracted `j(e)` (`:7401-7408`): the Zombie is undead by type, and a
    /// risen body keeps the flag.
    pub fn is_undead(self) -> bool {
        self.undead || self.brush == Brush::Zombie
    }

    pub fn slime(self) -> bool {
        self.brush == Brush::Slime
    }
}
