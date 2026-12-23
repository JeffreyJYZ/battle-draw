//! The animation channels that ride beside a snapshot row.
//!
//! [`SnapUnit`](super::SnapUnit) and [`SnapHill`](super::SnapHill) keep their
//! field set: both are built by exhaustive struct literals in `src/battle` and
//! `src/ui`, which this port may not touch. So the new data is published on
//! [`Snapshot`](super::Snapshot) as rows parallel to `units` and `hills`
//! (`Snapshot` is always built with `..Snapshot::default()`), index for index.

use super::super::defs::UNIT_DEFS;

/// The render-facing channels of one unit, parallel to `Snapshot::units`.
///
/// Each is the bundle's own per-unit draw value, already integrated by the sim:
/// the mood channel (`v_walk.w`), the sway spring (`v_spring.x`), the stride
/// phase (`v_walk.x`), the Giant's meal both raw and shaped, and whether the
/// body is risen. `time` is the world clock, so a renderer with no clock of its
/// own can still animate a darting pupil.
#[derive(Clone, Copy, Debug, Default)]
pub struct SnapMotion {
    /// The extracted mood channel (`c3e6031.pretty.js:26296`): > 0 frightened,
    /// < 0 angry, smoothed at 7/s (`:24198-24200`).
    pub mood: f32,
    /// `max(-mood, 0)`, the weight `beanFace` gives an angry eye and brow
    /// (`:22213`).
    pub angry: f32,
    /// The extracted sway spring, `v_spring.x` (`:26178-26198`), clamped to ±0.9.
    pub sway: f32,
    /// The extracted stride phase, `v_walk.x` (`:26293`), radians.
    pub walk_phase: f32,
    /// The extracted stride size, `v_walk.y` (`:26294`): the bundle's eased gait
    /// amplitude `st * A`, up to 1.3 and 1.6x while fleeing (`:23871-23961`,
    /// `:24187`). `beanFeet` clamps it to 0..1 and a held weapon reads `min(., 1)`.
    pub stride_size: f32,
    /// The extracted limp, `v_walk.z` (`:26295`): 0 above 45% HP, rising to 1 at
    /// 15%, with a fixed 0.7 for some undead bodies (`:23873-23881`).
    pub limp: f32,
    /// The generic attack pose, `v_pose.y` (`:26290`): `Unit::stance.attack`, 1 at
    /// the strike falling to 0 over the unit's own `look.attack.time`.
    pub attack: f32,
    /// The aim channel, `v_pose.x` (`:26024-26028`): the unit's look angle,
    /// mirrored by the way it faces and clamped to +-1.1 radians (+ down), which
    /// the shader's `beanFace` and weapon branches read. [`aim_angle`] derives it.
    pub aim: f32,
    /// The dazed weight, `v_pose.z` (`:26291`): [`daze`] of the remaining
    /// `stun`, `clamp((stun - 0.15) / 0.35, 0, 1)` (`:26169`). Above 0.2 the
    /// shader draws circling stars, eye rings and the daze mouth (`:22213`).
    pub daze: f32,
    /// A Giant's meal, 0..1: the shader's `eating` (`:22213`) drives its face.
    pub eating: f32,
    /// The same meal before the smoothstep, 0..1: the bundle's `eat` (`:22213`),
    /// which its chomp oscillates on.
    pub eat: f32,
    /// The extracted `look.undead` (`:12468`): a risen body draws a milky eye
    /// (`:22213`, `undead ? vec3(0.95, 0.94, 0.77) : IVORY`).
    pub undead: bool,
    /// The extracted `skeleton[i] = 1` (`:18439`): a body raised by a
    /// Necromancer draws a rib cage (`:22213`, `v_shape & 262144`). The renderer
    /// owns the drawing; this is only the published bit.
    pub skeleton: bool,
    /// The extracted `hatless[i]` (`:11290`), published as `v_shape & 64`
    /// (`:22209`): a blast has knocked the unit's headgear off. Re-recorded
    /// 2026-12-16 with the hat knock-off arm.
    pub hatless: bool,
    /// Extracted `flinchAt[i]` (`c3e6031.pretty.js:11228-11235`): sim time at which
    /// this body took near-miss morale suppression; 0 when none. Published so the
    /// renderer can compute the duck pose. Re-recorded 2026-12-18.
    pub flinch_at: f32,
    /// World time in seconds, the shader's `u_time`: the clock `eyeDart` reads
    /// (`:22213`, `EYE_DART_RATE` beats a second).
    pub time: f32,
    /// The unit's world index, the bundle's loop index `i` (`c3e6031.pretty.js:25913`): the
    /// phase the daze wobble is offset by, `sin(9 * V + i)` (`:26170`). Exact, not a seed.
    pub index: f32,
    /// The eye-dart seed, `(0.618034 * index) % 1` (`:26375`): each Giant's pupil
    /// is on its own beat.
    pub dart_seed: f32,
    /// The Slime's leap height in px, the renderer's `lift` (`:24300-24305`):
    /// `4 * 0.9 * radius * n * (1 - n)` through the 0.32 s hop. 0 for every other
    /// brush and while grounded.
    pub hop_lift: f32,
    /// The Roman cohort stamp's size bob (`:24172-24175`): `0.07 * sin(PI*t/0.22)`
    /// for 0.22 s after a drilled cohort stops marching, `t` since the stamp. The
    /// renderer shrinks the body by `1 - march_dip` about its centre. 0 otherwise.
    pub march_dip: f32,
    /// The Giant's carried tree, the shader's `more.w` club bit (`:22213`):
    /// 0 none, 1 a green tree, 2 a charred one (`role[i]`, `:21957`).
    pub giant_tree: u8,
    /// The Giant's pose progress, `v_more.z` (`D`, `:21856-21868`): 0..1
    /// hoisting, 1..2 the throw's follow-through, 2..3 eating, 3..4 stomping.
    /// 0 for every other brush and at rest.
    pub giant_lift: f32,
    /// The Giant's club wind-up, `v_pose.w` (`c3e6031.pretty.js:24145-24153`): 0..1,
    /// raised over the last 0.6 s of cooldown while engaging with no active attack.
    /// 0 for every other brush and while attacking.
    pub giant_windup: f32,
    /// The Mage's signature channel, `v_pose.w` (`c3e6031.pretty.js:24092-24093`): its
    /// cast raise, 0..1, read by the staff branch (`:22213`). Zero for every other brush.
    pub raise: f32,
    /// The Giant's attack pose, `v_pose.y` (`stance.attack`): 1 at the strike falling
    /// to 0 over 0.6 s. The club's smash arc reads it; 0 for every other brush.
    pub giant_attack: f32,
    /// The Dragon's leap pose, the extracted `at(t, i)` channels
    /// (`c3e6031.pretty.js:2035-2070`): wings out, flap, jaws, tail and head
    /// turn. All zero for every other brush and for a grounded Dragon.
    pub dragon_wings: f32,
    pub dragon_flap: f32,
    pub dragon_jaws: f32,
    pub dragon_tail: f32,
    pub dragon_head: f32,
    /// The non-daze `Jt` rotation terms from `anim_fx` plus the throw spin at
    /// `w.time` (`:26154-26204`): gait lean, stun tilt, slipTilt, Bt, jolt,
    /// cough, throw spin and AntHill zero. The renderer adds `daze_turn`.
    pub lean: f32,
    /// The hit squash spring `squashA` (`:26182`, `:26186`), clamped to +-0.35
    /// by the renderer as the bundle's `oe` (`:26214`).
    pub squash_a: f32,
}

