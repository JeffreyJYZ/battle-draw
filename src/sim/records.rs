//! The per-world containers this port adds beside the extracted ones.
//!
//! Split out of [`super::world`] so that file stays under the repo's per-file
//! cap: `fear` is the extracted fear field (`c3e6031.pretty.js:13039`) and
//! `kills` the optional kill list (`c3:14288`).

use super::fear::FearField;
use super::kill_log::KillLog;
use super::world::World;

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
/// hazard). The victim's mass and the killer's spawn id are read here so every
/// source records the same shape. The bundle keeps `harmCause`/`harmBy` on the
/// victim and records at lifecycle (`c3:14285-14318`); the port records at the
/// source that dealt the fatal damage, so no 6 s staleness rule applies.
pub fn record_death(w: &mut World, victim: usize, cause: u8, attacker: i32) {
    let time = w.time;
    let v = &w.units[victim];
    let (victim_brush, victim_team) = (v.def as u16, v.team);
    let victim_mass = super::motion::motion_for(v.def).mass;
    let who = if attacker >= 0 && (attacker as usize) < w.units.len() {
        let a = &w.units[attacker as usize];
        Some((a.def as u16, a.team, a.id))
    } else {
        None
    };
    w.records
        .kills
        .record_full(time, who, victim_brush, victim_team, cause, victim_mass);
}
