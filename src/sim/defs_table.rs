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
        "AntHill" => 40.0,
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

/// Extracted `swims` flag per brush: module 527's Ant and Soldier ant (`:80`,
/// `:384`), and the brushes that declare it themselves (`c3e6031.pretty.js:2099`
/// Alligator, `:5186` Piranha, `:13831` Rat, `:20780` Snake). A swimmer keeps its
/// speed in deep water by clamping the wade depth to the shallow level
/// (`:12136`). The Frog and Barrel are not in this port.
pub fn swims_for(name: &str) -> bool {
    matches!(
        name,
        "Alligator" | "Piranha" | "Rat" | "Ant" | "SoldierAnt" | "Snake"
    )
}

/// Extracted `hopper` flag (`c3e6031.pretty.js:18734`): a hopper never wades
/// (`:12132`). The Slime is the only hopper in this port.
pub fn hopper_for(name: &str) -> bool {
    name == "Slime"
}

/// Melee brain reach constant added to the two radii (`c3e6031.pretty.js:17635`
/// Ape `+7`, `:15768` Roman `+10`, `:15307` Zombie `+3`, `:22688` Boar `+4`).
/// The other melee blocks carry `radius+6` in their `rangeType`; those four are
/// the ones the audit names from the brain itself, so they win over the label.
pub fn melee_reach_extra_for(name: &str) -> f32 {
    match name {
        "Ape" => 7.0,
        "Roman" => 10.0,
        "Zombie" => 3.0,
        "Boar" => 4.0,
        _ => 6.0,
    }
}

/// Extracted `eyeShot` chance (`c3:21384`, the Giant's 0.015): the arrow's
/// blind roll. No other brush declares one, so every other value is 0.
pub fn eye_shot_for(name: &str) -> f32 {
    if name == "Giant" { 0.015 } else { 0.0 }
}

pub use super::raise_defs::{has_risen_type, keeps_body_on_raise};

pub use super::density_table::density_for;

#[cfg(test)]
#[path = "defs_table_tests.rs"]
mod tests;

static RAW: &str = include_str!("../../assets/data/unit-stats.json");

/// Extracted hill body (`module527.txt:405-424`): radius `G = 7`, `maxHp z = 150`,
/// `mass 1e3`, `prop: true`, `flammability 0.35`, `burnTime 8`, `brushSpacing 40`.
/// It is a prop, so it carries no sight, hunt, attack or flock block: nothing
/// steers it and it never fights back.
pub const HILL: &str = "AntHill";
pub const HILL_RADIUS: f32 = 7.0;
pub const HILL_HP: f32 = 150.0;
pub const HILL_MASS: f32 = 1000.0;
pub const HILL_FLAMMABILITY: f32 = 0.35;
pub const HILL_BURN_TIME: f32 = 8.0;

/// Extracted `flammability` for a body (`module527.txt:108` Ant `0.8`, Soldier
/// `0.8`, hill `0.35` at `:421`). Only these three are read from the bundle here;
/// any other unit declares 0, so nothing catches fire on `unit-stats.json` alone.
pub fn flammability_for(name: &str) -> f32 {
    match name {
        "Ant" | "SoldierAnt" => 0.8,
        HILL => HILL_FLAMMABILITY,
        _ => 0.0,
    }
}

/// Extracted `burnTime` for a body; 0 means "not read from the bundle".
pub fn burn_time_for(name: &str) -> f32 {
    match name {
        HILL => HILL_BURN_TIME,
        _ => 0.0,
    }
}

pub static UNIT_DEFS: LazyLock<Vec<UnitDef>> = LazyLock::new(|| {
    let mut v: Vec<UnitDef> = serde_json::from_str(RAW).unwrap();
    for d in &mut v {
        d.brush_spacing = spacing_for(&d.name);
        d.density = d.density.or(Some(density_for(&d.name)));
        d.strength = d.mass.or(Some(1.0));
        d.flammability = flammability_for(&d.name);
        d.burn_time = burn_time_for(&d.name);
        // Ranged defs keep 0: their brain gates on `range`, not radii.
        d.melee_reach_extra = if d.attack_range.is_none() {
            melee_reach_extra_for(&d.name)
        } else {
            0.0
        };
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
    // The hill is a unit body in the bundle (`Y.e.AntHill`), not a terrain prop:
    // it is spawned by the colony (`c3e6031.pretty.js:4501`), found by unit type
    // (`:6740`, `:3871`) and carries HP the colony's whole size derives from.
    if !v.iter().any(|d| d.name == HILL) {
        let mut h = v
            .iter()
            .find(|d| d.name == "Ant")
            .cloned()
            .unwrap_or_else(|| v[0].clone());
        h.name = HILL.to_string();
        h.hp = HILL_HP;
        h.radius = HILL_RADIUS;
        h.mass = Some(HILL_MASS);
        h.density = Some(99.0); // c3:15051, module527.txt:418
        h.damage_per_hit = None;
        h.attack_cooldown_s = None;
        h.attack_range = None;
        h.walk_speed = None;
        h.run_speed = None;
        h.max_speed = None;
        h.sight_range = 0.0;
        h.alert_sight_range = 0.0;
        h.hunt_range = 0.0;
        h.min_distance = 0.0;
        h.reaction_time = 0.0;
        h.flock = None;
        h.strength = Some(HILL_MASS);
        h.hit_shock = Some(0.0);
        h.water_armor = None;
        h.brush_spacing = 40.0;
        h.flammability = HILL_FLAMMABILITY;
        h.burn_time = HILL_BURN_TIME;
        v.push(h);
    }
    v
});
