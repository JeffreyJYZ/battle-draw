//! The extracted per-unit morale table.
//!
//! Split from `morale.rs` so the data stays separate from the formula that
//! consumes it.

use super::fear::SCALE;

/// One unit's extracted morale block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Morale {
    pub baseline: f32,
    pub odds_weight: f32,
    pub fear_weight: f32,
    pub casualty_weight: f32,
    pub wound_weight: f32,
    pub hit_shock: f32,
    pub can_break: bool,
    pub break_at: f32,
    pub rally_at: f32,
    pub min_flee_time: f32,
    pub drop_rate: f32,
    pub recover_rate: f32,
    /// Extracted `deathFear` (`e.g. 12394`): the fear splat radius-weighted onto
    /// the field when this unit dies, times [`SCALE`].
    pub death_fear: f32,
    /// Extracted `panicFear` (`e.g. 12405`): the fear splatted when this unit's
    /// morale breaks and it flees (`c3e6031.pretty.js:6133-6138`), times [`SCALE`].
    pub panic_fear: f32,
    /// Extracted `holdsNerve(t, i)` (`c3:23349-23352`): declared by the Giant
    /// while it winds up or carries, so a morale break waits for that state.
    pub holds_nerve: bool,
}

/// Never breaks and never rallies: the extracted default for a unit with no
/// morale block of its own (`canBreak: !1`, `c3e6031.pretty.js:14751`).
pub const STEADY: Morale = Morale {
    baseline: 1.0,
    odds_weight: 0.0,
    fear_weight: 0.0,
    casualty_weight: 0.0,
    wound_weight: 0.0,
    hit_shock: 0.0,
    can_break: false,
    break_at: 0.0,
    rally_at: 1.0,
    min_flee_time: 0.0,
    drop_rate: 1.0,
    recover_rate: 1.0,
    // The shared base block's fear weights were not extracted, so an
    // unlisted body splats nothing.
    death_fear: 0.0,
    panic_fear: 0.0,
    holds_nerve: false,
};

/// Per-unit morale block. A table row, not a twelve-argument call site.
#[allow(clippy::too_many_arguments)]
const fn m(
    baseline: f32,
    odds: f32,
    fear: f32,
    casualty: f32,
    wound: f32,
    hit_shock: f32,
    break_at: f32,
    rally_at: f32,
    min_flee: f32,
    drop: f32,
    recover: f32,
    death_fear: f32,
    panic_fear: f32,
) -> Morale {
    Morale {
        baseline,
        odds_weight: odds,
        // The table's fear numbers are the extraction's, scaled down by the
        // port's [`SCALE`] so the field stays visible without routing armies.
        fear_weight: fear * SCALE,
        casualty_weight: casualty,
        wound_weight: wound,
        hit_shock,
        can_break: true,
        break_at,
        rally_at,
        min_flee_time: min_flee,
        drop_rate: drop,
        recover_rate: recover,
        death_fear: death_fear * SCALE,
        panic_fear: panic_fear * SCALE,
        holds_nerve: false,
    }
}

/// The Soldier block shared through `n(466)` with the ranged backline and
/// the base the Giant spreads (`m466:68-84`).
const SOLDIER: Morale = m(
    0.82, 0.55, 0.0, 0.0, 0.0, 0.0, 0.22, 0.55, 2.5, 3.2, 0.2, 1.0, 0.5,
);

