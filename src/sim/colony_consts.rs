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

/// Extracted digger cap `Zt[e] < 3` (`c3e6031.pretty.js:4680`): at most three
/// ants are in the `Digging` sub-state at once (`Zt` counts them at `:6749`).
pub const DIGGER_CAP: u32 = 3;

/// Extracted digging timer `Yt.f`, resolved as `E = 3` (`module527.txt:64`,
/// used at `c3e6031.pretty.js:4752`): a digger works for
/// `3 * rng.range(0.6, 1.4)` seconds before it walks home.
pub const DIG_TIMER: f32 = 3.0;

/// Extracted re-arm after a digging pour,
/// `col.nextOut[e] = v + 0.6 * t.rng.range(0.6, 1.4)` (`c3e6031.pretty.js:4684`).
pub const DIG_REARM: f32 = 0.6;

/// Extracted excavation rate, `col.dug[n] += (1/60) * 2` every engaged tick
/// (`module527.txt:315`): two dug points a second.
pub const DUG_PER_TICK: f32 = 2.0 / 60.0;

/// Extracted size floor divisor, `Math.sqrt(col.dug[e] / 16)`
/// (`c3e6031.pretty.js:4569`): sixteen dug points buy one size step.
pub const DUG_PER_SIZE: f32 = 16.0;

/// Extracted forage gate `Vt[e] < 4` (`c3e6031.pretty.js:4687`): at most four
/// ants are out foraging or returning at once.
pub const FORAGE_OUT_CAP: u32 = 4;

/// Extracted pour cadence `col.nextOut[e] = v + 1.6 * rng.range(0.6, 1.4)`
/// (`c3e6031.pretty.js:4695`).
pub const POUR_INTERVAL: f32 = 1.6;

/// Extracted alarm pour cadence, `col.nextPour[e] = v + 0.08` (`:4657`).
pub const ALARM_POUR: f32 = 0.08;

/// Extracted alarm window, `col.alarmUntil[e] = time + N` with `N = 5`
/// (`module527.txt:375`, `:449`, `:369`).
pub const ALARM_HOLD: f32 = 5.0;

/// Extracted `M = 110` (`module527.txt:63`): the base reach at which a colony
/// arms against a foe, before the hill's own radius (`c3e6031.pretty.js:14818`).
pub const ANT_ARM: f32 = 110.0;

/// Extracted scouting reach `40` (`c3e6031.pretty.js:14819`): a colony with no
/// hill yet arms on a fixed 40 px instead of the hill radius.
pub const SCOUT_ARM: f32 = 40.0;

/// Extracted corpse claim radius: the `nt` claim scan takes a body within 300 px
/// of the hill, or 600 px for the colony that already owns it
/// (`c3e6031.pretty.js:4723-4724`).
pub const CORPSE_RADIUS: f32 = 300.0;

/// Extracted corpse claim drop: a claim older than 90 s is released
/// (`c3e6031.pretty.js:4604`, `time - col.claimedAt[q] > 90`).
pub const CLAIM_HOLD: f32 = 90.0;

/// Extracted bank for one corpse, `Yt.g * mass` (`c3e6031.pretty.js:4424`).
/// `Yt.g` is module 527's export `g` (`module527.txt:12-13`), which resolves to
/// `j = 3` (`:74`). A burning corpse banks half (`:4424`, `c ? 0.5 : 1`).
pub const CORPSE_FOOD: f32 = 3.0;

/// Extracted burning-corpse bank multiplier (`c3e6031.pretty.js:4424`).
pub const CORPSE_BURNED: f32 = 0.5;

/// Extracted plague window a sick corpse hands the colony,
/// `col.plague[e] = 20` (`c3e6031.pretty.js:4427`). It drains one frame at a
/// time (`:4590`) and each pour inside it infects an ant on a 50% roll (`:4739`).
pub const CORPSE_PLAGUE: f32 = 20.0;

/// Extracted `mass` fallback when a corpse's definition is missing: `:4422`
/// reads `r ? r.mass : 1`.
pub const CORPSE_MASS_FALLBACK: f32 = 1.0;

/// Extracted corpse-pour cadence, `col.nextOut[e] = v + 0.15` after the colony
/// pours a `Carrying` ant (`c3e6031.pretty.js:4675`).
pub const CARRY_POUR: f32 = 0.15;

/// Extracted reach at which a `Carrying` ant banks its corpse,
/// `v < 0.5 * size[s] + 6` (`c3e6031.pretty.js:4627`); 6 is the floor for a
/// corpse of no size.
pub const CARRY_REACH: f32 = 6.0;

/// Extracted gather ring for a corpse's haulers, `dist(ant, corpse) < 14`
/// (`c3e6031.pretty.js:6762`): one `Ut[q]` for every hauler this close, and the
/// bank waits until `Ut[q]` reaches the wanted count (`:4621`).
pub const HAULER_RING: f32 = 14.0;

/// Extracted claim staleness: `time - col.claimedAt[q] > 90` drops the claim and
/// releases the corpse (`c3e6031.pretty.js:4604-4610`).
pub const CLAIM_DROP: f32 = 90.0;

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
