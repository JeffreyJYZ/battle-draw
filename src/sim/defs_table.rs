//! The unit table: per-brush spacing and the loaded `UNIT_DEFS` itself.
//!
//! Split from `defs.rs` so the type and the loaded data stay separate.

use std::sync::LazyLock;

use super::defs::UnitDef;

/// Extracted `brushSpacing` per unit (`module466.txt:56`, `21.12` for the
/// Soldier, and the same field in every block). The table is a name map because
/// `unit-stats.json` predates the field.
pub fn spacing_for(name: &str) -> f32 {
    match name {
        "Alligator" => 50.0,
        "Ant" => 14.0,
        "Ape" => 28.0,
        "Archer" => 21.12,
        "Boar" => 38.4,
        "Cavalry" => 34.0,
        "Cheetah" => 38.6,
        "Dragon" => 85.0,
        "Flamethrower" => 21.12,
        "Giant" => 52.0,
        "Grenadier" => 21.12,
        "Mage" => 22.0,
        "Necromancer" => 22.0,
        "Ninja" => 21.0,
        "Piranha" => 9.0,
        "Rat" => 11.0,
        "Roman" => 18.98,
        "Slime" => 32.0,
        "Snake" => 38.0,
        "Sniper" => 21.12,
        "Soldier" => 21.12,
        "Zombie" => 21.12,
        _ => 20.0,
    }
}

static RAW: &str = include_str!("../../assets/data/unit-stats.json");

pub static UNIT_DEFS: LazyLock<Vec<UnitDef>> = LazyLock::new(|| {
    let mut v: Vec<UnitDef> = serde_json::from_str(RAW).unwrap();
    for d in &mut v {
        d.brush_spacing = spacing_for(&d.name);
        d.strength = d.mass.or(Some(1.0));
        if d.name == "Ant" {
            d.hit_shock = Some(0.25);
        }
    }
    // The bundle has a distinct `SoldierAnt` type (`Y.e.SoldierAnt`). The JSON
    // does not, so append one beside `Ant` with its own extracted block
    // (`module527.txt:381-397`: radius 7.4, mass 1.3, `maxHp` 75, strength 0.8).
    if !v.iter().any(|d| d.name == "SoldierAnt") {
        let mut s = v
            .iter()
            .find(|d| d.name == "Ant")
            .cloned()
            .unwrap_or_else(|| v[0].clone());
        s.name = "SoldierAnt".to_string();
        s.hp = 75.0;
        s.radius = 7.4;
        s.mass = Some(1.3);
        s.run_speed = Some(92.0);
        s.max_speed = Some(105.0);
        s.strength = Some(0.8);
        s.brush_spacing = 14.0;
        v.push(s);
    }
    v
});
