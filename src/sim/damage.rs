//! Force-based combat, ported from the extracted `T` applier and ant strike.
//! Formula (SIM-EXTRACTION.md §1): skip a corpse, read the shield multiplier at
//! an explicit blast origin or a known attacker's position, apply the plague
//! and water-armor factors, then subtract HP, flash, morale and hit shake.
//! Returns the shield multiplier `m`.
//!
//! Melee is *not* HP subtraction: the ant strike pushes with force 60/120, and
//! HP loss comes from `T` when a push is routed through it.

use super::defs::UNIT_DEFS;
use super::kill_log::{CAUSE_BLOW, CAUSE_OTHER};
use super::world::{Unit, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extracted: `O = 2.5`, hitPow scale.
pub const HIT_POW_SCALE: f32 = 2.5;
/// Extracted: `_ = 45`, stop threshold.
pub const STOP_THRESHOLD: f32 = 45.0;
/// Extracted: `j = 8`, hurt-sound threshold.
pub const HURT_SOUND_THRESHOLD: f32 = 8.0;

/// Extracted with `PUSH_STRIKE` as `0.2` (line 126) and `1.25` (line 127).
pub const PUSH_STRIKE_WEAK: f32 = 0.2;
pub const PUSH_STRIKE_STRONG: f32 = 1.25;

pub use super::melee::strike;

/// `h.waterArmor` fallback. The bundle applies armour **only** when a unit
/// declares `waterArmor` (`void 0 !== h.waterArmor && ...`, `c3e6031:11000`),
/// and the only unit that does is the Alligator at 0.5 (`:2101`). So the
/// fallback for a unit that declares none is no armour at all, not a guess.
pub const WATER_ARMOR_DEFAULT: f32 = 1.0;

/// Extracted shield arc test (§1 `R`): dot >= arc => `block`, else 0.
pub fn shield_block(u: &Unit, px: f32, py: f32) -> f32 {
    let r = match &UNIT_DEFS[u.def].shield {
        Some(s) => s,
        None => return 0.0,
    };
    let dx = px - u.pos.x;
    let dy = py - u.pos.y;
    let h = (dx * dx + dy * dy).sqrt();
    if h < 0.001 {
        return 0.0;
    }
    if (dx * u.facing.det_cos() + dy * u.facing.det_sin()) / h >= r.arc {
        r.block
    } else {
        0.0
    }
}

#[path = "damage_wet.rs"]
mod wet_mod;
pub use wet_mod::wet;

/// Generic damage applier `T`. Returns the shield multiplier `m` (1 = unblocked).
pub fn apply(w: &mut World, target: usize, base: f32, attacker: i32) -> f32 {
    let cause = if attacker < 0 {
        CAUSE_OTHER
    } else {
        CAUSE_BLOW
    };
    apply_cause(w, target, base, attacker, cause)
}

/// [`apply`] with the cause the call site's source carries: the extracted `T`
/// stamps `Blow` when an attacker is known (`c3:11003`), and a caller that knows
/// better overwrites it - `Blast` after an explosion (`c3:11139`), `Thrown`
/// after a tossed body lands (`c3:11435`).
pub fn apply_cause(w: &mut World, target: usize, base: f32, attacker: i32, cause: u8) -> f32 {
    apply_cause_with(w, target, base, attacker, cause, None)
}

/// `T` for a blast: `Q` passes the explosion's centre `e,n` as the shield probe
/// even when the owner is `-1` (`c3:10996-10998`, `:11138`).
pub fn apply_blast(
    w: &mut World,
    target: usize,
    base: f32,
    attacker: i32,
    cause: u8,
    origin: Vec2,
) -> f32 {
    apply_cause_with(w, target, base, attacker, cause, Some(origin))
}

fn apply_cause_with(
    w: &mut World,
    target: usize,
    base: f32,
    attacker: i32,
    cause: u8,
    origin: Option<Vec2>,
) -> f32 {
    if w.units[target].hp <= 0.0 {
        return 1.0;
    }
    let mut m = 1.0f32;
    if let Some(o) = origin {
        m = 1.0 - shield_block(&w.units[target], o.x, o.y);
    } else if attacker >= 0 {
        let a = &w.units[attacker as usize];
        m = 1.0 - shield_block(&w.units[target], a.pos.x, a.pos.y);
    }
    // Water armor exists only where declared (the Alligator, `c3:2101`, 0.5).
    let mut dmg = base;
    // Plague's 0.7 scales damage on the **attacker** past its 4 s onset (`c3:10990`).
    if attacker >= 0 && super::plague::past_onset(w, attacker as usize) {
        dmg *= super::plague::DAMAGE_MULT;
    }
    if wet(w, target) {
        // Only a declared `waterArmor` applies; there is no global default.
        dmg *= UNIT_DEFS[w.units[target].def]
            .water_armor
            .unwrap_or(WATER_ARMOR_DEFAULT);
    }
    dmg *= m;
    // Direct-hit morale shock reads the bundle's morale table `hitShock`
    // (`c3:11018`, `u.morale[e] = max(0, u.morale[e] - h.morale.hitShock * m)`),
    // scaled by the same shield multiplier `m` at line 185.
    let hit_shock = super::morale_table::for_unit(&UNIT_DEFS[w.units[target].def].name).hit_shock;

    // One sound reaction per hit: Death or Hurt from the victim's brush, at
    // `M / maxHp` or `radius / X.b` (`c3:11019-11021`, `:6634`). A hurt under
    // `j = 8` (`HURT_SOUND_THRESHOLD`) queues nothing.
    let lethal = w.units[target].hp <= dmg;
    let max_hp = w.units[target].max_hp.max(1.0);
    if lethal || dmg >= HURT_SOUND_THRESHOLD {
        super::voices::hit(w, target, lethal, dmg / max_hp);
    }
    if lethal {
        // Extracted lifecycle splat on death (`c3e6031.pretty.js:6613`): the
        // victim's own faction layer gains its `deathFear` over 90 px.
        let (team, pos, def) = {
            let u = &w.units[target];
            (u.team, u.pos, u.def)
        };
        let (death_fear, _) = super::morale_table::fear_weights(&UNIT_DEFS[def].name);
        w.records
            .fear
            .splat(team, pos.x, pos.y, death_fear, super::fear::DEATH_RADIUS);
        // A Giant that downs a body under `EAT_MASS` starts its visible hold.
        if attacker >= 0 {
            let a = attacker as usize;
            if w.units[a].kind == super::world::UnitKind::Giant
                && super::motion::motion_for(w.units[target].def).mass < super::anim::EAT_MASS
            {
                w.units[a].anim.eat = super::anim::EAT_TIME;
            }
        }
        // The optional kill list (`c3:6621`, `kills.record`): a no-op unless on.
        super::records::record_death(w, target, cause, attacker);
    }

    // Extracted `o >= 0 && M > 0 && (t.lastBlow = t.time)` (`c3:11013`): only a
    // blow from a known attacker resets the Necromancer's quiet window.
    if attacker >= 0 && dmg > 0.0 {
        w.records.last_blow = w.time;
    }
    // Hit direction and power (`hitPow`/`hitDx`, `:11012-11015`): the source is
    // the explicit blast origin, else the attacker, else the victim itself.
    let src = if let Some(o) = origin {
        o
    } else if attacker >= 0 {
        w.units[attacker as usize].pos
    } else {
        w.units[target].pos
    };
    let u = &mut w.units[target];
    // The extracted `onDamaged(t, target, attacker)` hook reads this: the hill
    // remembers who hit it (`module527.txt:445-452`). A hazard (-1) leaves the
    // last known attacker in place; the hill tick consumes it once.
    if attacker >= 0 {
        u.last_attacker = attacker;
    }
    u.hp -= dmg;
    if u.hp <= 0.0 {
        u.hp = 0.0;
        u.alive = false;
    }
    u.flash = if m < 1.0 { 0.4 } else { 1.0 };
    u.hit_at = w.time;
    super::anim::fx::hit_stamp(u, src, dmg);
    u.morale = (u.morale - hit_shock * m).max(0.0);
    // Extracted `onDamaged` Cheetah hook (`c3e6031.pretty.js:23353-23356`): a
    // Cheetah held in the bite that takes at least 30% of maxHp in one blow
    // drops the hold. The ant's real hook is its colony alarm (`:14989-15005`),
    // not this one; the old ant retreat here was this Cheetah arm misread.
    if w.units[target].kind == super::world::UnitKind::Cheetah {
        super::cheetah::on_damaged(w, target, dmg);
    }
    // Extracted `onDamaged` Boar hook (`c3e6031.pretty.js:22717-22727`): it
    // remembers a live enemy attacker, alarms the cohort and Charges out of
    // Idle or Alert. Its signature reads the attacker, not the damage.
    if w.units[target].kind == super::world::UnitKind::Boar {
        super::boar::on_damaged(w, target, attacker);
    }
    // Extracted `onDamaged` Alligator hook (`c3e6031.pretty.js:2170-2184`): it
    // locks the attacker as its jaws victim, recruits the herd and raises a
    // Charge, reading the post-damage HP and the attacker, never the amount.
    if UNIT_DEFS[w.units[target].def].name == "Alligator" {
        super::alligator::on_damaged(w, target, attacker);
    }
    // Extracted `onDamaged` Ape hook (`c3e6031.pretty.js:17313-17315`): a blow of
    // 5 or more enrages it. The bundle passes `n * m`, the base times the shield
    // multiplier, not the water-armour or plague scaled HP loss.
    if UNIT_DEFS[w.units[target].def].name == "Ape" {
        super::ape::on_damaged(w, target, base * m);
    }
    // Extracted `onDamaged` Snake hook (`c3e6031.pretty.js:20864-20872`): a live
    // hostile attacker is remembered and aimed at for 6 s. It reads the
    // attacker and the target's generation, never the amount.
    if UNIT_DEFS[w.units[target].def].name == "Snake" {
        super::snake::on_damaged(w, target, attacker);
    }
    m
}
