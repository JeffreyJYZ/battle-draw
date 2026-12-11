//! Force-based combat, ported from the extracted `T` applier and ant strike.
//!
//! Formula (SIM-EXTRACTION.md §1), as implemented in [`apply`]:
//!
//! ```text
//! T(target, base, attacker, px?, py?):
//!   if hp[target] <= 0: return 1
//!   m = 1
//!   if px,py:   m = 1 - shield_block(target, px, py)
//!   elif attacker>=0: m = 1 - shield_block(target, pos[attacker])
//!   if attacker>=0 and buffed(time): base *= BUFF          // d.c, reconstructed
//!   if water_armor and wet(target): base *= water_armor
//!   hp[target] -= base * m
//!   flash = m < 1 ? 0.4 : 1
//!   morale -= hit_shock * m
//!   return m
//! ```
//!
//! Melee is *not* HP subtraction. The ant strike pushes with force 60/120 and
//! only the push applies; HP loss comes from `T` when a push/impact is routed
//! through it. Push constants are extracted (`SIM-EXTRACTION.md` §1 line 118,
//! 127): 60 for the carried/grab path and 120 for the direct strike.

use super::defs::UNIT_DEFS;
use super::kill_log::{CAUSE_BLOW, CAUSE_OTHER};
use super::terrain::TerrainKind;
use super::world::{Unit, World};
use crate::sim::fmath::Det;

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

/// Extracted water test: `t.water.wetAt(units, e)`.
pub fn wet(w: &World, i: usize) -> bool {
    let p = w.units[i].pos;
    w.terrains
        .iter()
        .any(|tr| tr.kind == TerrainKind::Water && tr.contains(p))
}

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
    if w.units[target].hp <= 0.0 {
        return 1.0;
    }
    let mut m = 1.0f32;
    if attacker >= 0 {
        let a = &w.units[attacker as usize];
        m = 1.0 - shield_block(&w.units[target], a.pos.x, a.pos.y);
    }
    // Extracted `void 0 !== h.waterArmor && t.water.wetAt(u, e) && (n *= h.waterArmor)`
    // (`c3e6031:11000`): the term exists only for a unit that declares it, which
    // in the bundle is the Alligator alone (`:2101`, 0.5).
    let mut dmg = base;
    // Extracted plague branch (`c3e6031:10990`): `o >= 0 && d.e(u, o, time) &&
    // (n *= d.c)`. `d.e` is the carrier's 4 s-onset predicate and `d.c` is 0.7,
    // so a unit attacking while plagued past onset lands 30% less. Note the
    // predicate is read on the **attacker** (`u`, index `o`), which is why the
    // branch sits in the attacker block and not near the water armour.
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
    let hit_shock = UNIT_DEFS[w.units[target].def].hit_shock.unwrap_or(0.0);

    // The sim's sound queue gets one reaction per hit: Death when it killed, Hurt
    // otherwise, both from the victim's brush (`c3e6031.pretty.js:11019-11021`).
    // The magnitude is the reference's own: `M / maxHp` for a hurt (`:11021`), a
    // level light enough for the arm's quiet-hit drop to reach; `radius / X.b` for
    // a death (`:6634`), so body size sets the pitch. A hurt under `j = 8` (the
    // extracted `HURT_SOUND_THRESHOLD`) is not queued at all (`M >= j`).
    let lethal = w.units[target].hp <= dmg;
    let max_hp = w.units[target].max_hp.max(1.0);
    if lethal || dmg >= HURT_SOUND_THRESHOLD {
        super::voices::hit(w, target, lethal, dmg / max_hp);
    }
    super::voices::damaged(w, target, attacker, dmg);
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
        // A Giant that brings down something small enough to hold starts its
        // meal, the bundle's grab-and-eat carry (`docs/research/data/unit_giant.js`,
        // `u.mass[e] < 2.5`). The port keeps the visible hold, not the heal.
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
    // Extracted sway hit kick (`c3e6031.pretty.js:26178-26183`): the spring is
    // shoved the way the blow pushed the body, scaled by the share of its life
    // the blow took. A hazard with no attacker kicks nothing.
    let dir_x = if attacker >= 0 {
        let a = &w.units[attacker as usize];
        let dx = w.units[target].pos.x - a.pos.x;
        let d = dx.det_hypot(w.units[target].pos.y - a.pos.y);
        if d > 0.001 { dx / d } else { 0.0 }
    } else {
        0.0
    };
    let pow = (dmg / w.units[target].max_hp.max(1.0)).clamp(0.0, 1.0);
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
    u.morale = (u.morale - hit_shock * m).max(0.0);
    super::sway::kick_hit(u, dir_x, pow);
    // Extracted `onDamaged` ant retreat (`c3e6031.pretty.js:23353-23356`): an ant
    // carrying a hit past 30% of maxHp retreats. Only ants carry the hook.
    if matches!(
        w.units[target].kind,
        super::world::UnitKind::Ant | super::world::UnitKind::SoldierAnt
    ) {
        super::colony::retreat_on_damage(w, target, base * m);
    }
    m
}
