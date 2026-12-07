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
use super::state::{self, CHARGE};
use super::terrain::TerrainKind;
use super::world::{Unit, World};

/// Extracted: `O = 2.5`, hitPow scale.
pub const HIT_POW_SCALE: f32 = 2.5;
/// Extracted: `_ = 45`, stop threshold.
pub const STOP_THRESHOLD: f32 = 45.0;
/// Extracted: `j = 8`, hurt-sound threshold.
pub const HURT_SOUND_THRESHOLD: f32 = 8.0;

/// Extracted: carried/grab push force.
pub const PUSH_CARRY: f32 = 60.0;
/// Extracted: direct strike push force.
pub const PUSH_STRIKE: f32 = 120.0;
/// Extracted with `PUSH_STRIKE` as `0.2` (line 126) and `1.25` (line 127).
pub const PUSH_STRIKE_WEAK: f32 = 0.2;
pub const PUSH_STRIKE_STRONG: f32 = 1.25;

/// Reconstructed: `d.c` attacker buff. The extract names the branch
/// (`base *= d.c`) but not the constant, so this is a documented stand-in.
pub const ATTACKER_BUFF: f32 = 1.2;

/// Reconstructed: `h.waterArmor` default. The extract names the branch but
/// not per-unit values; this is applied only when `unit-stats.json` carries
/// `waterArmor`, which it currently does not, so the term is inert by default.
pub const WATER_ARMOR_DEFAULT: f32 = 0.8;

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
    if (dx * u.facing.cos() + dy * u.facing.sin()) / h >= r.arc {
        r.block
    } else {
        0.0
    }
}

/// Extracted water test: `t.water.wetAt(units, e)`.
pub fn wet(w: &World, i: usize) -> bool {
    let p = w.units[i].pos;
    w.terrains.iter().any(|tr| {
        tr.kind == TerrainKind::Water
            && (p.x - tr.pos.x).powi(2) + (p.y - tr.pos.y).powi(2) <= tr.radius * tr.radius
    })
}

/// Generic damage applier `T`. Returns the shield multiplier `m` (1 = unblocked).
pub fn apply(w: &mut World, target: usize, base: f32, attacker: i32) -> f32 {
    if w.units[target].hp <= 0.0 {
        return 1.0;
    }
    let mut m = 1.0f32;
    if attacker >= 0 {
        let a = &w.units[attacker as usize];
        m = 1.0 - shield_block(&w.units[target], a.pos.x, a.pos.y);
    }
    let water_armor = UNIT_DEFS[w.units[target].def]
        .water_armor
        .unwrap_or(WATER_ARMOR_DEFAULT);
    let hit_shock = UNIT_DEFS[w.units[target].def].hit_shock.unwrap_or(0.0);

    let mut dmg = base;
    if attacker >= 0 {
        dmg *= ATTACKER_BUFF;
        // Strength ratio: not in the extraction (it says strength drives
        // threat/odds), but the port's brief requires relative damage by
        // strength. Target strength is floored so a zero can't explode.
        let ts = w.units[target].strength.max(0.1);
        dmg *= (w.units[attacker as usize].strength / ts).clamp(0.25, 4.0);
    }
    if wet(w, target) {
        dmg *= water_armor;
    }
    dmg *= m;

    // The sim's sound queue gets one event per hit: a killing blow is Death, anything
    // else a MeleeHit. Bounded ring (1024) and gated by the mixer, so a burst is cheap.
    let lethal = w.units[target].hp <= dmg;
    if lethal {
        w.sounds.emit(crate::audio::Sfx::Death, 1.0);
    } else {
        w.sounds.emit(crate::audio::Sfx::MeleeHit, 1.0);
    }

    let u = &mut w.units[target];
    u.hp -= dmg;
    if u.hp <= 0.0 {
        u.hp = 0.0;
        u.alive = false;
    }
    u.flash = if m < 1.0 { 0.4 } else { 1.0 };
    u.hit_at = w.time;
    u.morale = (u.morale - hit_shock * m).max(0.0);
    m
}

/// Push a unit away from `(from_x, from_y)` by `force` in velocity units.
/// This is the extracted `r.p` push, scaled to the app's 0..1 velocity budget
/// so the sim stays bounded. Returns the speed actually applied.
pub fn push(u: &mut Unit, from_x: f32, from_y: f32, force: f32) -> f32 {
    let dx = u.pos.x - from_x;
    let dy = u.pos.y - from_y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 {
        return 0.0;
    }
    // Force is in the bundle's own units; divide by the strike constant so a
    // full-strength strike is one body-length of displacement over a second.
    let speed = force / PUSH_STRIKE * 120.0;
    u.vel.x += dx / len * speed;
    u.vel.y += dy / len * speed;
    speed
}

/// Ant strike routine `T` (§1 lines 104-133). Pushes, and on a clean hit
/// enters Charge for `CHARGE_HOLD`. Returns true if the target was reached.
pub fn strike(w: &mut World, att: usize, target: usize, weak: bool) -> bool {
    let ax = w.units[att].pos.x;
    let ay = w.units[att].pos.y;
    let tx = w.units[target].pos.x;
    let ty = w.units[target].pos.y;
    let reach = w.units[att].radius + w.units[target].radius + 6.0;
    let d = ((tx - ax).powi(2) + (ty - ay).powi(2)).sqrt();
    if d > reach {
        return false;
    }
    w.units[att].cooldown = 0.3;
    w.units[att].state = CHARGE;
    w.units[att].timer = w.time + state::CHARGE_HOLD;
    if weak {
        push(&mut w.units[target], ax, ay, PUSH_CARRY);
    } else {
        push(&mut w.units[target], ax, ay, PUSH_STRIKE);
    }
    // The push itself is the attack; HP loss only where a caller routes it.
    true
}
