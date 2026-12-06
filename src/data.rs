//! Brush catalogue generated from the battle-draw recon data.

use crate::types::{Brush, BrushCategory, BrushId, BrushKind};

pub const BRUSHES: &[Brush] = &[
    // Army
    Brush {
        id: BrushId(0),
        name: "Soldier",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (58.0 / 255.0, 110.0 / 255.0, 216.0 / 255.0),
        sprite_ref: Some("soldier"),
    },
    Brush {
        id: BrushId(1),
        name: "Flamethrower",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (44.0 / 255.0, 45.0 / 255.0, 51.0 / 255.0),
        sprite_ref: Some("flamethrower"),
    },
    Brush {
        id: BrushId(2),
        name: "Sniper",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (184.0 / 255.0, 160.0 / 255.0, 108.0 / 255.0),
        sprite_ref: Some("sniper"),
    },
    Brush {
        id: BrushId(3),
        name: "Roman",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (189.0 / 255.0, 40.0 / 255.0, 45.0 / 255.0),
        sprite_ref: Some("roman"),
    },
    Brush {
        id: BrushId(4),
        name: "Grenadier",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (96.0 / 255.0, 172.0 / 255.0, 178.0 / 255.0),
        sprite_ref: Some("grenadier"),
    },
    Brush {
        id: BrushId(5),
        name: "Archer",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (171.0 / 255.0, 135.0 / 255.0, 196.0 / 255.0),
        sprite_ref: Some("archer"),
    },
    Brush {
        id: BrushId(6),
        name: "Cavalry",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (232.0 / 255.0, 184.0 / 255.0, 62.0 / 255.0),
        sprite_ref: Some("cavalry"),
    },
    Brush {
        id: BrushId(7),
        name: "Ninja",
        category: BrushCategory::Army,
        kind: BrushKind::Unit,
        color: (56.0 / 255.0, 58.0 / 255.0, 72.0 / 255.0),
        sprite_ref: Some("ninja"),
    },
    // Animals
    Brush {
        id: BrushId(8),
        name: "Boar",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (144.0 / 255.0, 98.0 / 255.0, 65.0 / 255.0),
        sprite_ref: Some("boar"),
    },
    Brush {
        id: BrushId(9),
        name: "Rat",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (124.0 / 255.0, 112.0 / 255.0, 104.0 / 255.0),
        sprite_ref: Some("rat"),
    },
    Brush {
        id: BrushId(10),
        name: "Ant",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (150.0 / 255.0, 58.0 / 255.0, 40.0 / 255.0),
        sprite_ref: Some("ant"),
    },
    Brush {
        id: BrushId(11),
        name: "Ape",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (92.0 / 255.0, 88.0 / 255.0, 98.0 / 255.0),
        sprite_ref: Some("ape"),
    },
    Brush {
        id: BrushId(12),
        name: "Alligator",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (92.0 / 255.0, 116.0 / 255.0, 62.0 / 255.0),
        sprite_ref: Some("alligator"),
    },
    Brush {
        id: BrushId(13),
        name: "Piranha",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (128.0 / 255.0, 138.0 / 255.0, 150.0 / 255.0),
        sprite_ref: Some("piranha"),
    },
    Brush {
        id: BrushId(14),
        name: "Snake",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (143.0 / 255.0, 162.0 / 255.0, 95.0 / 255.0),
        sprite_ref: Some("snake"),
    },
    Brush {
        id: BrushId(15),
        name: "Cheetah",
        category: BrushCategory::Animals,
        kind: BrushKind::Unit,
        color: (226.0 / 255.0, 172.0 / 255.0, 74.0 / 255.0),
        sprite_ref: Some("cheetah"),
    },
    // Mythical
    Brush {
        id: BrushId(16),
        name: "Zombie",
        category: BrushCategory::Mythical,
        kind: BrushKind::Unit,
        color: (106.0 / 255.0, 150.0 / 255.0, 88.0 / 255.0),
        sprite_ref: Some("zombie"),
    },
    Brush {
        id: BrushId(17),
        name: "Slime",
        category: BrushCategory::Mythical,
        kind: BrushKind::Unit,
        color: (236.0 / 255.0, 104.0 / 255.0, 168.0 / 255.0),
        sprite_ref: Some("slime"),
    },
    Brush {
        id: BrushId(18),
        name: "Mage",
        category: BrushCategory::Mythical,
        kind: BrushKind::Unit,
        color: (150.0 / 255.0, 66.0 / 255.0, 176.0 / 255.0),
        sprite_ref: Some("mage"),
    },
    Brush {
        id: BrushId(19),
        name: "Giant",
        category: BrushCategory::Mythical,
        kind: BrushKind::Unit,
        color: (214.0 / 255.0, 152.0 / 255.0, 132.0 / 255.0),
        sprite_ref: Some("giant"),
    },
    Brush {
        id: BrushId(20),
        name: "Dragon",
        category: BrushCategory::Mythical,
        kind: BrushKind::Unit,
        color: (168.0 / 255.0, 52.0 / 255.0, 46.0 / 255.0),
        sprite_ref: Some("dragon"),
    },
    Brush {
        id: BrushId(21),
        name: "Necromancer",
        category: BrushCategory::Mythical,
        kind: BrushKind::Unit,
        color: (58.0 / 255.0, 40.0 / 255.0, 78.0 / 255.0),
        sprite_ref: Some("necromancer"),
    },
    // Terrain
    Brush {
        id: BrushId(22),
        name: "Wall",
        category: BrushCategory::Terrain,
        kind: BrushKind::Terrain,
        color: (0.5, 0.5, 0.5),
        sprite_ref: Some("wall"),
    },
    Brush {
        id: BrushId(23),
        name: "Water",
        category: BrushCategory::Terrain,
        kind: BrushKind::Terrain,
        color: (0.3, 0.5, 0.8),
        sprite_ref: Some("water"),
    },
    Brush {
        id: BrushId(24),
        name: "Ice",
        category: BrushCategory::Terrain,
        kind: BrushKind::Terrain,
        color: (0.7, 0.85, 0.95),
        sprite_ref: Some("ice"),
    },
    Brush {
        id: BrushId(25),
        name: "Mines",
        category: BrushCategory::Terrain,
        kind: BrushKind::Terrain,
        color: (0.3, 0.3, 0.3),
        sprite_ref: Some("mines"),
    },
    Brush {
        id: BrushId(26),
        name: "Banana Peel",
        category: BrushCategory::Terrain,
        kind: BrushKind::Terrain,
        color: (0.95, 0.85, 0.3),
        sprite_ref: Some("banana_peel"),
    },
    Brush {
        id: BrushId(27),
        name: "Barrel",
        category: BrushCategory::Terrain,
        kind: BrushKind::Terrain,
        color: (200.0 / 255.0, 52.0 / 255.0, 42.0 / 255.0),
        sprite_ref: Some("barrel"),
    },
    Brush {
        id: BrushId(28),
        name: "Tree",
        category: BrushCategory::Terrain,
        kind: BrushKind::Terrain,
        color: (84.0 / 255.0, 146.0 / 255.0, 70.0 / 255.0),
        sprite_ref: Some("tree"),
    },
];

