//! Unit definitions loaded from `assets/data/unit-stats.json`.
//!
//! `SIM-EXTRACTION.md` §1 notes `strength` drives threat/odds, not a damage
//! bonus; the JSON has no strength column, so it defaults to `mass` (else 1).

use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Clone, Debug, Deserialize)]
pub struct Shield {
    pub arc: f32,
    pub block: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitDef {
    pub name: String,
    pub hp: f32,
    pub damage_per_hit: Option<f32>,
    pub attack_cooldown_s: Option<f32>,
    pub attack_range: Option<f32>,
    pub walk_speed: Option<f32>,
    pub run_speed: Option<f32>,
    pub max_speed: Option<f32>,
    pub accel: Option<f32>,
    pub decel: Option<f32>,
    pub turn_rate: Option<f32>,
    pub mass: Option<f32>,
    pub radius: f32,
    #[serde(default)]
    pub shield: Option<Shield>,
    #[serde(default)]
    pub water_armor: Option<f32>,
    #[serde(default)]
    pub hit_shock: Option<f32>,
    #[serde(skip)]
    pub strength: Option<f32>,
    #[serde(skip)]
    pub brush_spacing: f32,
}

fn spacing_for(name: &str) -> f32 {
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
    // does not, so append one beside `Ant` with the same spacing.
    if !v.iter().any(|d| d.name == "SoldierAnt") {
        let mut s = v
            .iter()
            .find(|d| d.name == "Ant")
            .cloned()
            .unwrap_or_else(|| v[0].clone());
        s.name = "SoldierAnt".to_string();
        s.hp = 140.0;
        s.radius = 7.5;
        s.strength = Some(1.0);
        s.brush_spacing = 14.0;
        v.push(s);
    }
    v
});

pub fn unit_def_for_brush(brush: u32) -> Option<&'static UnitDef> {
    UNIT_DEFS.get(brush as usize)
}

pub fn index_of(name: &str) -> usize {
    UNIT_DEFS.iter().position(|d| d.name == name).unwrap_or(0)
}

/// Cached def indices, resolved once. The attack path runs per unit per tick,
/// so a linear name scan there is measurable.
pub struct Idx;

impl Idx {
    pub fn of(name: &str) -> usize {
        static CACHE: LazyLock<std::collections::HashMap<&'static str, usize>> =
            LazyLock::new(|| {
                const NAMES: &[&str] = &[
                    "Necromancer",
                    "Archer",
                    "Grenadier",
                    "Ant",
                    "SoldierAnt",
                    "Zombie",
                ];
                NAMES.iter().map(|n| (*n, index_of(n))).collect()
            });
        *CACHE.get(name).unwrap_or(&0)
    }
}
