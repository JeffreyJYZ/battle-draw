//! Result screen state: team identity, the per-unit rows, and the outcome band's copy.
//!
//! Split from the view so the report's numbers can be built and tested without a renderer.
//! Both teams' tallies are [`crate::ui::result_report::Report`], which is separate from
//! [`Outcome`] because the outcome is built in `app::AppState::finish_if_done` and that file
//! belongs to another lane: one line there, `report: Report::from_battle(b)`, wires the rows.

use std::borrow::Cow;

use crate::ui::result_copy as copy;

pub use crate::ui::result_report::{Report, RowKey};
pub use crate::ui::result_text::{band_text, banner_text, sub_text, title_text};

/// Which side won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamId {
    Red,
    Blue,
}

impl TeamId {
    /// The index the reference's arrays use: left is 0, right is 1.
    pub fn index(self) -> usize {
        match self {
            TeamId::Red => 0,
            TeamId::Blue => 1,
        }
    }

    /// `$ = ["Red team", "Blue team"]` (`c3e6031.pretty.js:8931`).
    pub fn name(self) -> &'static str {
        copy::TEAM_NAMES[self.index()]
    }

    /// The banner copy: `_={left:"Red team wins!", …}` (`1ba73cf.js`, module 2201).
    pub fn banner(self) -> &'static str {
        match self {
            TeamId::Red => copy::BANNER_LEFT,
            TeamId::Blue => copy::BANNER_RIGHT,
        }
    }

    /// The card's own title case: `teamNames[t.winner]+" wins"` (`1ba73cf.js`).
    pub fn report_title(self) -> &'static str {
        match self {
            TeamId::Red => copy::REPORT_LEFT,
            TeamId::Blue => copy::REPORT_RIGHT,
        }
    }

    pub fn from_winner(winner: Option<u8>) -> Option<TeamId> {
        match winner {
            Some(0) => Some(TeamId::Red),
            Some(1) => Some(TeamId::Blue),
            _ => None,
        }
    }
}

/// One brush's tally: how many of that unit went in, and how many were still standing.
///
/// The reference builds these from `record.summary()`'s `strength` and `total - lost`
/// (`c3e6031.pretty.js:10044-10068`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitRow {
    /// The brush id, which is also the unit's definition index (`sim/spawn.rs:106`).
    /// A risen row keeps its corpse brush, so its icon and base name still resolve.
    pub brush: u32,
    /// Borrowed for live and total rows; owned only for a risen row's `Skeleton <base>`.
    pub name: Cow<'static, str>,
    /// `from`: the units fielded.
    pub fielded: u32,
    /// `to`: the units still alive.
    pub survived: u32,
    /// The summary's trailing `Total` row (`:10059-10066`).
    pub total: bool,
}

impl UnitRow {
    /// The reference's `lost` for this brush, `from - to`.
    pub fn lost(&self) -> u32 {
        self.fielded.saturating_sub(self.survived)
    }
}

/// One team's panel: its row set and its two totals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamReport {
    pub team: TeamId,
    /// Every brush that took part, heaviest first, then the `Total` row when more than one.
    pub rows: Vec<UnitRow>,
    pub fielded: u32,
    pub survived: u32,
}

impl TeamReport {
    pub fn lost(&self) -> u32 {
        self.fielded.saturating_sub(self.survived)
    }

    /// The unit rows, without the summary line.
    pub fn units(&self) -> &[UnitRow] {
        match self.rows.last() {
            Some(last) if last.total => &self.rows[..self.rows.len() - 1],
            _ => &self.rows[..],
        }
    }

    /// A team that fielded nothing, for a screen drawn without a tally.
    pub fn empty(team: TeamId) -> TeamReport {
        TeamReport {
            team,
            rows: Vec::new(),
            fielded: 0,
            survived: 0,
        }
    }
}

/// The outcome: who won, the alive series, the duration, the band, and the kill list.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub winner: Option<TeamId>,
    pub series: Vec<(f32, u32, u32)>,
    pub duration: f32,
    /// The extracted outcome band (`c3e6031.pretty.js:9938-9947`), computed by
    /// `sim::battle_watch::Battle::band()` and read here.
    pub band: crate::sim::battle::Band,
    /// The battle's kill ring, oldest first (`KillLog`): the report card's highlight
    /// tiles read it (`c3e6031.pretty.js:8993-9398`). Empty unless the log was enabled.
    pub kills: Vec<crate::sim::kill_log::KillRecord>,
}

#[cfg(test)]
#[path = "result_state_risen_tests.rs"]
mod risen_tests;
#[cfg(test)]
#[path = "result_state_tests.rs"]
mod tests;

/// One team's rows from a tally of `(key, fielded, alive)`.
///
/// The reference sorts each team's strength map by fielded count, descending, and appends a
/// `Total` row only when the team fielded more than one brush (`c3e6031.pretty.js:10044-10068`).
/// Ties keep live rows before risen ones, then brush id ascending, matching the map's type-id
/// order where every risen id is above every base id.
pub fn report_for(team: TeamId, mut counts: Vec<(RowKey, u32, u32)>) -> TeamReport {
    counts.retain(|(_, fielded, _)| *fielded > 0);
    counts.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then(a.0.risen().cmp(&b.0.risen()))
            .then(a.0.brush().cmp(&b.0.brush()))
    });
    let fielded: u32 = counts.iter().map(|(_, f, _)| *f).sum();
    let survived: u32 = counts.iter().map(|(_, _, a)| *a).sum();
    let mut rows: Vec<UnitRow> = counts
        .iter()
        .map(|(key, f, a)| UnitRow {
            brush: key.brush(),
            name: key.name(),
            fielded: *f,
            survived: *a,
            total: false,
        })
        .collect();
    if rows.len() > 1 {
        rows.push(UnitRow {
            brush: u32::MAX,
            name: Cow::Borrowed(copy::TOTAL),
            fielded,
            survived,
            total: true,
        });
    }
    TeamReport {
        team,
        rows,
        fielded,
        survived,
    }
}

/// A brush's display name (`data::BRUSHES`), or the empty string for an unknown id.
pub fn brush_name(brush: u32) -> &'static str {
    crate::data::BRUSHES
        .iter()
        .find(|b| b.id.0 == brush)
        .map(|b| b.name)
        .unwrap_or("")
}
