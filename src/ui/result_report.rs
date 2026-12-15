//! The result report: both teams tallies, and the per-brush rows inside them.
//!
//! Split from [`super::result_state`] so each file stays small. The shape is the reference
//! `record.summary()` (`c3e6031.pretty.js:9879-9936`) read through `teamRows()`
//! (`:10044-10068`).

use std::borrow::Cow;

use crate::sim::battle::Battle;
use crate::ui::result_copy as copy;
use crate::ui::result_state::{TeamId, TeamReport, brush_name, report_for};

/// A tally key: the live brush, or a risen unit's corpse brush.
///
/// `record.summary()`'s `strength` map is keyed by the spawned unit's type
/// (`c3e6031.pretty.js:9886-9894`); a risen unit has its own type from `He`
/// (`:5129-5173`), so it gets its own row rather than folding into the base's.
/// Risen type ids sit above every base id, so risen rows sort after live rows
/// when fielded counts tie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKey {
    Live(u32),
    Risen(u32),
}

impl RowKey {
    /// The brush the row's icon and base name come from.
    pub fn brush(self) -> u32 {
        match self {
            RowKey::Live(brush) | RowKey::Risen(brush) => brush,
        }
    }

    /// Risen rows sort after live rows at equal fielded counts, as the bundle's
    /// risen type ids do.
    pub fn risen(self) -> bool {
        matches!(self, RowKey::Risen(_))
    }

    /// `E(t)` (`c3e6031.pretty.js:18306-18309`): the corpse's name for a risen
    /// row, prefixed `Skeleton`, and the plain brush name otherwise.
    pub fn name(self) -> Cow<'static, str> {
        let base = brush_name(self.brush());
        match self {
            RowKey::Live(_) => Cow::Borrowed(base),
            RowKey::Risen(_) => Cow::Owned(format!("{}{base}", copy::SKELETON)),
        }
    }
}

/// Both teams' tallies, red first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub teams: [TeamReport; 2],
}

impl Default for Report {
    fn default() -> Self {
        Self::empty()
    }
}

impl Report {
    /// A report with no rows, so the card still draws its panels and totals.
    pub fn empty() -> Report {
        Report {
            teams: [
                TeamReport::empty(TeamId::Red),
                TeamReport::empty(TeamId::Blue),
            ],
        }
    }

    /// Both teams from a brush tally of `(brush, fielded, alive)`. Counts made
    /// outside a battle are live brushes; risen rows only come from `from_battle`.
    pub fn from_counts(red: Vec<(u32, u32, u32)>, blue: Vec<(u32, u32, u32)>) -> Report {
        let live = |counts: Vec<(u32, u32, u32)>| {
            counts
                .into_iter()
                .map(|(brush, fielded, alive)| (RowKey::Live(brush), fielded, alive))
                .collect()
        };
        Report {
            teams: [
                report_for(TeamId::Red, live(red)),
                report_for(TeamId::Blue, live(blue)),
            ],
        }
    }

    /// The tallies of a finished battle: every unit it ever spawned counts as fielded, and
    /// the ones still alive are what survived. Corpses are never removed from the world, so
    /// one pass over `world.units` gives both numbers. A risen unit keys its row by its corpse
    /// brush instead of its Zombie def, so it gets the bundle's own `Skeleton <base>` row.
    pub fn from_battle(b: &Battle) -> Report {
        let mut counts: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        let mut alive: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        let mut seen: [Vec<RowKey>; 2] = [Vec::new(), Vec::new()];
        for u in &b.world.units {
            let side = (u.team as usize) % 2;
            let key = match u.risen_from {
                Some(base) => RowKey::Risen(base as u32),
                None => RowKey::Live(u.def as u32),
            };
            let at = match seen[side].iter().position(|k| *k == key) {
                Some(at) => at,
                None => {
                    seen[side].push(key);
                    counts[side].push(0);
                    alive[side].push(0);
                    seen[side].len() - 1
                }
            };
            counts[side][at] += 1;
            if u.alive {
                alive[side][at] += 1;
            }
        }
        let side = |i: usize| -> Vec<(RowKey, u32, u32)> {
            seen[i]
                .iter()
                .zip(counts[i].iter().zip(alive[i].iter()))
                .map(|(k, (c, a))| (*k, *c, *a))
                .collect()
        };
        Report {
            teams: [
                report_for(TeamId::Red, side(0)),
                report_for(TeamId::Blue, side(1)),
            ],
        }
    }

    pub fn team(&self, team: TeamId) -> &TeamReport {
        &self.teams[team.index()]
    }
}
