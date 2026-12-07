//! The extracted colony numbers: hatch cadence, caps, food cost and the soldier
//! share. Split from `colony.rs` so the loop reads as behaviour, not constants.

// The extracted colony state enum (`module527.txt:65-71`), all six reachable:
// `Home` is the resting default, `Digging` while an ant expands the hill,
// `Defending` under threat, `Foraging` while out gathering, `Returning` while
// walking food home, and `Carrying` while hauling a corpse.
pub const HOME: u8 = 0;
pub const DIGGING: u8 = 1;
pub const DEFENDING: u8 = 2;
pub const FORAGING: u8 = 3;
pub const RETURNING: u8 = 4;
pub const CARRYING: u8 = 5;

/// Extracted `Yt.e`, resolved in module 527 as `T = 3` (`module527.txt:75`,
/// used at `:4724` as `u.timer[i] = t.time + Yt.e`). This is the egg hatch
/// interval: the colony lays eggs and a larva emerges every 3 s.
pub const HATCH_INTERVAL: f32 = 3.0;

/// Legacy name for [`HATCH_INTERVAL`], kept so existing call sites read.
pub const SPAWN_HOLD: f32 = HATCH_INTERVAL;

/// Extracted live-ant ceiling per colony, `Qt[e] < 15`
/// (`c3e6031.pretty.js:4664`, `:4675`).
pub const LIVE_CAP: u32 = 15;

/// Legacy name for [`LIVE_CAP`].
pub const MAX_ALIVE: u32 = LIVE_CAP;

/// Extracted food cost of one egg, `col.food[e] >= 1.5`
/// (`c3e6031.pretty.js:4580`, `col.food[e] -= 1.5; col.eggs[e]++`).
pub const FOOD_PER_EGG: f32 = 1.5;

/// Extracted egg backlog (`:4580`, `n + col.eggs[e] < 40`).
pub const EGG_CAP: u32 = 40;

/// Extracted soldier share: once `n >= 16`, a hatch is a soldier while fewer
/// than `0.2 * (n + 1)` are soldiers (`c3e6031.pretty.js:4584`).
pub const SOLDIER_FROM: u32 = 16;
pub const SOLDIER_SHARE: f32 = 0.2;

/// Extracted digger target `A = min(15, 2 + floor(c / 3))`
/// (`c3e6031.pretty.js:4664`), where `c` is the colony's indoor count.
pub fn digger_target(indoors: u32) -> u32 {
    (2 + indoors / 3).min(LIVE_CAP)
}

/// Extracted forage gate `Vt[e] < 4` (`c3e6031.pretty.js:4687`): at most four
/// ants are out foraging or returning at once.
pub const FORAGE_OUT_CAP: u32 = 4;

/// Extracted pour cadence `col.nextOut[e] = v + 1.6 * rng.range(0.6, 1.4)`
/// (`c3e6031.pretty.js:4695`).
pub const POUR_INTERVAL: f32 = 1.6;

/// Extracted forager travel budget, `u.timer[i] = v + 14` (`:4694`).
pub const FORAGE_BUDGET: f32 = 14.0;

/// The bundle's `_ = 1.4` (`module527.txt:73`): the pause an ant spends at its
/// forage point before turning home (`module527.txt:274-278`).
pub const FORAGE_PAUSE: f32 = 1.4;

/// Extracted pour distance `c = 60 + 240 * sqrt(rng.next())`
/// (`c3e6031.pretty.js:4688`).
pub const FORAGE_MIN: f32 = 60.0;
pub const FORAGE_SPAN: f32 = 240.0;

/// Extracted arrival test at the hill, `E < 5` (`module527.txt:341`).
pub const HOME_EPS: f32 = 5.0;

/// Extracted forage radius `r < 8` still counts as "at the patch"
/// (`module527.txt:274-279`), and `r < 12` is what earns a `Returning` rather
/// than an empty-handed walk home (`:278`).
pub const FORAGE_ARRIVED: f32 = 8.0;
pub const FORAGE_NEAR: f32 = 12.0;
