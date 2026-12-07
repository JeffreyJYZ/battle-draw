//! Which combat special each unit carries, and the extracted numbers behind it.
//!
//! Every constant here is read from the extraction, not invented:
//! - Zombie bite infect 0.8 (`c3e6031.pretty.js:15320`), `turnsWhenKilled`
//!   (`11049`) so its infection never expires.
//! - Slime split at three generations (`18999`, `subState >= 3`), each halving
//!   HP, mass and radius (`19002-19020`).
//! - Boar toss 0.25 / stun 0.55 / slowdown 0.6 (`22447-22457`); Cavalry toss
//!   0.3 / stun 0.6 / slowdown 0.72 (`15574-15585`).
//! - Boar water heal 6 hp/s below 85% HP (`1082`, `893`).
//! - Barrel death blast radius 70, damage 110, falloff floor 0.2
//!   (`18086-18095`).
//!
//! Nothing else is specified: there is no AoE-explode unit, no healer, no
//! dedicated slow caster, and no infect that spreads without a bite. Those are
//! reported as missing in `SIM.md` rather than invented here.

/// Which special a unit carries. Resolved from the definition name, once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    /// Zombie: infects on a bite.
    Infect,
    /// Slime: splits when hurt past half.
    Split,
    /// Boar (`0`) or Cavalry (`1`): trample toss, stun and slowdown.
    Toss(u8),
    /// Nothing the extraction specifies.
    None,
}

/// Extracted Zombie bite infection chance.
pub const ZOMBIE_INFECT: f32 = 0.8;
pub const BOAR_TOSS_CHANCE: f32 = 0.25;
pub const CAVALRY_TOSS_CHANCE: f32 = 0.3;
pub const BOAR_SLOWDOWN: f32 = 0.6;
pub const CAVALRY_SLOWDOWN: f32 = 0.72;
pub const BOAR_STUN: f32 = 0.55;
pub const CAVALRY_STUN: f32 = 0.6;
/// Extracted `tossUp` in the bundle's z units (`22449`, `15577`); the port has
/// no z axis, so it only lengthens the stun. Reconstructed mapping, noted here.
pub const BOAR_TOSS_STUN: f32 = 0.9;
pub const CAVALRY_TOSS_STUN: f32 = 1.0;
pub const SLIME_MAX_SPLIT: u8 = 3;
pub const BOAR_HEAL_RATE: f32 = 6.0;
pub const BOAR_HEAL_BELOW: f32 = 0.85;
pub const BARREL_BLAST_DAMAGE: f32 = 110.0;
pub const BARREL_BLAST_RADIUS: f32 = 70.0;

pub fn special_for(name: &str) -> Special {
    match name {
        "Zombie" => Special::Infect,
        "Slime" => Special::Split,
        "Boar" => Special::Toss(0),
        "Cavalry" => Special::Toss(1),
        _ => Special::None,
    }
}

/// The unit → special map, as reported in `SIM.md`.
#[allow(dead_code)]
pub const MAP: &[(&str, &str)] = &[
    ("Zombie", "infect"),
    ("Slime", "split"),
    ("Boar", "toss + slow + water heal"),
    ("Cavalry", "toss + slow"),
    ("Barrel (terrain)", "explode-on-death"),
    (
        "Grenadier",
        "explode-on-death (dropped grenade, approximated)",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_specified_units_map_to_their_special() {
        assert_eq!(special_for("Zombie"), Special::Infect);
        assert_eq!(special_for("Slime"), Special::Split);
        assert_eq!(special_for("Boar"), Special::Toss(0));
        assert_eq!(special_for("Cavalry"), Special::Toss(1));
        assert_eq!(special_for("Soldier"), Special::None);
        assert_eq!(special_for("Giant"), Special::None);
        assert_eq!(special_for("Dragon"), Special::None);
    }

    #[test]
    fn the_map_lists_every_implemented_special() {
        let names: Vec<&str> = MAP.iter().map(|(u, _)| *u).collect();
        assert!(names.contains(&"Zombie"));
        assert!(names.contains(&"Barrel (terrain)"));
    }
}
