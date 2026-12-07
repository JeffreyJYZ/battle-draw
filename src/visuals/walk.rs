//! The walk: which of the shader's two foot states a unit is drawn in.
//!
//! The reference animates a continuous cycle (`footStep`, `c3e6031.pretty.js:22213`); a frozen
//! silhouette can hold two of its states, and the renderer picks one from the unit's own phase. Both
//! states are generated up front (`tools/geom/walk.ts`), so choosing one is a table lookup.
//!
//! The two states are `footStep(0)` and `footStep(PI)`: a foot fully forward and planted, then the
//! same foot fully back with the other swung forward. A brush the shader gives no legs to has
//! `has == false` and draws its rest body in either state.

/// Which of the walk's two states a unit is drawn in.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Feet planted, the left foot forward (`footStep(0)`): the first half of the cycle.
    Left,
    /// The other half (`footStep(PI)`): the right foot forward.
    Right,
}

impl Step {
    /// The phase index the generated tables are keyed by.
    pub fn index(self) -> usize {
        match self {
            Step::Left => 0,
            Step::Right => 1,
        }
    }

    /// The step a unit's own phase names: the shader's cycle is `2 PI` of its `walk.x`, and its two
    /// halves are the planted phase and the stepping one. The phase is the unit's own `v_walk.x`
    /// (`c3e6031.pretty.js:22213`, `footStep(walk.x)`); a unit facing left is the same cycle
    /// mirrored by its quad, so the facing never flips it.
    pub fn of_phase(phase: f32) -> Step {
        let t = phase / std::f32::consts::PI;
        if t.rem_euclid(2.0) < 1.0 {
            Step::Left
        } else {
            Step::Right
        }
    }
}

/// A unit's pose and its walk state from a snapshot row: the two things the field asks for.
///
/// The walk id is the only pose whose drawing is animated, so every other pose keeps its feet where
/// the pose put them.
pub fn pose_and_step(pose_id: u8, variant: u8, phase: f32) -> (super::Pose, Step) {
    let pose = super::pose_from_id(pose_id, variant);
    let step = if pose_id == crate::sim::pose::POSE_WALK && variant == 0 {
        Step::of_phase(phase)
    } else {
        Step::Left
    };
    (pose, step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_phases_differ_and_repeat() {
        // Half a cycle apart is the other state; a full cycle comes back to the same one.
        let a = Step::of_phase(0.0);
        let b = Step::of_phase(std::f32::consts::PI);
        assert_ne!(a, b, "half a cycle is the same step");
        assert_eq!(
            a,
            Step::of_phase(std::f32::consts::TAU),
            "a cycle did not repeat"
        );
    }

    #[test]
    fn a_pose_that_is_not_a_walk_does_not_step() {
        use crate::sim::pose::{POSE_JAW_OPEN, POSE_REST, POSE_WALK};
        let (p, s) = pose_and_step(POSE_REST, 0, 1.0);
        assert_eq!(s, Step::Left, "a resting unit stepped");
        assert_eq!(p, super::super::Pose::Rest);
        let (_, s) = pose_and_step(POSE_WALK, 0, std::f32::consts::PI);
        assert_eq!(s, Step::Right, "a walking unit did not pick its phase");
        // A jaw is a face, not a gait: it never steps, whatever the phase says.
        let (_, s) = pose_and_step(POSE_JAW_OPEN, 0, std::f32::consts::PI);
        assert_eq!(s, Step::Left, "a zombie stepped on a jaw pose");
    }
}