/// The steady-state aim channel from a unit's facing (`:26016-26028`):
/// `kt = wt > 0 ? bt : PI - bt`, wrapped, then clamped to +-1.1. The live
/// snapshot publishes the spring-smoothed `Fx::aim` (`:26006-26015`); this
/// fallback is for a hand-built snapshot that never stepped the spring.
pub fn aim_angle(facing: f32) -> f32 {
    let kt = if facing.cos() >= 0.0 {
        facing
    } else {
        std::f32::consts::PI - facing
    };
    kt.sin().atan2(kt.cos()).clamp(-1.1, 1.1)
}

/// Stun seconds before the daze starts to show, `0.15` (`c3e6031.pretty.js:26169`).
pub const DAZE_FLOOR: f32 = 0.15;
/// Stun seconds over which daze ramps to full, `0.35` (`:26169`).
pub const DAZE_SPAN: f32 = 0.35;

/// The dazed weight from a unit's remaining stun, the bundle's `Qt`
/// (`c3e6031.pretty.js:26169`): `Math.max(0, Math.min(1, (B[i] - 0.15) / 0.35))`,
/// written `v_pose.z` at `:26291`. Zero through the first [`DAZE_FLOOR`]
/// seconds of stun, one from `0.5`, and clamped either way.
pub fn daze(stun: f32) -> f32 {
    ((stun - DAZE_FLOOR) / DAZE_SPAN).clamp(0.0, 1.0)
}

/// The span the Mage's cast raise ramps over, `0.5` s (`c3e6031.pretty.js:24093`).
pub const MAGE_RAISE_SPAN: f32 = 0.5;

/// The Mage's signature channel, `v_pose.w`: the bundle's `St` Mage branch
/// (`c3e6031.pretty.js:24092-24093`), `clamp01(1 - (timer - now) / 0.5)` while its
/// cast sub-state runs, else 0. The staff branch reads it as `raise` (`:22213`).
/// Every other brush gets 0, so a neutral Mage and all other units are unchanged.
pub fn mage_raise(def: usize, sub_state: u8, timer: f32, now: f32) -> f32 {
    if sub_state == 0 || UNIT_DEFS.get(def).map(|d| d.name.as_str()) != Some("Mage") {
        return 0.0;
    }
    (1.0 - (timer - now) / MAGE_RAISE_SPAN).clamp(0.0, 1.0)
}

/// How grown one hill is, parallel to `Snapshot::hills`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SnapHillGrowth {
    /// The mound's size 0..1, the shader's `more.x`: the hill's `aim.x / 3`
    /// (`c3e6031.pretty.js:26339`, `module527.txt:74` caps it at 3).
    pub size: f32,
    /// Its entrance holes, the shader's `more.y`: the hill's `aim.y`
    /// (`module527.txt:470`), `1 + floor(size)` capped at 4 (`:4578`).
    pub entrances: u8,
    /// Where its entrances sit round it, the shader's `more.z`: the hill unit's own
    /// `wander` (`module527.txt:437`, `0.3 * rng.signed()`), which the sim keeps on
    /// the hill body's `forage_timer` (`src/sim/hill.rs`).
    pub wander: f32,
}
