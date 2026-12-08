//! The extracted unit-kind enum and its name resolution, split from
//! [`super::unit`] so the entity file stays under the repo's line cap.

/// Extracted unit kinds this port needs to name. `Y.e` in the bundle is a larger
/// enum; only the members with behaviour here are named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Ant,
    SoldierAnt,
    /// Extracted `Y.e.AntHill` (`module527.txt:409`): a colony's own hill body.
    AntHill,
    Boar,
    Cavalry,
    Grenadier,
    /// Extracted `Y.e.Giant`: the one-eyed ogre that eats what it brings down.
    Giant,
    Zombie,
    /// Extracted `Y.e.Necromancer`: its brain raises corpses instead of
    /// attacking (`c3e6031.pretty.js:18240-18620`).
    Necromancer,
    /// Extracted `Y.e.Dragon`: its brain runs the leap and the rear kick
    /// (`c3e6031.pretty.js:1514-2069`).
    Dragon,
    Other,
}

impl UnitKind {
    /// Extracted `prop`: the hill is one (`module527.txt:413`), so it is a
    /// scenery body that can be damaged but never steered.
    pub fn is_prop(self) -> bool {
        matches!(self, UnitKind::AntHill)
    }
}

/// Resolve a unit kind from its definition name.
pub fn kind_of(name: &str) -> UnitKind {
    match name {
        "Ant" => UnitKind::Ant,
        "SoldierAnt" => UnitKind::SoldierAnt,
        "AntHill" => UnitKind::AntHill,
        "Boar" => UnitKind::Boar,
        "Cavalry" => UnitKind::Cavalry,
        "Grenadier" => UnitKind::Grenadier,
        "Giant" => UnitKind::Giant,
        "Zombie" => UnitKind::Zombie,
        "Necromancer" => UnitKind::Necromancer,
        "Dragon" => UnitKind::Dragon,
        _ => UnitKind::Other,
    }
}
