//! The Alligator's extracted numbers (`c3e6031.pretty.js:2094-2367`), split
//! from [`super::alligator`] so each file stays under the repo cap.

/// Extracted `w` (`:2092`): the jaw hold, also the bite's cooldown floor.
pub const JAWS_HOLD: f32 = 2.2;
/// Extracted `subState === 3` (`:2228`, `:2179`): the jaws victim lock.
pub const JAWS_LOCK: u8 = 3;
/// Extracted `subState = 1` (`:2313`): the Charge sub-state.
pub const SUB_CHARGE: u8 = 1;
/// Extracted `subState = 2` (`:2229`): the ordinary Engage sub-state.
pub const SUB_ENGAGE: u8 = 2;
/// Extracted `u.hp[i] < 0.2 * u.maxHp[i]` (`:2178`, `:2226`): the hurt gate.
pub const HP_MIN: f32 = 0.2;
/// Extracted `M`'s `u.timer[i] = t.time + 7` (`:2349`).
pub const MARK_TIMER: f32 = 7.0;
/// Extracted Charge entry timer `u.timer[i] = t.time + 6` (`:2316`), the same
/// six seconds the recruit lock takes.
pub const CHARGE_TIMER: f32 = 6.0;
/// Extracted `u.timer[i] = t.time + 6` in the brain's recruit (`:2357`) and
/// the Charge entry (`:2316`).
pub const RECRUIT_TIMER: f32 = 6.0;
/// Extracted recruit reach `(...) ** 2 > 9e4` (`:2355`): 300 px.
pub const RECRUIT_RANGE2: f32 = 90_000.0;
/// Extracted engage pad `u.radius[i] + u.radius[c] + 6` (`:2248`).
pub const ENGAGE_PAD: f32 = 6.0;
/// Extracted Charge gate `o <= 200` (`:2318`).
pub const CHARGE_RANGE: f32 = 200.0;
/// Extracted `S(t,i)` / `O(t,i,e)` reaches: 450 idle, 600 locked, 260 chase
/// (`:2330`, `:2336`, `:2330-2331`).
pub const WATER_SEEK: f32 = 450.0;
pub const LOCK_SIGHT: f32 = 600.0;
pub const CHASE_SIGHT: f32 = 260.0;
/// Extracted `shoreAt(...) < 3` (`:2335`): the shore band it walks inward from.
pub const SHORE: u8 = 3;
/// Extracted Idle wander (`:2351-2354`): `0.3 * dt` chance, `1.5 * signed()`
/// turn, then a `3` px goal along `wander`.
pub const WANDER_CHANCE: f32 = 0.3;
pub const WANDER_TURN: f32 = 1.5;
pub const WANDER_GOAL: f32 = 3.0;
/// Extracted Engage bite (`:2258`): `72 + 6 * rng.signed()`.
pub const ATTACK_DAMAGE: f32 = 72.0;
pub const ATTACK_JITTER: f32 = 6.0;
/// Extracted push and stun on the bite (`:2261`): `70 * d` and `0.5 * d`.
pub const ATTACK_PUSH: f32 = 70.0;
pub const ATTACK_STUN: f32 = 0.5;
/// Extracted cooldown `0.9 * rng.range(0.85, 1.15)` (`:2273`).
pub const ATTACK_COOLDOWN: f32 = 0.9;
pub const COOLDOWN_JITTER: (f32, f32) = (0.85, 1.15);
/// Extracted jaw bite (`:2264-2272`): light bodies only, `radius <= 10`,
/// `mass <= 2`, at a 30% roll.
pub const JAWS_RADIUS_MAX: f32 = 10.0;
pub const JAWS_MASS_MAX: f32 = 2.0;
pub const JAWS_CHANCE: f32 = 0.3;
/// Extracted carry (`:2200-2216`): snout offset `1.15 * radius`, a `2.5`
/// wobble at `26 * time + i`, `y + 1`, `z = pz = 0.3 * radius`, `vz = 0`,
/// `spin = 0`, stun `>= 0.3`, and `40 * y.a` damage with `y.a = 1/60`.
pub const SNOUT: f32 = 1.15;
pub const WOBBLE: f32 = 2.5;
pub const WOBBLE_RATE: f32 = 26.0;
pub const CARRY_Z: f32 = 0.3;
pub const CARRY_STUN: f32 = 0.3;
pub const CARRY_DAMAGE: f32 = 40.0;
/// Extracted `y.a` (`:10858`, module 380 export `a`): the fixed 1/60 step the
/// carry damage is scaled by, independent of the caller's `dt`.
pub const BUNDLE_DT: f32 = 1.0 / 60.0;
/// Extracted release toss (`:2195-2198`): `70` sideways, `z` at least 1.
pub const RELEASE_SPEED: f32 = 70.0;
pub const RELEASE_Z: f32 = 1.0;
