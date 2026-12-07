//! The per-world containers this port adds beside the extracted ones.
//!
//! Split out of [`super::world`] so that file stays under the repo's per-file
//! cap: `fear` is the extracted fear field (`c3e6031.pretty.js:13039`) and
//! `kills` the optional kill list (`c3:14288`).

use super::fear::FearField;
use super::kill_log::KillLog;
use super::world::World;

/// The bundle's `killer`/`killerGen` pair (`c3e6031.pretty.js:14314`) packed
/// into the ring's one `killer_gen` word: the unit index in the low 16 bits,
/// the generation above it.
///
/// The pair is what tells two units of one brush apart, and a reused slot is a
/// new unit only because its generation moved. The UI's own key reads
/// `killer_gen % 4096` (`src/ui/result_highlights.rs`), which is the index, so
/// packing keeps that behaviour while adding the generation. A field past
/// 65 535 units wraps the index, and the UI's 4096 key has already collided by
/// then.
pub fn pack_killer(unit: u16, generation: u32) -> u32 {
    unit as u32 | (generation << 16)
}

impl super::kill_log::KillRecord {
    /// The attacker's unit index, the bundle's `killer`, `None` for a hazard.
    pub fn attacker_unit(&self) -> Option<u16> {
        (self.kill.attacker != super::kill_log::NO_BRUSH)
            .then_some((self.killer_gen & 0xffff) as u16)
    }

    /// The attacker's generation, the bundle's `killerGen`.
    pub fn attacker_gen(&self) -> u32 {
        self.killer_gen >> 16
    }
}

#[derive(Clone, Debug)]
pub struct Records {
    pub fear: FearField,
    pub kills: KillLog,
    /// The extracted `lastBlow` (`c3e6031:11013`): the last time a blow from an
    /// attacker landed anywhere on the field. The Necromancer's role gate reads
    /// it to wait for quiet.
    pub last_blow: f32,
}

impl Records {
    pub fn new(w: f32, h: f32) -> Self {
        Self {
            fear: FearField::new(w, h),
            kills: KillLog::new(),
            last_blow: f32::NEG_INFINITY,
        }
    }
}

/// Record a death with the cause and killer its source knows.
///
/// `attacker` is a unit index, `-1` when no unit caused it (fire, plague, a
/// hazard). The victim's mass and the killer's slot and generation are read
/// here so every source records the same shape. The bundle keeps
/// `harmCause`/`harmBy` on the victim and records at lifecycle
/// (`c3:14285-14318`); the port records at the source that dealt the fatal
/// damage, so no 6 s staleness rule applies.
pub fn record_death(w: &mut World, victim: usize, cause: u8, attacker: i32) {
    let time = w.time;
    let v = &w.units[victim];
    let (victim_brush, victim_team) = (v.def as u16, v.team);
    let victim_mass = super::motion::motion_for(v.def).mass;
    let who = if attacker >= 0 && (attacker as usize) < w.units.len() {
        let a = &w.units[attacker as usize];
        Some((a.def as u16, a.team, pack_killer(a.id as u16, a.generation)))
    } else {
        None
    };
    w.records
        .kills
        .record_full(time, who, victim_brush, victim_team, cause, victim_mass);
}

#[cfg(test)]
#[path = "records_tests.rs"]
mod tests;