/// Units whose extraction declares a morale block. A `canBreak: !1` block
/// still carries the display target and fear splat; an unlisted unit keeps
/// [`STEADY`]. Lines: Soldier `12391`, Roman `5564`, Ape `17284`, Cheetah
/// `23160`, Cavalry `15588`, Rat `13877`, Ninja `22826` (breakAt only), plus
/// the shared backline and non-breaking blocks cited on their arms.
pub fn for_unit(name: &str) -> Morale {
    match name {
        // module466.txt:68-84, shared by the backline through `n(466)`:
        // Flamethrower `:4799`, Grenadier `:4930`, Sniper `:20501`,
        // Archer `:22295`, Mage `:19174`, Necromancer `:18349`.
        "Soldier" | "Flamethrower" | "Grenadier" | "Sniper" | "Archer" | "Mage" | "Necromancer" => {
            SOLDIER
        }
        // The Giant spreads that block with its own baseline, odds, hitShock
        // and breakAt, and holds its nerve through wind-up/carry (`:21396-21402`,
        // `:23349-23352`).
        "Giant" => Morale {
            baseline: 1.0,
            odds_weight: 0.1,
            hit_shock: 0.0,
            break_at: 0.08,
            holds_nerve: true,
            ..SOLDIER
        },
        // c3e6031.pretty.js:5564
        "Roman" => m(
            0.92, 0.4, 0.0, 0.0, 0.0, 0.0, 0.2, 0.5, 2.0, 2.5, 0.35, 0.5, 0.3,
        ),
        // c3e6031.pretty.js:17284
        "Ape" => m(
            0.85, 0.25, 0.06, 0.15, 0.35, 0.03, 0.12, 0.45, 3.0, 2.5, 0.12, 0.35, 0.25,
        ),
        // c3e6031.pretty.js:23160
        "Cheetah" => m(
            0.85, 0.45, 0.05, 0.1, 0.25, 0.03, 0.3, 0.45, 2.5, 3.0, 0.35, 0.2, 0.1,
        ),
        // c3e6031.pretty.js:15588 (`morale: I`, the mounted block)
        "Cavalry" => m(
            0.9, 0.25, 0.05, 0.3, 0.3, 0.02, 0.18, 0.5, 2.5, 2.0, 0.3, 0.5, 0.3,
        ),
        // c3e6031.pretty.js:13877
        "Rat" => m(
            0.85, 0.08, 0.05, 0.04, 0.0, 0.03, 0.15, 0.5, 1.0, 4.0, 0.5, 0.4, 0.3,
        ),
        // c3e6031.pretty.js:22826 overrides only breakAt 0.12 and oddsWeight
        // 0.3; the rest is the shared module466 block (module466.txt:68-84),
        // whose hitShock is 0 (`:74`). The old 0.02 here was unsupported.
        "Ninja" => m(
            0.9, 0.3, 0.02, 0.02, 0.2, 0.0, 0.12, 0.5, 2.0, 3.0, 0.3, 0.2, 0.0,
        ),
        // Non-breaking blocks live in `morale_table_nonbreak.rs`; an unlisted
        // unit keeps `STEADY`.
        _ => super::morale_table_nonbreak::for_unit(name).unwrap_or(STEADY),
    }
}

/// The fear a body splats when it dies and when it panics, `(deathFear,
/// panicFear)` (`c3e6031.pretty.js:6613`, `:6133`), times [`SCALE`]. The morale
/// table above carries the units that can break; the blocks of the others are
/// listed here as far as the extraction states them. A unit whose block does
/// not state them splats nothing rather than a guessed number.
pub fn fear_weights(name: &str) -> (f32, f32) {
    let m = for_unit(name);
    if m.can_break {
        return (m.death_fear, m.panic_fear);
    }
    super::morale_table_nonbreak::fear(name)
}

/// The bundle's near-miss morale suppression (`c3e6031.pretty.js:6336-6337`),
/// applied by `B.x` (`tt`, `:11228-11235`). Only Ape `0.02` (`:17291`) and
/// Cavalry `0.01` (`:15595`) declare a nonzero value; the other ten `c3`
/// declarations (`:1491`, `:2149`, `:5233`, `:5571`, `:12398`, `:15268`,
/// `:20827`, `:21400`, `:22519`, `:23167`) and `module466.txt:75` are 0. A
/// name-keyed helper covers every shipped def without a new `Morale` field.
pub fn suppression(name: &str) -> f32 {
    match name {
        "Ape" => 0.02,
        "Cavalry" => 0.01,
        _ => 0.0,
    }
}
