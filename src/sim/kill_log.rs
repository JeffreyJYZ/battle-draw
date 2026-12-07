//! The extracted kill list, kept as an optional fixed-size ring.
//!
//! The bundle records one entry per death when `kills.enabled` is set
//! (`c3e6031.pretty.js:6621`, `t.kills.enabled && t.kills.record(t, i, r)`),
//! and the report card's highlight tiles read it back: `gt()` groups entries by
//! killer, counts victims per brush and faction, and reads each entry's time
//! (`c3:8993-9398`, fields pushed at `c3:14298-14322`: `t`, `victimType`,
//! `victimFaction`, `victimMass`, `killer`, `killerGen`, `killerType`,
//! `killerFaction`, `cause`).
//!
//! This port keeps the fields a tile reads - attacker brush and team, victim
//! brush and team, time, cause, victim mass and the killer's spawn id - in a
//! ring of [`CAPACITY`] entries. Nothing is recorded while [`KillLog::enabled`]
//! is false, which is the default, and the ring allocates on the first record.

/// Entries kept before the oldest is overwritten: the bundle's own cap.
///
/// The bundle shifts past 50 000 (`c3:14307`, `this.list.length >= 5e4 &&
/// this.list.shift()`), so even there first blood is the earliest *kept* death.
/// No smaller ring is provably enough: a drawing's unit count is
/// `stroke_area / (brushSpacing^2 * sqrt(3)/2)` and neither the editor nor the
/// sim caps it, so a battle can outgrow any fixed number. 50 000 is the
/// reference's answer to that.
pub const CAPACITY: usize = 50_000;
/// A kill whose attacker is not a unit (a blast with no owner, a hazard).
pub const NO_BRUSH: u16 = u16::MAX;
pub const NO_TEAM: u8 = u8::MAX;

// The port's cause tags by name. The bundle numbers its enum differently
// (`c3:14275-14284`: Other 0, Blow 1, Blast 2, Fire 3, Plague 4, Thrown 5,
// Eaten 7, Turned 8); the report-card copy matches these by name, never by
// value, so the port keeps its own stable order.
/// Melee and projectile impact: `T` stamps it when an attacker is known
/// (`c3:11003`, `o >= 0 ? S.a.Blow : S.a.Other`).
pub const CAUSE_BLOW: u8 = 0;
/// An explosion (`c3:11139`, set after the blast's own `T`).
pub const CAUSE_BLAST: u8 = 1;
/// The plague drain (`c3:12507`).
pub const CAUSE_PLAGUE: u8 = 2;
/// The burn pass (`c3:13689`).
pub const CAUSE_FIRE: u8 = 3;
/// A tossed body (`c3:6231`, `:11419`, `:11435`).
pub const CAUSE_THROWN: u8 = 4;
/// Derived at record time from `u.eaten[i] === 1` (`c3:14300`).
pub const CAUSE_EATEN: u8 = 5;
/// Derived at record time from the turned flag (`c3:14300`).
pub const CAUSE_TURNED: u8 = 6;
/// No attacker and no more specific tag: the bundle's `Other` (`c3:11003`).
pub const CAUSE_OTHER: u8 = 7;

/// One recorded death, the compact view the report card consumes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kill {
    pub time: f32,
    pub attacker: u16,
    pub victim: u16,
    pub attacker_team: u8,
    pub victim_team: u8,
    pub cause: u8,
}

/// One full extracted entry: [`Kill`] plus the two fields `gt()` reads that
/// the compact view has no room for. The ring stores these; [`KillLog::iter`]
/// projects the compact view, [`KillLog::iter_records`] yields the whole entry.
#[derive(Clone, Copy, Debug, Default)]
pub struct KillRecord {
    pub kill: Kill,
    /// Extracted `victimMass` (`c3:14312`, `u.mass[i]`): the victim's own mass.
    /// This port has no per-unit mass field, so the definition's mass
    /// (`motion_for(def).mass`) stands in, the same value the toss and
    /// locomotion passes read.
    pub victim_mass: f32,
    /// Extracted `killerGen` (`c3:14314`, `u.gen[killer]`), packed with the
    /// killer's unit index: low 16 bits the index, above it the generation
    /// ([`super::records::pack_killer`]). The pair tells two units of one brush
    /// apart, and a reused slot apart from its previous occupant.
    pub killer_gen: u32,
}

/// Fixed-capacity kill ring. `Copy` entries and a plain buffer: a kill never
/// allocates, and a disabled log does nothing at all.
#[derive(Clone, Debug)]
pub struct KillLog {
    pub enabled: bool,
    ring: Vec<KillRecord>,
    head: usize,
    len: usize,
}

impl Default for KillLog {
    fn default() -> Self {
        Self {
            enabled: false,
            ring: Vec::new(),
            head: 0,
            len: 0,
        }
    }
}

impl KillLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.head = 0;
        self.len = 0;
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Record one death without the fields only the ring's full entry has.
    /// Kept for the report card's own fixtures; the sim uses [`Self::record_full`].
    pub fn record(
        &mut self,
        time: f32,
        attacker: Option<(u16, u8)>,
        victim: u16,
        victim_team: u8,
        cause: u8,
    ) {
        let who = attacker.map(|a| (a.0, a.1, 0));
        self.record_full(time, who, victim, victim_team, cause, 0.0);
    }

    /// Record one death. `attacker` is the killer's brush, team and spawn id;
    /// a hazard or an unowned blast passes `None`. `victim_mass` is the
    /// victim's mass at death.
    pub fn record_full(
        &mut self,
        time: f32,
        attacker: Option<(u16, u8, u32)>,
        victim: u16,
        victim_team: u8,
        cause: u8,
        victim_mass: f32,
    ) {
        if !self.enabled {
            return;
        }
        if self.ring.is_empty() {
            self.ring = vec![KillRecord::default(); CAPACITY];
        }
        let (attacker, attacker_team, killer_gen) =
            attacker.map_or((NO_BRUSH, NO_TEAM, 0), |a| (a.0, a.1, a.2));
        self.ring[self.head] = KillRecord {
            kill: Kill {
                time,
                attacker,
                victim,
                attacker_team,
                victim_team,
                cause,
            },
            victim_mass,
            killer_gen,
        };
        self.head = (self.head + 1) % CAPACITY;
        self.len = (self.len + 1).min(CAPACITY);
    }

    /// Entries oldest first, the compact view.
    pub fn iter(&self) -> impl Iterator<Item = &Kill> {
        self.iter_records().map(|r| &r.kill)
    }

    /// Entries oldest first, with the mass and killer spawn id.
    pub fn iter_records(&self) -> impl Iterator<Item = &KillRecord> {
        let start = if self.len == CAPACITY { self.head } else { 0 };
        (0..self.len).map(move |n| &self.ring[(start + n) % CAPACITY])
    }
}
