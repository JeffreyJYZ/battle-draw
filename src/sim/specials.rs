//! Which combat special each unit carries, and the extracted numbers behind it.
//!
//! Every constant here is read from the extraction, not invented:
//! - Zombie bite infect 0.8 (`c3e6031.pretty.js:15320`), `turnsWhenKilled`
//!   (`11049`) so its infection never expires.
//! - Slime split at three generations (`18999`, `subState >= 3`), each halving
//!   HP, mass and radius (`19002-19020`).
//! - Boar toss 0.25 / stun 0.55 / slowdown 0.6 (`22447-22457`); Cavalry toss
//!   0.3 / stun 0.6 / slowdown 0.72 (`15574-15585`). The toss's vertical is
//!   `tossUp` (450 / 470) and its speed `tossSpeed` (170 / 190); the z physics
//!   lives in [`super::toss`].
//! - Boar water heal 6 hp/s below 85% HP (`1082`, `893`).
//! - Barrel death blast radius 70, damage 110, falloff floor 0.2
//!   (`18086-18095`); a Grenadier's dropped grenade blasts radius 50, damage
//!   125, falloff 0.2, fuse 0.9 s (`4881-4892`, `5092-5124`).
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
/// Extracted `tossUp` px/s (`c3e6031:22459`, `15577`): the vertical launch speed
/// the z physics in [`super::toss`] consumes.
pub const BOAR_TOSS_UP: f32 = 450.0;
pub const CAVALRY_TOSS_UP: f32 = 470.0;
/// Extracted `tossSpeed` px/s (`22458`, `15578`): the horizontal launch speed.
pub const BOAR_TOSS_SPEED: f32 = 170.0;
pub const CAVALRY_TOSS_SPEED: f32 = 190.0;
/// The speed at which each trample's magnitude saturates, the profile's
/// `fullSpeed` (`c3e6031.pretty.js:22449` Boar `k = 255`, `:15575` Cavalry
/// `N = 290`): the Trample size is `min(1, speed / fullSpeed)` (`:331`).
pub const BOAR_FULL_SPEED: f32 = 255.0;
pub const CAVALRY_FULL_SPEED: f32 = 290.0;
/// Below this the trample sweep stops: `minSpeed` in the profiles (`:22454`,
/// `:15578`). It is read after each hit, since every hit slows the trampler.
pub const BOAR_MIN_SPEED: f32 = 112.5;
pub const CAVALRY_MIN_SPEED: f32 = 130.0;
/// Extracted `knockback` in the same profiles (`:22456`, `:15580`).
pub const BOAR_KNOCKBACK: f32 = 150.0;
pub const CAVALRY_KNOCKBACK: f32 = 180.0;
pub const SLIME_MAX_SPLIT: u8 = 3;
pub const BOAR_HEAL_RATE: f32 = 6.0;
pub const BOAR_HEAL_BELOW: f32 = 0.85;
/// The heal puff's cadence `_ = 30` and size (`c3e6031.pretty.js:899-905`).
pub const BOAR_HEAL_PUFF_TICKS: u64 = 30;
pub const BOAR_HEAL_PUFF_SIZE: f32 = 0.6;
pub const BARREL_BLAST_DAMAGE: f32 = 110.0;
pub const BARREL_BLAST_RADIUS: f32 = 70.0;
/// Barrel blast descriptor fields (`c3:18086-18097`). They join radius 70,
/// damage 110 and the 0.2 floor in the one `Q` applier (`c3:11103-11205`).
pub const BARREL_PUSH: f32 = 260.0;
pub const BARREL_STUN: f32 = 0.6;
pub const BARREL_NOISE_RADIUS: f32 = 480.0;
pub const BARREL_TOSS_UP: f32 = 540.0;
pub const BARREL_TOSS_SPEED: f32 = 230.0;
pub const BARREL_TOSS_FROM: f32 = 0.3;
pub const BARREL_HAT_CHANCE: f32 = 0.7;
/// Mine blast descriptor (`c3:20041-20052`), distinct from the 9.45 trigger
/// radius in `terrain_consts.rs`; both props call the same `Q` as the grenade.
pub const MINE_BLAST_RADIUS: f32 = 46.0;
pub const MINE_BLAST_DAMAGE: f32 = 130.0;
pub const MINE_MIN_FALLOFF: f32 = 0.2;
pub const MINE_PUSH: f32 = 220.0;
pub const MINE_STUN: f32 = 0.5;
pub const MINE_NOISE_RADIUS: f32 = 380.0;
pub const MINE_TOSS_UP: f32 = 520.0;
pub const MINE_TOSS_SPEED: f32 = 150.0;
pub const MINE_TOSS_FROM: f32 = 0.35;
pub const MINE_HAT_CHANCE: f32 = 0.6;
/// Mine arming numbers (`c3:20036-20054`): `m = 0.4` fuse, the `+4` pad on the
/// 9.45 mine radius (`:14370-14371`), the mass gate (`:20075`), and the chain
/// radius multiplier and jittered delay (`:20104-20108`).
pub const MINE_ARM_FUSE: f32 = 0.4;
pub const MINE_ARM_PAD: f32 = 13.45;
pub const MINE_MASS_GATE: f32 = 0.7;
pub const MINE_CHAIN_RADIUS_MUL: f32 = 1.25;
pub const MINE_CHAIN_DELAY: f32 = 0.15;
pub const MINE_CHAIN_JITTER: f32 = 0.08;
/// Extracted Grenadier blast `Ee` (`c3e6031.pretty.js:4881-4892`).
pub const GRENADE_BLAST_RADIUS: f32 = 50.0;
pub const GRENADE_BLAST_DAMAGE: f32 = 125.0;
pub const GRENADE_MIN_FALLOFF: f32 = 0.2;
/// `Ee.push` / `Ee.stun` / `Ee.noiseRadius` (`c3:4885-4887`): the knockback,
/// stun and noise a grenade blast carries.
pub const GRENADE_PUSH: f32 = 220.0;
pub const GRENADE_STUN: f32 = 0.5;
pub const GRENADE_NOISE_RADIUS: f32 = 380.0;
/// Extracted Grenadier drop fuse `n = 0.9 * rng.range(0.85, 1.15)`
/// (`c3e6031.pretty.js:5098`) and drop chance 0.25 (`5094`).
pub const GRENADE_FUSE: f32 = 0.9;
pub const GRENADE_FUSE_JITTER: f32 = 0.15;
pub const GRENADE_DROP_CHANCE: f32 = 0.25;
/// The death gate (`c3:5094`): a Grenadier drops only with a loaded magazine and
/// no live attack pose, on top of the 25 percent roll.
pub const GRENADE_DROP_ATTACK_MAX: f32 = 0.5;
/// Extracted damage jitter (`c3:5107`): `Ee.damage + 12*rng.signed()`.
pub const GRENADE_DAMAGE_JITTER: f32 = 12.0;
/// Extracted Grenadier blast toss fields (`Ee`, `c3:4888-4891`, applier `:11147-11163`).
pub const GRENADE_TOSS_UP: f32 = 480.0;
pub const GRENADE_TOSS_SPEED: f32 = 190.0;
pub const GRENADE_TOSS_FROM: f32 = 0.35;
pub const GRENADE_HAT_CHANCE: f32 = 0.6;
/// The dodge warning's extra reaction window (`c3:11225`): `fuse - reactTime + 0.25`.
pub const DODGE_WARNING_EXTRA: f32 = 0.25;
/// Extracted Slime split impulse `T` (`c3:18701`, applied `:19015-19016`).
pub const SLIME_SPLIT_IMPULSE: f32 = 130.0;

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
        "dropped grenade on death (blast r50, dmg 125, fuse 0.9)",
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

    #[test]
    fn toss_up_and_speed_match_the_extracted_trample_blocks() {
        assert_eq!(BOAR_TOSS_UP, 450.0);
        assert_eq!(CAVALRY_TOSS_UP, 470.0);
        assert_eq!(BOAR_TOSS_SPEED, 170.0);
        assert_eq!(CAVALRY_TOSS_SPEED, 190.0);
    }

    /// The Grenadier blast's toss block and damage jitter are the values the
    /// 2026-12-16 specials fix reads (`c3:4881-4892`, `:5107`, `:11225`).
    #[test]
    fn grenade_toss_and_jitter_match_the_extracted_block() {
        assert_eq!(GRENADE_DAMAGE_JITTER, 12.0);
        assert_eq!(GRENADE_TOSS_UP, 480.0);
        assert_eq!(GRENADE_TOSS_SPEED, 190.0);
        assert_eq!(GRENADE_TOSS_FROM, 0.35);
        assert_eq!(GRENADE_HAT_CHANCE, 0.6);
        assert_eq!(MINE_ARM_FUSE, 0.4);
        assert_eq!(MINE_ARM_PAD, 13.45);
        assert_eq!(MINE_MASS_GATE, 0.7);
        assert_eq!(MINE_CHAIN_RADIUS_MUL, 1.25);
        assert_eq!(MINE_CHAIN_DELAY, 0.15);
        assert_eq!(MINE_CHAIN_JITTER, 0.08);
        assert_eq!(DODGE_WARNING_EXTRA, 0.25);
        assert_eq!(SLIME_SPLIT_IMPULSE, 130.0);
    }
}
