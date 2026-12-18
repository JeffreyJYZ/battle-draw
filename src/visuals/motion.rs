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
//! - `EAR_FLOP` 0.35 and `GUT_JIGGLE` 0.05: a boar's or rat's ear, and a Giant's gut. The ear's
//!   tip travels `(-EAR_FLOP*sway, 0.4*EAR_FLOP*|sway|)`; the gut's middle shifts with the sway and
//!   wobbles with the stride, `GUT_JIGGLE * sin(2*walk.x - 0.6) * min(walk.y, 1)`.

use super::frame::Part;

/// How far a held weapon lags behind the body, in radians (`WEAPON_LAG`, `:22213`).
pub const WEAPON_LAG: f32 = 0.3;
/// How much a held weapon bobs with each step (`WEAPON_BOB`, `:22213`).
pub const WEAPON_BOB: f32 = 0.05;
/// The hat's rock per unit of sway (`HAT_ROCK`, `:22213`).
pub const HAT_ROCK: f32 = 0.42;
/// How far a boar's (or rat's) ear flops per unit of sway (`EAR_FLOP`, `:22213`).
pub const EAR_FLOP: f32 = 0.35;
/// How far a Giant's gut wobbles with each step (`GUT_JIGGLE`, `:22213`).
pub const GUT_JIGGLE: f32 = 0.05;
/// The point the hat rocks about, in body radii from the feet (`HAT_PIVOT`, `:22213`).
pub const HAT_PIVOT: [f32; 2] = [0.1, -2.1];
/// The hand a weapon is held in, in body radii from the feet (`HAND`, `:22213`).
pub const HAND: [f32; 2] = [0.55, -0.795];
/// The shader's angry weight at which a boar's pupil turns red (`angry > 0.5`, `:22213`).
pub const ANGRY_AT: f32 = 0.5;
/// That pupil's colour, `vec3(0.88, 0.19, 0.16)` (`:22213`).
pub const ANGRY_EYE: (f32, f32, f32) = (0.88, 0.19, 0.16);
/// The eye a risen unit draws, `vec3(0.95, 0.94, 0.77)` (`:22213`): the shader's milky
/// white for the undead, in place of `IVORY`.
pub const UNDEAD_EYE: (f32, f32, f32) = (0.95, 0.94, 0.77);
/// The skin a furry unit shows with its fur burnt off: `NAKED_SKIN`, "Skin (fur burnt off)"
/// (`u_palette`, `c3e6031.pretty.js:20363`), `vec3(0.93, 0.68, 0.64)`.
pub const NAKED_SKIN: (f32, f32, f32) = (0.93, 0.68, 0.64);
/// The Boar's catalogue index (`src/data.rs` order), the one brush whose pupil reddens.
pub const BRUSH_BOAR: u32 = 8;

/// The Cheetah's catalogue index: with the Boar, the two brushes the shader passes `naked` to.
pub const BRUSH_CHEETAH: u32 = 15;
/// The Boar's pupil centre as drawn, in body radii (`assets/data/unit-geometry.json`).
pub const BOAR_PUPIL_AT: [f32; 2] = [1.05, -1.14];
/// A risen Boar's pupil against a living one's: the shader draws `0.06075` where a
/// living Boar's is `0.10935` (`:22213`).
pub const BOAR_UNDEAD_PUPIL: f32 = 0.06075 / 0.10935;

