//! The result report: both teams tallies, and the per-brush rows inside them.
//!
//! Split from [`super::result_state`] so each file stays small. The shape is the reference
//! `record.summary()` (`c3e6031.pretty.js:9879-9936`) read through `teamRows()`
//! (`:10044-10068`).

use crate::sim::battle::Battle;
use crate::ui::result_copy as copy;
use crate::ui::result_state::{TeamId, TeamReport, report_for};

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

    /// Both teams from a brush tally of `(brush, fielded, alive)`.
    pub fn from_counts(red: Vec<(u32, u32, u32)>, blue: Vec<(u32, u32, u32)>) -> Report {
        Report {
            teams: [report_for(TeamId::Red, red), report_for(TeamId::Blue, blue)],
        }
    }

    /// The tallies of a finished battle: every unit it ever spawned counts as fielded, and
    /// the ones still alive are what survived. Corpses are never removed from the world, so
    /// one pass over `world.units` gives both numbers.
    pub fn from_battle(b: &Battle) -> Report {
        let mut counts: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        let mut alive: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        let mut seen: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        for u in &b.world.units {
            let side = (u.team as usize) % 2;
            let brush = u.def as u32;
            let at = match seen[side].iter().position(|b| *b == brush) {
                Some(at) => at,
                None => {
                    seen[side].push(brush);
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
        let side = |i: usize| -> Vec<(u32, u32, u32)> {
            seen[i]
                .iter()
                .zip(counts[i].iter().zip(alive[i].iter()))
                .map(|(b, (c, a))| (*b, *c, *a))
                .collect()
        };
        Report::from_counts(side(0), side(1))
    }

    pub fn team(&self, team: TeamId) -> &TeamReport {
        &self.teams[team.index()]
    }
}
