//! Per-brush lookup helpers split from `defs_table.rs` so the table and the
//! loaded `UNIT_DEFS` stay under the repo's 200-line cap. Every value, comment
//! and bundle citation here is moved verbatim from `defs_table.rs`; the module
//! is private and re-exported there, so every `defs_table::*` path keeps working.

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

/// Extracted `deepWalker` flag: Dragon (`c3:1440`), Giant (`:21354`) and Zombie
/// (`:15222`). Every risen carries `deepWalker !0` (`:5145`) through the unit's
/// `undead` bit; ZombieAlligator's `:5775` `!1` has no brush in this port.
pub fn deep_walker_for(name: &str) -> bool {
    matches!(name, "Dragon" | "Giant" | "Zombie")
}

/// Extracted `aquatic: !0` declaration: the Piranha only (`c3:5185`). The
/// bundle's swept-body loop skips a frozen aquatic body (`c3:6323`); this is
/// not the swim/wade flag in [`super::defs_table::swims_for`].
pub fn aquatic_for(name: &str) -> bool {
    name == "Piranha"
}

/// Extracted `deflects: !0` (`c3e6031.pretty.js:1448` Dragon, `:21361` Giant):
/// only these two brushes declare it. A blocked hit (`!et`, `c3:6368`)
/// rolls and ricochets instead of penetrating.
pub fn deflects_for(name: &str) -> bool {
    matches!(name, "Dragon" | "Giant")
}

/// Extracted `look.hat: !0` declarations: Grenadier (`c3:4933`), Roman
/// (`:5583`), Soldier (`:12410`), Mage (`:19177`), Sniper (`:20504`) and
/// Archer (`:22298`). The Knight's `!0` (`:15939`) is not a port brush and the
/// Necromancer declares `!1` (`:18352`).
pub fn hat_for(name: &str) -> bool {
    matches!(
        name,
        "Grenadier" | "Roman" | "Soldier" | "Mage" | "Sniper" | "Archer"
    )
}

/// Extracted `infectable: !1` declarations: Dragon (`c3:1468`), Piranha
/// (`:5212`), Snake (`:20805`), Necromancer (`:18345`), Zombie (`:15247`) and
/// the AntHill (`:15056`). The risen case (`:5153`) is carried by `Unit::undead`
/// rather than the definition, and the unpaintable Horse (`:16034`) and Tree
/// (`:18129`) are not brushes this port fields.
pub fn infectable_for(name: &str) -> bool {
    !matches!(
        name,
        "Dragon" | "Piranha" | "Snake" | "Necromancer" | "Zombie" | super::defs_table::HILL
    )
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

/// Extracted `stalk` (`c3:23144`): the Cheetah's 90. A stalking body is
/// concealed up to this radius while Alert, halved when its target faces away.
pub fn stalk_for(name: &str) -> Option<f32> {
    match name {
        "Cheetah" => Some(90.0),
        _ => None,
    }
}

/// Extracted `lurk` (`c3:18344`): the Necromancer's 60. A lurker is concealed up
/// to this radius from anything that does not declare `seesLurkers`.
pub fn lurk_for(name: &str) -> Option<f32> {
    match name {
        "Necromancer" => Some(60.0),
        _ => None,
    }
}

/// Extracted `waterStealth` (`c3:2100` Alligator 70, `:5188` Piranha 60): the
/// concealment radius a wet body takes.
pub fn water_stealth_for(name: &str) -> Option<f32> {
    match name {
        "Alligator" => Some(70.0),
        "Piranha" => Some(60.0),
        _ => None,
    }
}

/// Extracted `seesLurkers: !0` (`c3:19169`): the Mage reads `unseenBySeers`, so a
/// lurking Necromancer does not hide from it.
pub fn sees_lurkers_for(name: &str) -> bool {
    name == "Mage"
}