/// One unit's animation channels for a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// The same meal before the smoothstep, 0..1: the bundle's `eat` (`:22213`), which
    /// the Giant's chomp, face slide and eye-disc growth read.
    pub eat: f32,
    /// Whether the unit is risen, the shader's `undead` (`:22213`): it draws a milky eye.
    pub undead: bool,
    /// Whether a furry unit's fur is burnt off, the shader's `naked`/hatless bit: a boar (or
    /// cheetah) is then drawn towards `NAKED_SKIN` (`:22213`). The snapshot does not publish it
    /// yet, so the field draws false; see `shade::naked_tone` for the mix it would drive.
    pub naked: bool,
    /// Whether a blast has knocked the unit's headgear off, the shader's
    /// `v_shape & 64` hatless bit (`:22209`): the renderer skips the Hat and
    /// HatCone layers. Published as `SnapMotion::hatless` (`:11290`).
    pub hatless: bool,
    /// Whether the unit is risen and its bones show, the shader's `skeletal`
    /// (`(v_shape & 262144) != 0`, `:22213`): the cage replaces the body's fill and its ink
    /// band is drawn beside the ribs. Published as `SnapMotion::skeleton`
    /// (`c3e6031.pretty.js:18439`).
    pub skeletal: bool,
    /// World time in seconds, the clock a darting pupil reads.
    pub time: f32,
    /// The eye-dart seed, so each Giant's pupil is on its own beat.
    pub dart_seed: f32,
    /// The Slime's leap height in px (`SnapMotion::hop_lift`, `:24300-24305`): the whole body
    /// is drawn this much above its feet while airborne.
    pub hop_lift: f32,
    /// The Slime's whole-body squash, the bundle's `gt` hop factor (`:24102-24108`, applied
    /// at `:26205-26227`): the body is drawn this much wider and `1 / squash` as tall. `1` at
    /// rest; under it in the air, over it on the landing pulses.
    pub squash: f32,
    /// The Giant's club bit, `more.w` (`:22213`): 0 none, 1 a green tree, 2 a charred one.
    pub tree: u8,
    /// The Giant's pose progress, `more.z` (`:21856-21868`): hoist, throw, hurl, stomp.
    pub lift: f32,
    /// The Giant's club wind-up, `v_pose.w` (`SnapMotion::giant_windup`): rest to overhead.
    pub giant_windup: f32,
    /// The Giant's attack pose, `v_pose.y` (`SnapMotion::giant_attack`): overhead to smash.
    pub giant_attack: f32,
    /// The near-miss duck factor, `c3:24198-24207`: 0..1, drives sizeY and eye close.
    pub duck: f32,
    /// The body's own tint, the shader's `base` (`:22213`): the front arm that holds the
    /// club is filled with it. The field publishes the unit's colour; a rest draw uses grey.
    pub skin: (f32, f32, f32),
    /// The Dragon's leap pose, from `SnapMotion::dragon_*` (`:2035-2070`).
    pub dragon: super::dragon::DragonPose,
}
impl Default for Motion {
    fn default() -> Self {
        Motion::REST
    }
}
impl Motion {
    /// A unit at rest: no sway, no stride, no face state.
    pub const REST: Motion = Motion {
        sway: 0.0,
        walk_phase: 0.0,
        stride: 0.0,
        angry: 0.0,
        eating: 0.0,
        eat: 0.0,
        undead: false,
        naked: false,
        hatless: false,
        skeletal: false,
        time: 0.0,
        dart_seed: 0.0,
        hop_lift: 0.0,
        squash: 1.0,
        tree: 0,
        lift: 0.0,
        giant_windup: 0.0,
        giant_attack: 0.0,
        duck: 0.0,
        skin: (0.5, 0.5, 0.5),
        dragon: super::dragon::DragonPose::REST,
    };
    /// The raw meal fraction, clamped: the bundle's `eat = lift - 2.0` (`:22213`), which the
    /// Giant's chomp, face slide and eye-disc growth read.
    pub fn meal(&self) -> f32 {
        self.eat.clamp(0.0, 1.0)
    }

    /// The angle a held weapon lags by: the shader's `held.x` addition (`:2787`).
    pub fn weapon_lean(&self) -> f32 {
        WEAPON_LAG * self.sway + WEAPON_BOB * (2.0 * self.walk_phase).sin() * self.stride.min(1.0)
    }

    /// The hat's rock: `sway * HAT_ROCK`, plus the extra a plume, a cone or a pair of tails adds
    /// (`:22213`, inside `beanHeadgear`).
    fn hat_rock(&self, extra: f32) -> f32 {
        (HAT_ROCK + extra) * self.sway
    }

    /// The transform a layer takes from the spring, resolved from its parsed kind. `pivot` is the
    /// point the layer's own geometry bends about (an ear's base, a gut's middle).
    pub fn part(&self, kind: super::PartKind, pivot: [f32; 2]) -> Part {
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
            PartKind::Ear => Part {
                // Half the tip's travel as a rigid shift is exact for a round ear, whose pivot is
                // its centre; the turn about the base bends the rest of it, as the shader's
                // moving tip does for a taper.
                shift: (
                    -0.5 * EAR_FLOP * self.sway,
                    0.2 * EAR_FLOP * self.sway.abs(),
                ),
                turn: Some((pivot, EAR_FLOP * self.sway)),
                ..Part::STILL
            },
            PartKind::Gut => {
                // `jiggle = GUT_JIGGLE * sin(2*walk.x - 0.6) * min(walk.y, 1)`: its middle shifts
                // `(-0.06*sway, 0.05*jiggle)` and its radii grow `(1 + 0.5j, 1 - j)`.
                let j = GUT_JIGGLE * (2.0 * self.walk_phase - 0.6).sin() * self.stride.min(1.0);
                Part {
                    shift: (-0.06 * self.sway, 0.05 * j),
                    scale: Some((pivot, [1.0 + 0.5 * j, 1.0 - j])),
                    ..Part::STILL
                }
            }
        }
    }

    /// The red a charging boar's pupil takes, or `None` while it is calm: the shader
    /// tests `angry > 0.5 && !undead` (`:22213`), so a risen boar's eye never reddens.
    pub fn angry_eye(&self) -> Option<(f32, f32, f32)> {
        (!self.undead && self.angry > ANGRY_AT).then_some(ANGRY_EYE)
    }

    /// The milky white a risen unit's eye is drawn in, or `None` for a living one.
    pub fn undead_eye(&self) -> Option<(f32, f32, f32)> {
        self.undead.then_some(UNDEAD_EYE)
    }
}
