//! The risen-type gate covers the bundle's 22 registered bases and no more.

use super::has_risen_type;

/// The eleven `!0` keep registrations (`c3:5741`, `:5747`, `:5751`, `:5757`,
/// `:5761`, `:5766`, `:5767`, `:5769`, `:5771`, `:5774`, `:5786`) and the eleven
/// template registrations (`:5740`, `:5742-5746`, `:5752`, `:5756`, `:5759`,
/// `:5782`, `:5784`). Frog, ApeCavalry and Knight have no brush in this port but
/// stay in the predicate so the mapping is complete.
#[test]
fn has_risen_type_covers_the_bundle_22_bases() {
    let keep = [
        "Boar",
        "Slime",
        "Cavalry",
        "Frog",
        "Rat",
        "Ant",
        "SoldierAnt",
        "Ape",
        "ApeCavalry",
        "Alligator",
        "Cheetah",
    ];
    let template = [
        "Soldier",
        "Flamethrower",
        "Sniper",
        "Roman",
        "Grenadier",
        "Archer",
        "Knight",
        "Mage",
        "Giant",
        "Necromancer",
        "Ninja",
    ];
    assert_eq!(
        keep.len() + template.len(),
        22,
        "the bundle registers 22 risen defs at :5740-5786"
    );
    for name in keep.iter().chain(template.iter()) {
        assert!(has_risen_type(name), "{name} is a registered risen base");
    }
    for name in ["Dragon", "Piranha", "Snake", "Zombie", "AntHill"] {
        assert!(
            !has_risen_type(name),
            "{name} has no risen type in the bundle"
        );
    }
}
