//! Which corpse brushes the bundle registers a risen type for, and which keep
//! their own body on the raise.
//!
//! Split from `defs_table.rs` so the raise rules stay by themselves; both
//! predicates are re-exported from there, so every caller keeps its old path.

/// Whether a corpse of this brush keeps its own body when a Necromancer raises it.
///
/// The bundle registers every risen type through `He(base, type, keep)` (`c3e6031.pretty.js:5129-5173`).
/// Passing `!0` takes the `{...base, ...r}` arm, so the risen body keeps the corpse's own silhouette,
/// kit and stats; omitting it takes the Zombie template arm (`...Ie.a`) with only the corpse's physical
/// fields copied. The `!0` registrations are `:5741` Boar, `:5747` Slime, `:5751` Cavalry, `:5757`
/// Frog, `:5761` Rat, `:5766` Ant, `:5767` SoldierAnt, `:5769` Ape, `:5771` ApeCavalry, `:5774`
/// Alligator and `:5786` Cheetah. The template registrations are `:5740` Soldier, `:5742`
/// Flamethrower, `:5743` Sniper, `:5744` Roman, `:5745` Grenadier, `:5746` Archer, `:5752` Knight,
/// `:5756` Mage, `:5759` Giant, `:5782` Necromancer, `:5784` Ninja. Frog, ApeCavalry and Knight have
/// no brush in this port; they stay in the table so the mapping is complete.
pub fn keeps_body_on_raise(name: &str) -> bool {
    matches!(
        name,
        "Boar"
            | "Slime"
            | "Cavalry"
            | "Frog"
            | "Rat"
            | "Ant"
            | "SoldierAnt"
            | "Ape"
            | "ApeCavalry"
            | "Alligator"
            | "Cheetah"
    )
}

/// Whether a corpse's brush has a risen type in the bundle's reverse map.
///
/// Registration `d(t)` fills `l[risenFrom] = type` (`c3e6031.pretty.js:10538`); the
/// corpse gate `void 0 !== v.b[e.type[s]]` (`:18607`) and the raise loop's
/// `spawnUnit(v.b[e.type[b]], …)` (`:18426`) refuse a body whose brush is absent.
/// The 22 registered bases at `:5740-5786` are the eleven `!0` keep kinds above
/// plus the eleven template kinds below. Dragon, Piranha and Snake are not among
/// them, so their corpses stay down here as they do in the bundle.
pub fn has_risen_type(name: &str) -> bool {
    keeps_body_on_raise(name)
        || matches!(
            name,
            "Soldier"
                | "Flamethrower"
                | "Sniper"
                | "Roman"
                | "Grenadier"
                | "Archer"
                | "Knight"
                | "Mage"
                | "Giant"
                | "Necromancer"
                | "Ninja"
        )
}
