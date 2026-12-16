//! The Giant's eye: its darting pupil, the look it slides to while eating, and its disc's growth.
//!
//! `giantBean` (`c3e6031.pretty.js:22213`) draws one big eye whose pupil flicks about:
//!
//! - `eyeDart(seed)` holds, then flicks, `EYE_DART_RATE` (0.9) times a second over the first
//!   `EYE_DART_SNAP` (0.07) of each beat, ranging `EYE_DART_X`/`EYE_DART_Y` (0.22/0.16) across and
//!   up (`c3:22213`, shader lines 2714-2721); the beat wanders and each Giant is seeded by `more.y`.
//!   The X and Y hash multipliers differ: `43758.5` across, `24634.6` up (the same two lines).
//! - Eating, the look slides to `(0.12, 0.15)` and the pupil shrinks to half (`:2427-2428`), and
//!   the eye disc grows `0.31 + 0.04 * eating` (`:2432`), driven by the raw meal fraction in the
//!   port so it keeps growing after the 0.2 ramp. A risen unit's eye is milky,
//!   `undead ? vec3(0.95, 0.94, 0.77) : IVORY`, with its pupil held at `0.07` (`:2432-2433`).

use super::frame::Part;
use super::motion::Motion;

/// `EYE_DART_RATE`: darts a second, give or take (`:22213`).
pub const EYE_DART_RATE: f32 = 0.9;
/// `EYE_DART_SNAP`: each flick takes this much of the beat (`:22213`).
pub const EYE_DART_SNAP: f32 = 0.07;
/// `EYE_DART_X`: how far the pupil ranges across (`:22213`).
pub const EYE_DART_X: f32 = 0.22;
/// `EYE_DART_Y`: how far it ranges up and down (`:22213`).
pub const EYE_DART_Y: f32 = 0.16;
/// The look the geometry file's pupil was drawn at, `(0.1, 0.03)` (`tools/geom/eyes.ts`).
pub const REST_LOOK: (f32, f32) = (0.1, 0.03);
/// Where the look slides while eating, `(0.12, 0.15)` (`:2427`).
pub const EAT_LOOK: (f32, f32) = (0.12, 0.15);
/// The pupil's centre as drawn, in body radii (`tools/geom/eyes.ts`): the disc centre plus
/// `REST_LOOK * GIANT_HEAD`, as the shader places it. Re-recorded 2026-12-16 with the sign fix.
pub const PUPIL_AT: [f32; 2] = [0.45, -2.3325];
/// The pupil's share of its width left while eating: `mix(0.15, 0.075, eating)` (`:2428`).
pub const EAT_PUPIL: f32 = 0.5;
/// The eye disc's radius as drawn, in face units: the `0.31` of `0.31 + 0.04 * eat` (`:2432`).
pub const EYE_DISC: f32 = 0.31;
/// How much the eye swells through a meal, `0.04` in face units (`:2432`).
pub const EYE_GROW: f32 = 0.04;
/// The eye disc's centre as drawn, in body radii (`assets/data/unit-geometry.json`).
pub const EYE_DISC_AT: [f32; 2] = [0.325, -2.37];
/// The pupil's radius as drawn, in face units (`:2433`).
pub const PUPIL_R: f32 = 0.15;
/// A risen Giant's pupil, `0.07` whatever its meal (`:2433`).
pub const UNDEAD_PUPIL_R: f32 = 0.07;

fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// The X hash multiplier in `eyeDart`, `fract(sin(v) * 43758.5)` (shader lines 2714-2721).
pub const HASH_X: f32 = 43758.5;
/// The Y hash multiplier in `eyeDart`, `fract(sin(v) * 24634.6)` (shader lines 2714-2721).
pub const HASH_Y: f32 = 24634.6;

/// The shader's X hash, `fract(sin(v) * 43758.5)` (shader lines 2714-2721).
fn hash_x(v: f32) -> f32 {
    fract(v.sin() * HASH_X)
}

/// The shader's Y hash, `fract(sin(v) * 24634.6)` (shader lines 2714-2721).
fn hash_y(v: f32) -> f32 {
    fract(v.sin() * HASH_Y)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the eye is looking, an offset from straight ahead: `eyeDart` (`:2299-2306`).
pub fn eye_dart(seed: f32, time: f32) -> (f32, f32) {
    let t = time * EYE_DART_RATE + 0.45 * (time * 0.37 + seed * 6.0).sin() + seed * 10.0;
    let k = t.floor();
    let mv = smoothstep(0.0, EYE_DART_SNAP, fract(t));
    let from = (
        hash_x((k - 1.0) * 12.9898 + seed * 78.2),
        hash_y((k - 1.0) * 39.346 + seed * 11.1),
    );
    let to = (
        hash_x(k * 12.9898 + seed * 78.2),
        hash_y(k * 39.346 + seed * 11.1),
    );
    let mix = |a: f32, b: f32| a + (b - a) * mv - 0.5;
    (
        mix(from.0, to.0) * EYE_DART_X,
        mix(from.1, to.1) * EYE_DART_Y,
    )
}

/// The look the shader draws the pupil at: the base `(0.1, 0.03)` plus the dart, slid to the
/// eating look (`:2427`).
pub fn look(m: &Motion) -> (f32, f32) {
    let (dx, dy) = eye_dart(m.dart_seed, m.time);
    let x = REST_LOOK.0 + dx + (EAT_LOOK.0 - REST_LOOK.0 - dx) * m.eating;
    let y = REST_LOOK.1 + dy + (EAT_LOOK.1 - REST_LOOK.1 - dy) * m.eating;
    (x, y)
}

/// The pupil's transform: carry the authored rest pupil by `+look * GIANT_HEAD` to the centre the
/// shader paints (`sdCircle(e - look)`, shader 25137-25154), so the drawn centre is the disc centre
/// plus `look * GIANT_HEAD` at every seed and time; close in while eating, or hold the shader's
/// small risen size (`undead ? 0.07 : mix(0.15, 0.075, eating)`, `:2433`).
pub fn pupil_part(m: &Motion) -> Part {
    let (lx, ly) = look(m);
    let k = if m.undead {
        UNDEAD_PUPIL_R / PUPIL_R
    } else if m.eating > 0.0 {
        1.0 - EAT_PUPIL * m.eating
    } else {
        1.0
    };
    Part {
        shift: (
            (lx - REST_LOOK.0) * super::giant::GIANT_HEAD,
            (ly - REST_LOOK.1) * super::giant::GIANT_HEAD,
        ),
        turn: None,
        scale: (k != 1.0).then_some((PUPIL_AT, [k, k])),
    }
}

/// The eye disc's transform: the shader grows it `0.31 + 0.04 * eating` (`:2432`), about its
/// centre; the port reads the raw fraction so the growth spans the whole meal.
pub fn disc_part(m: &Motion) -> Part {
    let k = (EYE_DISC + EYE_GROW * m.meal()) / EYE_DISC;
    Part {
        scale: (m.eat > 0.0).then_some((EYE_DISC_AT, [k, k])),
        ..Part::STILL
    }
}
