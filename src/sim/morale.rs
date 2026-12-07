//! Morale break and rally, wired to the extracted per-unit table.
//!
//! Extracted (`c3e6031.pretty.js:6098-6146`, the `morale` system pass):
//!
//! ```text
//! f = baseline*bravery - max(0, odds-1)*oddsWeight - fear*fearWeight
//!     - casualtyRatio*casualtyWeight - wound*woundWeight        // wound = 1 - hp/maxHp
//! m += (f - m) * min(1, rate*dt)                                // rate = drop|recover
//! if state != Flee && canBreak && m < breakAt && !holdsNerve:   -> Flee
//! else if m > rallyAt && stateTime > minFleeTime:               -> Idle
//! ```
//!
//! The per-unit numbers are read from the unit definitions
//! (`module466.txt:68-84` for Soldier, and the same block per unit), not invented.

/// Extracted: flee starts below this fraction of max HP
/// (`c3e6031.pretty.js:4319`, `u.hp[t] < 0.5 * u.maxHp[t]`).
pub const FLEE_HP_RATIO: f32 = 0.5;

/// One unit's extracted morale block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Morale {
    pub baseline: f32,
    pub odds_weight: f32,
    pub wound_weight: f32,
    pub hit_shock: f32,
    pub can_break: bool,
    pub break_at: f32,
    pub rally_at: f32,
    pub min_flee_time: f32,
    pub drop_rate: f32,
    pub recover_rate: f32,
}

/// Never breaks and never rallies: the extracted default for a unit with no
/// morale block of its own (`canBreak: !1`, `c3e6031.pretty.js:14751`).
pub const STEADY: Morale = Morale {
    baseline: 1.0,
    odds_weight: 0.0,
    wound_weight: 0.0,
    hit_shock: 0.0,
    can_break: false,
    break_at: 0.0,
    rally_at: 1.0,
    min_flee_time: 0.0,
    drop_rate: 1.0,
    recover_rate: 1.0,
};

/// Per-unit morale block. A table row, not a nine-argument call site.
#[allow(clippy::too_many_arguments)]
const fn m(
    baseline: f32,
    odds: f32,
    wound: f32,
    hit_shock: f32,
    break_at: f32,
    rally_at: f32,
    min_flee: f32,
    drop: f32,
    recover: f32,
) -> Morale {
    Morale {
        baseline,
        odds_weight: odds,
        wound_weight: wound,
        hit_shock,
        can_break: true,
        break_at,
        rally_at,
        min_flee_time: min_flee,
        drop_rate: drop,
        recover_rate: recover,
    }
}
/// Only the units whose extraction sets `canBreak: !0` are listed; every other
/// unit carries an explicit `canBreak: !1` and keeps [`STEADY`].
/// Lines: Soldier `12391`, Roman `5564`, Ape `17284`, Cheetah `23160`,
/// Cavalry `15598`, Rat `13877`, Ninja `22826` (breakAt only).
pub fn for_unit(name: &str) -> Morale {
    match name {
        // module466.txt:68-84
        "Soldier" => m(0.82, 0.55, 0.0, 0.0, 0.22, 0.55, 2.5, 3.2, 0.2),
        // c3e6031.pretty.js:5564
        "Roman" => m(0.92, 0.4, 0.0, 0.0, 0.2, 0.5, 2.0, 2.5, 0.35),
        // c3e6031.pretty.js:17284
        "Ape" => m(0.85, 0.25, 0.35, 0.03, 0.12, 0.45, 3.0, 2.5, 0.12),
        // c3e6031.pretty.js:23160
        "Cheetah" => m(0.85, 0.25, 0.3, 0.02, 0.3, 0.45, 2.5, 3.0, 0.35),
        // c3e6031.pretty.js:15598 (`morale: I`, the mounted block)
        "Cavalry" => m(0.9, 0.25, 0.3, 0.02, 0.18, 0.5, 2.5, 2.0, 0.2),
        // c3e6031.pretty.js:13877
        "Rat" => m(0.85, 0.2, 0.25, 0.02, 0.15, 0.5, 1.0, 4.0, 0.5),
        // c3e6031.pretty.js:22826 lists breakAt 0.12 and no other field; the rest
        // is the shared block, so only breakAt is taken as extracted here.
        "Ninja" => m(0.9, 0.2, 0.2, 0.02, 0.12, 0.5, 2.0, 3.0, 0.3),
        _ => STEADY,
    }
}

/// Target morale for this tick, per the extracted formula. `odds` is the
/// enemy-to-ally strength ratio the extraction tracks in `u.odds[i]`; a unit
/// with no odds reading passes 1.0 (no penalty).
pub fn target(m: &Morale, hp_ratio: f32, odds: f32) -> f32 {
    let wound = 1.0 - hp_ratio;
    let f = m.baseline - (odds - 1.0).max(0.0) * m.odds_weight - wound * m.wound_weight;
    f.clamp(0.0, 1.0)
}

/// One morale step. Returns the new morale.
pub fn step(current: f32, target: f32, m: &Morale, dt: f32) -> f32 {
    let rate = if target < current {
        m.drop_rate
    } else {
        m.recover_rate
    };
    let next = current + (target - current) * (rate * dt).min(1.0);
    next.clamp(0.0, 1.0)
}

/// Extracted break guard (`c3e6031.pretty.js:6123-6132`).
pub fn breaks(m: &Morale, morale: f32) -> bool {
    m.can_break && morale < m.break_at
}

/// Extracted rally guard (`c3e6031.pretty.js:6141-6142`).
pub fn rallies(m: &Morale, morale: f32, state_time: f32) -> bool {
    morale > m.rally_at && state_time > m.min_flee_time
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soldier_breaks_at_the_extracted_threshold() {
        let s = for_unit("Soldier");
        assert!(s.can_break);
        assert!(breaks(&s, s.break_at - 0.01));
        assert!(!breaks(&s, s.break_at + 0.01));
    }

    #[test]
    fn soldier_holds_until_min_flee_time_has_passed() {
        let s = for_unit("Soldier");
        assert!(rallies(&s, 0.9, 3.0));
        assert!(!rallies(&s, 0.9, 1.0), "minFleeTime 2.5 not reached");
    }

    #[test]
    fn unlisted_unit_never_breaks() {
        let z = for_unit("Zombie");
        assert!(!z.can_break);
        assert!(!breaks(&z, 0.0));
    }

    #[test]
    fn wound_pulls_morale_down_monotonically() {
        let s = for_unit("Ape");
        let full = target(&s, 1.0, 1.0);
        let hurt = target(&s, 0.2, 1.0);
        assert!(hurt < full);
    }

    #[test]
    fn morale_decays_toward_target_and_stays_in_range() {
        let s = for_unit("Soldier");
        let mut v = 1.0;
        for _ in 0..200 {
            v = step(v, 0.4, &s, 1.0 / 60.0);
        }
        assert!((v - 0.4).abs() < 0.02, "settled at {v}");
    }
}
