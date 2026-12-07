//! The extracted outcome bands (`c3e6031.pretty.js:9938-9943`) and the win grace.
//!
//! Split from `battle.rs` so the result classification stays separate from the
//! round loop that produces it.

/// Extracted win grace: a side at zero must stay at zero this long before the
/// win is called (`c3e6031.pretty.js:10455`, `t.time - this.overSince >= 1.2`).
pub const WIN_GRACE: f32 = 1.2;

/// Extracted perception cadence (module 380's `n = 2`, `m = 6`; used as
/// `nextThink = tick + (w.m - w.n) + rng.int(2 * w.n + 1)`, so a unit looks
/// every 4 to 8 ticks, `c3e6031.pretty.js:6043`, `:10859-10860`).
pub const THINK_MIN_TICKS: u64 = 4;
pub const THINK_JITTER_TICKS: u64 = 5;

/// Extracted `jt()` threshold: `r >= 0.5` is decisive (`:9939`).
pub const DECISIVE_RATIO: f32 = 0.5;
/// Extracted `jt()` threshold: `r < 0.15` is pyrrhic (`:9941`).
pub const PYRRHIC_RATIO: f32 = 0.15;

/// Extracted outcome bands (`c3e6031.pretty.js:9938-9943`): the winner's
/// surviving ratio against what it fielded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// `r >= 0.5`
    Decisive,
    /// `r < 0.15`
    Pyrrhic,
    /// anything between
    Victory,
    /// no winner yet
    Ongoing,
    /// both sides at zero
    MutualDestruction,
}

impl Band {
    /// The band for a surviving-strength ratio, exactly as `jt()` bands it.
    pub fn of(winner: Option<u8>, ratio: f32) -> Band {
        match winner {
            None => Band::Ongoing,
            Some(_) => {
                if ratio >= DECISIVE_RATIO {
                    Band::Decisive
                } else if ratio < PYRRHIC_RATIO {
                    Band::Pyrrhic
                } else {
                    Band::Victory
                }
            }
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Band::Decisive => "Decisive victory",
            Band::Pyrrhic => "Pyrrhic victory",
            Band::Victory => "Victory",
            Band::Ongoing => "Ongoing",
            Band::MutualDestruction => "Mutual destruction",
        }
    }
}