pub fn brush_by_id(id: BrushId) -> Option<&'static Brush> {
    BRUSHES.iter().find(|b| b.id == id)
}

pub fn brushes_in_category(cat: BrushCategory) -> Vec<&'static Brush> {
    BRUSHES.iter().filter(|b| b.category == cat).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::BrushCategory;

    #[test]
    fn twenty_nine_brushes() {
        assert_eq!(BRUSHES.len(), 29);
    }

    #[test]
    fn four_categories_present() {
        for c in [
            BrushCategory::Army,
            BrushCategory::Animals,
            BrushCategory::Mythical,
            BrushCategory::Terrain,
        ] {
            assert!(!brushes_in_category(c).is_empty());
        }
    }

    #[test]
    fn counts_per_category() {
        assert_eq!(brushes_in_category(BrushCategory::Army).len(), 8);
        assert_eq!(brushes_in_category(BrushCategory::Animals).len(), 8);
        assert_eq!(brushes_in_category(BrushCategory::Mythical).len(), 6);
        assert_eq!(brushes_in_category(BrushCategory::Terrain).len(), 7);
    }

    #[test]
    fn ids_unique() {
        let mut seen = std::collections::HashSet::new();
        for b in BRUSHES {
            assert!(seen.insert(b.id));
        }
    }

    #[test]
    fn names_match_report() {
        let names: Vec<&str> = BRUSHES.iter().map(|b| b.name).collect();
        assert!(names.contains(&"Soldier"));
        assert!(names.contains(&"Banana Peel"));
        assert!(names.contains(&"Necromancer"));
    }
}
