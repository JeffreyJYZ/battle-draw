//! The per-unit animation channels a part bends by, and the shader constants it bends with.
//!
//! `Snapshot::motion` publishes the bundle's own draw values: the sway spring
//! (`v_spring.x`, `c3e6031.pretty.js:26178-26198`), the stride phase (`v_walk.x`, `:26293`), the
//! mood channel (`v_walk.w`, `:26296`) and the Giant's meal. This module turns them into the one
//! small transform the renderer can apply to a *layer*: a turn about a pivot, a shift, a scale.
//!
//! Every constant below is the unit fragment program's own (`:22213`):
//!
//! - `WEAPON_LAG` 0.3 and `WEAPON_BOB` 0.05: what a held weapon lags and bobs by,
//!   `held.x += WEAPON_LAG * sway + WEAPON_BOB * sin(2*walk.x) * min(walk.y, 1)` (`:2787`).
//! - `HAT_ROCK` 0.42 about `HAT_PIVOT` (0.1, -2.1): the whole headgear's rock,
//!   `beanHeadgear(acc, HAT_PIVOT + rot(gHead - HAT_PIVOT, sway*HAT_ROCK), ..)` (`:2857`), plus
//!   the extra sway a plume (0.45), a wizard's cone (0.45) or a headband's tails (0.35) add.
//! - `EAR_FLOP` 0.35 and `GUT_JIGGLE` 0.05: a boar's ear and a giant's gut. Both live inside one
//!   body loop in the geometry file, and a layer is the smallest part the renderer can move, so
//!   neither is drawn yet: that needs geometry the file does not carry.

/// How far a held weapon lags behind the body, in radians (`WEAPON_LAG`, `:22213`).
pub const WEAPON_LAG: f32 = 0.3;
/// How much a held weapon bobs with each step (`WEAPON_BOB`, `:22213`).
pub const WEAPON_BOB: f32 = 0.05;
/// The hat's rock per unit of sway (`HAT_ROCK`, `:22213`).
pub const HAT_ROCK: f32 = 0.42;
/// The point the hat rocks about, in body radii from the feet (`HAT_PIVOT`, `:22213`).
pub const HAT_PIVOT: [f32; 2] = [0.1, -2.1];
/// The hand a weapon is held in, in body radii from the feet (`HAND`, `:22213`).
pub const HAND: [f32; 2] = [0.55, -0.795];
/// The shader's angry weight at which a boar's pupil turns red (`angry > 0.5`, `:22213`).
pub const ANGRY_AT: f32 = 0.5;
/// That pupil's colour, `vec3(0.88, 0.19, 0.16)` (`:22213`).
pub const ANGRY_EYE: (f32, f32, f32) = (0.88, 0.19, 0.16);
/// The Boar's catalogue index (`src/data.rs` order), the one brush whose pupil reddens.
pub const BRUSH_BOAR: u32 = 8;

/// One unit's animation channels for a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// The sway spring, `v_spring.x`, clamped to +-0.9 by the sim.
    pub sway: f32,
    /// The stride phase in radians, `v_walk.x`.
    pub walk_phase: f32,
    /// How much of the walk cycle is running, 0..1: the shader's `walk.y` (stride size).
    pub stride: f32,
    /// `max(-mood, 0)`: the weight a face gives an angry eye and brow.
    pub angry: f32,
    /// A Giant's meal, 0..1.
    pub eating: f32,
    /// World time in seconds, the clock a darting pupil reads.
    pub time: f32,
    /// The eye-dart seed, so each Giant's pupil is on its own beat.
    pub dart_seed: f32,
}

impl Motion {
    /// A unit at rest: no sway, no stride, no face state.
    pub const REST: Motion = Motion {
        sway: 0.0,
        walk_phase: 0.0,
        stride: 0.0,
        angry: 0.0,
        eating: 0.0,
        time: 0.0,
        dart_seed: 0.0,
    };

    /// The angle a held weapon lags by: the shader's `held.x` addition (`:2787`).
    pub fn weapon_lean(&self) -> f32 {
        WEAPON_LAG * self.sway + WEAPON_BOB * (2.0 * self.walk_phase).sin() * self.stride.min(1.0)
    }

    /// The hat's rock: `sway * HAT_ROCK`, plus the extra a plume, a cone or a pair of tails adds
    /// (`:22213`, inside `beanHeadgear`).
    fn hat_rock(&self, extra: f32) -> f32 {
        (HAT_ROCK + extra) * self.sway
    }

    /// The transform a layer takes from the spring, resolved from its parsed kind.
    pub fn part(&self, kind: super::PartKind) -> Part {
        use super::PartKind;
        match kind {
            PartKind::Still => Part::STILL,
            PartKind::Weapon => Part {
                turn: Some((HAND, self.weapon_lean())),
                ..Part::STILL
            },
            PartKind::Hat => Part {
                turn: Some((HAT_PIVOT, self.hat_rock(0.0))),
                ..Part::STILL
            },
            PartKind::Plume | PartKind::HatCone => Part {
                turn: Some((HAT_PIVOT, self.hat_rock(0.45))),
                ..Part::STILL
            },
            PartKind::Tails => Part {
                turn: Some((HAT_PIVOT, self.hat_rock(0.35))),
                ..Part::STILL
            },
        }
    }

    /// The red a charging boar's pupil takes, or `None` while it is calm.
    pub fn angry_eye(&self) -> Option<(f32, f32, f32)> {
        (self.angry > ANGRY_AT).then_some(ANGRY_EYE)
    }
}

/// One layer's transform for the frame, in body radii from the feet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    /// A translation after the layer's own walk offset.
    pub shift: (f32, f32),
    /// A turn of `angle` radians about `pivot`, the shader's `rot`.
    pub turn: Option<([f32; 2], f32)>,
    /// A scale by `factor` about `pivot`, for a part that shrinks in place.
    pub scale: Option<([f32; 2], f32)>,
}

impl Part {
    /// No transform: the layer draws where the geometry file put it.
    pub const STILL: Part = Part {
        shift: (0.0, 0.0),
        turn: None,
        scale: None,
    };
}
