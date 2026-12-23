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
//! `fear` is the sample of the fear field at a unit's feet (`6092`); `casualtyRatio`
//! is that of the unit's cohort (`6107`, `2867`).

pub use super::morale_table::{Morale, STEADY, for_unit};

/// Extracted: flee starts below this fraction of max HP
/// (`c3e6031.pretty.js:4319`, `u.hp[t] < 0.5 * u.maxHp[t]`).
pub const FLEE_HP_RATIO: f32 = 0.5;

/// Target morale for this tick, per the extracted formula
/// (`c3e6031.pretty.js:6111-6114`):
///
/// ```text
/// f = baseline*bravery - max(0, odds-1)*oddsWeight - fear*fearWeight
///     - casualty*casualtyWeight - wound*woundWeight
/// ```
///
/// `odds` is the enemy-to-ally strength ratio the extraction tracks in
/// `u.odds[i]`; `fear` is the sampled fear field at the unit's feet (`:6092`)
/// and `casualty` its cohort's `casualtyRatio` (`:6107`, `:2867`). `bravery` is
/// the per-unit draw from [`bravery`].
pub fn target(m: &Morale, bravery: f32, hp_ratio: f32, odds: f32, fear: f32, casualty: f32) -> f32 {
    let wound = 1.0 - hp_ratio;
    let f = m.baseline * bravery
        - (odds - 1.0).max(0.0) * m.odds_weight
        - fear * m.fear_weight
        - casualty * m.casualty_weight
        - wound * m.wound_weight;
    f.clamp(0.0, 1.0)
}

/// Extracted `u.bravery[i] = rng.range(0.85, 1.15)` (`c3e6031.pretty.js:6934`),
/// stamped once when the unit is created and never resampled.
pub const BRAVERY_LO: f32 = 0.85;
pub const BRAVERY_HI: f32 = 1.15;

/// Draw a unit's bravery from the extracted range.
pub fn bravery(rng: &mut super::rng::Rng) -> f32 {
    rng.range(BRAVERY_LO, BRAVERY_HI)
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

/// Extracted break guard (`c3e6031.pretty.js:6123-6132`): the `state != Flee`
/// term is handled by `state::decide_full`, which keeps a fleeing unit in Flee
/// until it rallies. The dynamic `holdsNerve` hook is the Cheetah's
/// (`c3:23349-23352`) and is asked by the caller, since only a live unit can
/// answer it.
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
        let full = target(&s, 1.0, 1.0, 1.0, 0.0, 0.0);
        let hurt = target(&s, 1.0, 0.2, 1.0, 0.0, 0.0);
        assert!(hurt < full);
    }

    /// The casualty term reads a real cohort ratio and lowers the target.
    #[test]
    fn casualties_lower_the_morale_target() {
        let a = for_unit("Ape"); // casualtyWeight 0.15
        let fresh = target(&a, 1.0, 1.0, 1.0, 0.0, 0.0);
        let mauled = target(&a, 1.0, 1.0, 1.0, 0.0, 0.5); // half the cohort dead
        assert!(mauled < fresh, "casualties must cost morale");
        assert!((fresh - mauled - 0.15 * 0.5).abs() < 1e-6);
    }

    /// The fear term reads the sampled fear field.
    #[test]
    fn fear_lowers_the_morale_target() {
        let c = for_unit("Cheetah"); // a breaker with a nonzero fearWeight
        let calm = target(&c, 1.0, 1.0, 1.0, 0.0, 0.0);
        let afraid = target(&c, 1.0, 1.0, 1.0, 1.0, 0.0);
        assert!(afraid < calm);
        assert!((calm - afraid - c.fear_weight).abs() < 1e-6);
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
