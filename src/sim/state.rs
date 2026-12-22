//! Six-state AI machine, ported from the extracted state enum.
//!
//! States and thresholds come from `SIM-EXTRACTION.md` §2:
//! `Idle, Advance, Engage, Alert, Charge, Flee`. The extract gives the enum and
//! the guards it reads but not every timer, so the timers below are marked as
//! reconstructed rather than extracted.

pub const IDLE: u8 = 0;
pub const ADVANCE: u8 = 1;
pub const ENGAGE: u8 = 2;
pub const ALERT: u8 = 3;
pub const CHARGE: u8 = 4;
pub const FLEE: u8 = 5;

/// Extracted `Gt` (`c3e6031.pretty.js:4318-4320`): "already fleeing or hurt".
///
/// This is a **threat-weighting helper**, not a state rule. The bundle's only
/// generic entry to Flee is the morale break (`:6123-6132`); HP reaches it
/// through the morale wound term (`:6108`, `:6115`). Reading it as a forced
/// Flee pinned wounded units at the field edge with no way to rally
/// (`:6141-6143` sits behind the same test), which is a stall the reference
/// cannot reach.
pub use super::morale::FLEE_HP_RATIO;

/// Reconstructed: how long Alert is held before committing to Advance.
pub const ALERT_HOLD: f32 = 0.4;

/// Extracted `P(t, i, 6)` (`c3e6031.pretty.js:22740-22742`): a Boar that snaps
/// to Alert from a heard shot sets its whole cohort's alarm to 6 seconds,
/// which widens every member's sight (`n.alert[g] > 0`, `:6055`).
pub const BOAR_COHORT_ALERT: f32 = 6.0;

/// Reconstructed: Charge's entry hold for the generic machine and the ant
/// strike's hold (`melee::strike`). It is not the Cavalry hold, which reads its
/// own `sub_state`/`timer` (`c3e6031.pretty.js:15701-15720`, `:15898-15899`).
pub const CHARGE_HOLD: f32 = 0.95;

/// Port-only: the factor a target re-acquisition uses while Engaging to keep a
/// target it already holds. Not the weapon-range hysteresis below.
pub const DISENGAGE: f32 = 1.5;

/// Extracted `H(t,i,e,n)` (`c3e6031.pretty.js:12958-12962`): while Engaging the
/// exit threshold is `1.1 * range + 6`, not `1.5 * radii-inflated reach`.
pub const DISENGAGE_SCALE: f32 = 1.1;
pub const DISENGAGE_BONUS: f32 = 6.0;

/// The centre distance past which an Engaging unit leaves the state. Soldier:
/// `1.1 * 230 + 6 = 259` (the old `1.5 * 247.26 = 370.89`).
pub fn disengage_range(engage: f32) -> f32 {
    DISENGAGE_SCALE * engage + DISENGAGE_BONUS
}

// ===== Ant sub-states, from the extracted ant brain (`module527.txt:65-71`) =====
/// `O.Home` — the default: wander near the hill / engage.
pub const ANT_HOME: u8 = 0;
/// `O.Digging` — intent stance.
pub const ANT_DIGGING: u8 = 1;
/// `O.Defending` — hold the hill, charge a foe.
pub const ANT_DEFENDING: u8 = 2;
/// `O.Foraging` — walk to the aim point.
pub const ANT_FORAGING: u8 = 3;
/// `O.Returning` — home with something.
pub const ANT_RETURNING: u8 = 4;
/// `O.Carrying` — the retreat-on-damage state (`module527.txt:537`, `23353`).
pub const ANT_CARRYING: u8 = 5;

/// Extracted carry retreat: `2 === u.subState[i] && n >= 0.3 * u.maxHp[i]`
/// triggers `L` (a retreat to Home for 2.5 s). The mid-strike sub-state value
/// the ant sets is `2` (`c3e6031.pretty.js:23433`).
pub const CARRY_HOLD: u8 = 2;
/// Extracted retreat fraction of max HP (`23355`).
pub const RETREAT_DAMAGE_FRACTION: f32 = 0.3;
/// Extracted retreat hold `2.5` s (`23445`, `L`).
pub const RETREAT_HOLD: f32 = 2.5;

