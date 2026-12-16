//! Non-breaking morale blocks, split from `morale_table.rs` so the table stays
//! under the repo's per-file cap. A `canBreak: !1` block still carries the
//! display target and the death-fear splat; only the break arm is off.
//!
//! Lines: Boar `c3:22512-22527`, Alligator `:2142-2157`, Snake `:20820-20835`,
//! Ant `:14751`.

use super::fear::SCALE;
use super::morale_table::Morale;

#[allow(clippy::too_many_arguments)]
const fn n(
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
        fear_weight: fear * SCALE,
        casualty_weight: casualty,
        wound_weight: wound,
        hit_shock,
        can_break: false,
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

pub(super) fn for_unit(name: &str) -> Option<Morale> {
    match name {
        "Boar" => Some(n(
            0.9, 0.1, 0.04, 0.15, 0.8, 0.02, 0.2, 0.5, 3.0, 3.0, 0.1, 0.4, 0.2,
        )),
        "Alligator" => Some(n(
            0.9, 0.1, 0.03, 0.05, 0.5, 0.02, 0.15, 0.5, 3.0, 2.0, 0.1, 0.2, 0.2,
        )),
        "Snake" => Some(n(
            0.9, 0.1, 0.03, 0.05, 0.3, 0.02, 0.15, 0.5, 3.0, 2.0, 0.1, 0.2, 0.2,
        )),
        "Ant" => Some(n(
            1.0, 0.55, 0.0, 0.0, 0.0, 0.0, 0.22, 0.55, 2.5, 3.2, 0.2, 0.1, 0.5,
        )),
        _ => None,
    }
}

pub(super) fn fear(name: &str) -> (f32, f32) {
    match name {
        "Alligator" => (0.2 * SCALE, 0.2 * SCALE), // c3:2145-2157
        "Boar" => (0.4 * SCALE, 0.2 * SCALE),      // c3:22526-22527
        "Snake" => (0.2 * SCALE, 0.2 * SCALE),     // c3:20833-20835
        // `:14751` overrides the shared block's deathFear with 0.1; the
        // inherited panicFear is inert while `canBreak` is false.
        "Ant" => (0.1 * SCALE, 0.5 * SCALE),
        // Read as zero: the Piranha and the Zombie declare 0 for both.
        "Piranha" | "Zombie" => (0.0, 0.0),
        _ => (0.0, 0.0),
    }
}
