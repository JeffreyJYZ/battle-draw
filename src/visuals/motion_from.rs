//! `Motion::from_snap`: one unit's published channels into the renderer's motion row.
//!
//! Split from `field.rs` so that mapping stays beside [`Motion`] and the field stays under the
//! repo's line cap. Every field is the bundle's own channel, already integrated by the sim.

use super::Motion;
use crate::sim::snapshot::SnapMotion;
use crate::visuals::DragonPose;

/// The daze wobble's swing, `0.18` radians at full daze (`c3e6031.pretty.js:26170`).
pub const DAZE_WOBBLE: f32 = 0.18;
/// Its angular speed, `9` radians a second (`:26170`).
pub const DAZE_WOBBLE_RATE: f32 = 9.0;

/// The daze term of the unit's rotation `Jt`: `0.18 * Math.sin(9 * V + i) * Qt`
/// (`c3e6031.pretty.js:26170`), where `V` is the render clock, `i` the unit's index and
/// `Qt` the dazed weight. Zero when not dazed, so a calm unit never turns.
pub fn daze_turn(time: f32, index: f32, daze: f32) -> f32 {
    if daze <= 0.0 {
        return 0.0;
    }
    DAZE_WOBBLE * (DAZE_WOBBLE_RATE * time + index).sin() * daze
}

impl Motion {
    /// This unit's whole-body turn from the daze wobble, `Jt`'s daze term (`:26170`), the
    /// rotation the vertex shader applies to its quad (`:22207`).
    pub fn daze_turn(&self) -> f32 {
        daze_turn(self.time, self.index, self.daze)
    }

    /// The whole `Jt` rotation: the published non-daze terms plus the daze wobble.
    pub fn unit_turn(&self) -> f32 {
        self.lean + self.daze_turn()
    }
}

impl Motion {
    /// Map a snapshot's motion row, plus the values only the field can compute
    /// (the Slime's hop squash, the near-miss duck and the body tint).
    pub fn from_snap(
        s: &SnapMotion,
        phase: f32,
        squash: f32,
        duck: f32,
        skin: (f32, f32, f32),
    ) -> Motion {
        Motion {
            sway: s.sway,
            walk_phase: phase,
            stride: s.stride_size.clamp(0.0, 1.0),
            limp: s.limp.clamp(0.0, 1.0),
            attack: s.attack.clamp(0.0, 1.0),
            aim: s.aim.clamp(-1.1, 1.1),
            mood: s.mood,
            angry: s.angry,
            daze: s.daze,
            index: s.index,
            eating: s.eating,
            eat: s.eat,
            undead: s.undead,
            naked: false,
            hatless: s.hatless,
            skeletal: s.skeleton,
            time: s.time,
            dart_seed: s.dart_seed,
            hop_lift: s.hop_lift,
            march_dip: s.march_dip,
            squash,
            tree: s.giant_tree,
            lift: s.giant_lift,
            raise: s.raise,
            giant_windup: s.giant_windup,
            giant_attack: s.giant_attack,
            duck,
            skin,
            dragon: DragonPose {
                wings: s.dragon_wings,
                flap: s.dragon_flap,
                jaws: s.dragon_jaws,
                tail: s.dragon_tail,
                head: s.dragon_head,
            },
            lean: s.lean,
            squash_a: s.squash_a,
        }
    }
}
