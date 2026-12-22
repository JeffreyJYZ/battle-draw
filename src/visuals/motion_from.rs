//! `Motion::from_snap`: one unit's published channels into the renderer's motion row.
//!
//! Split from `field.rs` so that mapping stays beside [`Motion`] and the field stays under the
//! repo's line cap. Every field is the bundle's own channel, already integrated by the sim.

use super::Motion;
use crate::sim::snapshot::SnapMotion;
use crate::visuals::DragonPose;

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
        }
    }
}
