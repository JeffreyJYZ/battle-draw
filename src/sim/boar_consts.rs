//! The Boar's extracted numbers (`c3e6031.pretty.js:22464-22732`), split from
//! [`super::boar`] so each file stays under the repo cap.

/// Extracted `E`/`O` (`:22464-22465`): the two roles, main and flank.
pub const ROLE_MAIN: u8 = 0;
pub const ROLE_FLANK: u8 = 1;
/// Extracted `A` (`:22450`) = the trample profile's `minSpeed` (`:22454`).
pub const MIN_SPEED: f32 = super::super::specials::BOAR_MIN_SPEED;
/// Extracted `k` (`:22449`) = the trample profile's `fullSpeed` (`:22453`).
pub const FULL_SPEED: f32 = super::super::specials::BOAR_FULL_SPEED;
/// Extracted `j` (`:22729`): the Idle water seek starts below 85% HP.
pub const WATER_SEEK_HP: f32 = 0.85;
/// Extracted `T` (`:22730`): how far the Idle water seek looks.
pub const WATER_SEEK_REACH: f32 = 200.0;
/// Extracted `L` (`:22732`): the Idle wander neighbour reach.
pub const WANDER_REACH: f32 = 34.0;
/// Extracted `N`'s Alert hold (`:22737`): base plus bravery term plus jitter.
pub const ALERT_BASE: f32 = 0.2;
pub const ALERT_BRAVERY: f32 = 0.9;
pub const ALERT_BRAVERY_CAP: f32 = 1.2;
pub const ALERT_JITTER: f32 = 0.35;
/// Extracted `P(t,i,6)` (`:22738`, `:22723`) cohort alarm seconds, also
/// [`super::super::state::BOAR_COHORT_ALERT`].
pub const COHORT_ALARM: f32 = super::super::state::BOAR_COHORT_ALERT;
/// Extracted role draw (`:22546`): a Boar is a flanker with probability 0.35.
pub const FLANK_CHANCE: f32 = 0.35;
/// Extracted `u.timer[i] = t.rng.range(0, 3)` (`:22544`).
pub const INIT_TIMER_MAX: f32 = 3.0;
