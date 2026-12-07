//! The report card's highlight tiles: `gt()`'s selection, ordering and scores.
//!
//! Ported from `c3e6031.pretty.js:8993-9398`. `gt()` first builds a list of candidate
//! tiles from the battle summary, sorts them by score, then keeps at most three,
//! dropping a tile whose kind is already shown and collapsing MVP / Multi-kill /
//! Deadliest when two of them describe the same killer.
//!
//! What the ring cannot supply is stated where it is used: it has no per-unit killer
//! id, so the brush fills that slot and `killer_gen` refines it ([`Entry`]).

use crate::sim::kill_log::{KillRecord, NO_BRUSH, NO_TEAM};
use crate::ui::result_state::{Outcome, Report, TeamId};

/// The reference's cap, `gt(t, e = 3)` (`:8994`).
pub const MAX_TILES: usize = 3;

/// Which reference tile a candidate is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighlightKind {
    Deadliest,
    First,
    Mvp,
    Multi,
    Friendly,
    Giant,
    Causes,
    Moment,
    Underdog,
    Comeback,
    Close,
    Flawless,
    Rout,
    Stand,
    Wipeout,
}

/// One tile: the bundle's `{kind, label, text, icon, team, score}` (`:9037-9381`).
#[derive(Clone, Debug, PartialEq)]
pub struct Highlight {
    pub kind: HighlightKind,
    pub label: &'static str,
    pub text: String,
    /// The brush whose icon the tile shows; the bundle's `icon: -1` draws none.
    pub icon: Option<u32>,
    /// The team colour the icon carries; the bundle's `team: -1` for a neutral tile.
    pub team: Option<usize>,
    /// The sort key: larger first.
    pub score: f32,
}

/// One kill with the reference's field names mapped on.
///
/// `killer` is the attacker's brush, where the bundle has a unit index: the ring
/// stores no per-unit killer id, so the brush fills that slot. `killer_gen` is the
/// killer's spawn id, which stands in for the bundle's generation and still tells
/// two units of one brush apart unless their ids collide mod 4096.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub time: f32,
    pub killer: Option<u16>,
    pub killer_gen: u32,
    pub killer_team: Option<usize>,
    pub victim: u16,
    pub victim_team: usize,
    pub victim_mass: f32,
    pub cause: u8,
}

impl Entry {
    fn of(record: &KillRecord) -> Option<Entry> {
        let k = record.kill;
        if k.victim_team as usize >= 2 {
            return None;
        }
        Some(Entry {
            time: k.time,
            killer: (k.attacker != NO_BRUSH).then_some(k.attacker),
            killer_gen: record.killer_gen,
            killer_team: (k.attacker_team != NO_TEAM)
                .then_some(k.attacker_team as usize)
                .filter(|t| *t < 2),
            victim: k.victim,
            victim_team: k.victim_team as usize,
            victim_mass: record.victim_mass,
            cause: k.cause,
        })
    }

    /// `l(t) = 4096 * t.killer + (t.killerGen % 4096)` (`c3e6031.pretty.js:9001`),
    /// with the brush in the killer slot and the spawn id as the generation.
    pub fn key(&self) -> u64 {
        4096 * self.killer.unwrap_or(0) as u64 + (self.killer_gen % 4096) as u64
    }
}

/// Everything a tile rule reads, built once.
pub struct Battle<'a> {
    /// The valid kills: the bundle drops any whose victim faction is unknown (`:8998`).
    pub entries: Vec<Entry>,
    pub series: &'a [(f32, u32, u32)],
    /// Per team, `(brush, fielded)`: the bundle's `strength` maps (`:9921`).
    pub strength: [Vec<(u32, u32)>; 2],
    pub total: [u32; 2],
    pub lost: [u32; 2],
    /// The winning side's index, `0` or `1`; `None` is the bundle's `-1` (a draw).
    pub winner: Option<usize>,
    /// Whether the battle ended as a draw: the bundle's `"draw" === t.result`, read here
    /// from the band that `jt()` derives from that same result.
    pub draw: bool,
}

impl<'a> Battle<'a> {
    pub fn new(outcome: &'a Outcome, report: &Report) -> Battle<'a> {
        let teams = &report.teams;
        Battle {
            entries: outcome.kills.iter().filter_map(Entry::of).collect(),
            series: &outcome.series,
            strength: [0, 1].map(|i| {
                teams[i]
                    .units()
                    .iter()
                    .map(|u| (u.brush, u.fielded))
                    .collect()
            }),
            total: [teams[0].fielded, teams[1].fielded],
            lost: [teams[0].lost(), teams[1].lost()],
            winner: outcome.winner.map(TeamId::index),
            draw: outcome.winner.is_none()
                && outcome.band == crate::sim::battle::Band::MutualDestruction,
        }
    }

    /// A sample's alive count for one side.
    pub fn alive(&self, sample: (f32, u32, u32), team: usize) -> u32 {
        if team == 0 { sample.1 } else { sample.2 }
    }
}

/// Bump an ordered counter map, keeping first-seen order like a JS `Map`.
pub fn bump(map: &mut Vec<(u32, u32)>, key: u32) {
    match map.iter_mut().find(|(k, _)| *k == key) {
        Some((_, n)) => *n += 1,
        None => map.push((key, 1)),
    }
}

/// A key's count in an ordered map, `0` when absent.
pub fn count(map: &[(u32, u32)], key: u32) -> u32 {
    map.iter().find(|(k, _)| *k == key).map_or(0, |(_, n)| *n)
}

/// `ht()` (`:8956-8965`): the most common value, first to reach the top count on a tie.
pub fn mode(items: impl Iterator<Item = u32>) -> Option<u32> {
    let mut map: Vec<(u32, u32)> = Vec::new();
    for item in items {
        bump(&mut map, item);
    }
    let mut best: Option<(u32, u32)> = None;
    for (key, n) in map {
        if best.is_none_or(|b| n > b.1) {
            best = Some((key, n));
        }
    }
    best.map(|b| b.0)
}

/// `ut()` (`:8966-8971`): a team's most numerous brush in `strength`.
pub fn strongest(strength: &[Vec<(u32, u32)>; 2], team: usize) -> Option<u32> {
    let mut best: Option<(u32, u32)> = None;
    for (brush, n) in &strength[team] {
        if best.is_none_or(|b| *n > b.1) {
            best = Some((*brush, *n));
        }
    }
    best.map(|b| b.0)
}

/// The card's tiles for a finished battle, capped at [`MAX_TILES`].
pub fn highlights(outcome: &Outcome, report: &Report) -> Vec<Highlight> {
    highlights_capped(outcome, report, MAX_TILES)
}

/// The same with an explicit cap, so a test can ask for every candidate.
pub fn highlights_capped(outcome: &Outcome, report: &Report, max: usize) -> Vec<Highlight> {
    let battle = Battle::new(outcome, report);
    let mut tiles = Vec::new();
    super::result_highlight_kills::all(&battle, &mut tiles);
    super::result_highlight_series::all(&battle, &mut tiles);
    super::result_highlight_select::select(tiles, max)
}

#[cfg(test)]
#[path = "result_highlights_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "result_highlight_record_tests.rs"]
mod record_tests;