pub struct Ctx {
    pub hp_ratio: f32,
    pub dist: Option<f32>,
    pub engage_range: f32,
    pub alert_range: f32,
}

/// Pure decision function: current state + context -> next state.
/// Returns the next state; the caller owns timers.
///
/// HP alone never sends a unit to Flee. `Gt` (`c3e6031.pretty.js:4319`) only
/// weights threat acquisition; the morale break is the sole generic entry
/// (`:6123-6132`), and HP reaches it through the wound term of the morale
/// target (`:6108`, `:6115`). A forced Flee from HP could never rally
/// (`:6141-6143`), so a wounded remnant fled forever and pinned at the edge.
pub fn decide(current: u8, ctx: &Ctx, now: f32, timer: f32) -> u8 {
    // A unit that has recovered is pulled back to Idle, which then re-decides.
    let current = if current == FLEE { IDLE } else { current };
    if current == CHARGE {
        return if now < timer { CHARGE } else { ENGAGE };
    }
    let dist = match ctx.dist {
        Some(d) => d,
        None => return IDLE,
    };
    match current {
        IDLE => {
            if dist <= ctx.engage_range {
                ENGAGE
            } else if dist <= ctx.alert_range {
                ALERT
            } else {
                ADVANCE
            }
        }
        ALERT => {
            if dist <= ctx.engage_range {
                ENGAGE
            } else if now >= timer {
                ADVANCE
            } else {
                ALERT
            }
        }
        ADVANCE => {
            if dist <= ctx.engage_range {
                ENGAGE
            } else {
                ADVANCE
            }
        }
        ENGAGE => {
            if dist > disengage_range(ctx.engage_range) {
                ADVANCE
            } else {
                ENGAGE
            }
        }
        _ => IDLE,
    }
}

/// The extracted decision, with the morale pass folded in.
///
/// Order matches the extraction: the morale system runs before movement and
/// breaks a unit that has lost its nerve (`c3e6031.pretty.js:6123`); a unit
/// already in Flee stays there until it rallies (`6141-6142`), never returning
/// straight to Engage. HP enters only through the morale target, so a unit
/// that escapes to safety rallies and fights again instead of fleeing at the
/// edge for the rest of the round.
pub fn decide_full(
    current: u8,
    ctx: &Ctx,
    now: f32,
    timer: f32,
    block: &super::morale::Morale,
    morale: f32,
    state_time: f32,
) -> u8 {
    if super::morale::breaks(block, morale) {
        return FLEE;
    }
    if current == FLEE {
        // Regaining control: rally to Idle and decide again next tick.
        return if super::morale::rallies(block, morale, state_time) {
            IDLE
        } else {
            FLEE
        };
    }
    decide(current, ctx, now, timer)
}

/// State entry timer. Only Alert and Charge read it.
pub fn entry_timer(next: u8, now: f32) -> f32 {
    match next {
        ALERT => now + ALERT_HOLD,
        CHARGE => now + CHARGE_HOLD,
        _ => now,
    }
}

/// Extracted Boar brain (`c3e6031.pretty.js:22582`, `:22733-22738`): a boar in
/// Advance that hears a shot (the noise layer over 0.5) snaps to Alert with
/// `N`'s own timer instead of walking on. Returns the state and, when it fired,
/// the seconds to hold Alert.
pub fn boar_alert(
    next: u8,
    is_boar: bool,
    noise: f32,
    bravery: f32,
    rng: &mut super::rng::Rng,
) -> (u8, Option<f32>) {
    if is_boar && next == ADVANCE && noise > 0.5 {
        let hold = 0.2 + 0.9 * (1.2 - bravery).max(0.0) + 0.35 * rng.next_f32();
        (ALERT, Some(hold))
    } else {
        (next, None)
    }
}
