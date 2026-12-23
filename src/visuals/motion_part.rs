//! `Motion::part`: the per-layer transform a spring channel resolves to.
//!
//! Split from `motion.rs` to keep each file under the repo's line cap.

use super::{EAR_FLOP, GUT_JIGGLE, HAT_PIVOT, HAT_ROCK, Motion};
use crate::visuals::PartKind;
use crate::visuals::frame::Part;

impl Motion {
    /// The raw meal fraction, clamped: the bundle's `eat = lift - 2.0` (`:22213`), which the
    /// Giant's chomp, face slide and eye-disc growth read.
    pub fn meal(&self) -> f32 {
        self.eat.clamp(0.0, 1.0)
    }

    /// The hat's rock: `sway * HAT_ROCK`, plus the extra a plume, a cone or a pair of tails adds
    /// (`:22213`, inside `beanHeadgear`).
    pub(crate) fn hat_rock(&self, extra: f32) -> f32 {
        (HAT_ROCK + extra) * self.sway
    }

    /// The transform a layer takes from the spring, resolved from its parsed kind. `pivot` is the
    /// point the layer's own geometry bends about (an ear's base, a gut's middle).
    pub fn part(&self, kind: PartKind, pivot: [f32; 2]) -> Part {
        match kind {
            PartKind::Still => Part::STILL,
            PartKind::Weapon => Part {
                turn: Some((super::HAND, self.weapon_lean())),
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
}
