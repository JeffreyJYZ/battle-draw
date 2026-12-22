//! The walk: the shader's continuous `footStep` cycle, at the unit's own stride phase.
//!
//! The reference animates a continuous cycle (`footStep`, `c3e6031.pretty.js:22213`), and every
//! unit publishes its phase (`v_walk.x`), so the renderer reads the curve at that phase instead of
//! choosing between two frozen poses. A brush the shader gives no legs to has `has == false` and
//! draws its rest body.
//!
//! A beast's leg is not a rigid offset but a taper from a fixed hip to the moving ankle, so it is
//! redrawn at the continuous phase instead: see `legs.rs` (declared below).

#[path = "legs.rs"]
mod legs;
pub use legs::*;

#[path = "legs_joint.rs"]
mod legs_joint;
pub use legs_joint::*;

use super::desc::{LayerDesc, WalkDesc};
use super::motion::Motion;

/// The shader's `footStep` (`c3e6031.pretty.js:22213`): where a foot is at phase `ph`, in its own
/// reach units. `x` runs forward +1 to back -1 (planted, sliding back under the body for half the
/// cycle), then the foot lifts (`y`, 0..1) and swings forward again.
pub fn foot_step(ph: f32) -> (f32, f32) {
    let u = (ph / std::f32::consts::TAU).rem_euclid(1.0);
    if u < 0.5 {
        return (1.0 - 4.0 * u, 0.0);
    }
    let w = (u - 0.5) * 2.0;
    let s = w * w * (3.0 - 2.0 * w); // smoothstep(0, 1, w)
    (-1.0 + 2.0 * s, (std::f32::consts::PI * w).sin())
}

/// The offset a layer takes from the walk: its own limb's, at the unit's real phase.
///
/// The shader's `footStep` is continuous (`c3e6031.pretty.js:22213`), so the offset is read from it
/// rather than from the two tabulated extremes: `footStep(ph + parity*PI) * (reach, lift) * amp`,
/// with `amp` the stride weight `clamp(walk.y, 0, 1)`. A unit standing still has `amp` 0 and draws
/// its feet where the geometry put them.
///
/// The limp (`walk.z`, `beanFeet` `:22213`) rides on top: the second foot's lift is scaled by
/// `1 - limp`, and the first foot shifts `-0.2 * limp` across. Both apply even at `amp` 0, as the
/// shader's foot centres do.
pub(crate) fn limb_shift(layer: &LayerDesc, walk: &WalkDesc, step: Step, m: &Motion) -> (f32, f32) {
    if !walk.has || layer.limb < 0 {
        return (0.0, 0.0);
    }
    let ph = step.phase() + layer.limb as f32 * std::f32::consts::PI;
    let (sx, sy) = foot_step(ph);
    let amp = m.stride.clamp(0.0, 1.0);
    let limp = m.limp.clamp(0.0, 1.0);
    let lift = if layer.limb == 1 { 1.0 - limp } else { 1.0 };
    let across = if layer.limb == 0 { -0.2 * limp } else { 0.0 };
    (sx * walk.reach * amp + across, -sy * walk.lift * amp * lift)
}

/// A unit's stride phase, in radians: the shader's `v_walk.x`, wrapped to one cycle.
///
/// `Left` and `Right` are the two phases a frozen silhouette used to carry, kept as named values.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Step(f32);

#[allow(non_upper_case_globals)]
impl Step {
    /// `footStep(0)`: the left foot fully forward and planted.
    pub const Left: Step = Step(0.0);
    /// `footStep(PI)`: the right foot forward.
    #[cfg_attr(not(test), allow(dead_code))]
    pub const Right: Step = Step(std::f32::consts::PI);

    /// The phase itself, one cycle wrapped, so two phases a cycle apart are the same step.
    pub fn phase(self) -> f32 {
        self.0
    }

    /// The step a unit's own phase names: the shader's `footStep(walk.x)` (`:22213`). A unit
    /// facing left is the same cycle mirrored by its quad, so the facing never flips it.
    pub fn of_phase(phase: f32) -> Step {
        Step(phase.rem_euclid(std::f32::consts::TAU))
    }
}

/// A unit's pose and its stride phase from a snapshot row: the two things the field asks for.
///
/// Every unit publishes its phase; how much of it moves the feet is the stride weight, which the
/// shader applies as `clamp(walk.y, 0, 1)` inside `footStep`'s offset, not here.
pub fn pose_and_step(pose_id: u8, variant: u8, phase: f32) -> (super::Pose, Step) {
    (super::pose_from_id(pose_id, variant), Step::of_phase(phase))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_foot_curve_is_the_shaders() {
        // Planted at phase 0, fully forward; planted at PI, fully back; lifted a full lift at
        // three quarters, half way through its swing.
        assert_eq!(foot_step(0.0), (1.0, 0.0));
        assert_eq!(foot_step(std::f32::consts::PI), (-1.0, 0.0));
        let (x, y) = foot_step(std::f32::consts::TAU * 0.75);
        assert!(
            x.abs() < 1e-6 && (y - 1.0).abs() < 1e-6,
            "swing is ({x}, {y})"
        );
        let (_, top) = foot_step(std::f32::consts::TAU * 0.625);
        assert!(
            (top - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-3,
            "quarter swing lifts {top}"
        );
        // A whole cycle comes back to the same place, and the second half is the lifted one.
        assert_eq!(foot_step(std::f32::consts::TAU), foot_step(0.0));
        assert_eq!(foot_step(std::f32::consts::PI * 0.25).1, 0.0);
    }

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
    fn the_phase_is_the_units_own() {
        use crate::sim::pose::{POSE_JAW_OPEN, POSE_WALK};
        // The walk pose draws its rest silhouette, but still carries the unit's phase.
        let (p, s) = pose_and_step(POSE_WALK, 0, std::f32::consts::PI);
        assert_eq!(p, super::super::Pose::Rest);
        assert_eq!(s.phase(), std::f32::consts::PI);
        // Every pose carries the phase; the stride weight is what keeps a still unit's feet put.
        let (p, s) = pose_and_step(POSE_JAW_OPEN, 0, 1.0);
        assert_eq!(p, super::super::Pose::JawOpen);
        assert_eq!(s.phase(), 1.0);
        // A phase a whole cycle on is the same step.
        assert_eq!(
            Step::of_phase(std::f32::consts::TAU + 0.5),
            Step::of_phase(0.5)
        );
    }

    /// The two feet of a bean brush, limb 0 and limb 1.
    fn bean_feet() -> (WalkDesc, &'static LayerDesc, &'static LayerDesc) {
        let brush = super::super::BrushId(0);
        let walk = super::super::walk_of(brush);
        assert!(walk.has, "the first brush has no walk");
        let layers = super::super::layers_pose(brush, super::super::Pose::Rest);
        let foot = |limb: i8| {
            layers
                .iter()
                .find(|l| l.limb == limb)
                .unwrap_or_else(|| panic!("no limb {limb}"))
        };
        (walk, foot(0), foot(1))
    }

    #[test]
    fn stride_size_scales_the_foot_offset() {
        let (walk, f0, _) = bean_feet();
        let full = Motion {
            stride: 1.0,
            ..Motion::REST
        };
        let half = Motion {
            stride: 0.5,
            ..full
        };
        let a = limb_shift(f0, &walk, Step::of_phase(0.0), &full);
        let b = limb_shift(f0, &walk, Step::of_phase(0.0), &half);
        assert!((b.0 - a.0 * 0.5).abs() < 1e-6, "{b:?} is not half of {a:?}");
    }

    #[test]
    fn limp_shifts_the_first_foot_and_shortens_the_second() {
        let (walk, f0, f1) = bean_feet();
        let flat = Motion {
            stride: 1.0,
            ..Motion::REST
        };
        let limping = Motion { limp: 1.0, ..flat };
        // Limb 0 shifts -0.2 across at any phase; its lift is untouched.
        let a = limb_shift(f0, &walk, Step::of_phase(0.0), &flat);
        let b = limb_shift(f0, &walk, Step::of_phase(0.0), &limping);
        assert!((b.0 - a.0 + 0.2).abs() < 1e-6, "first foot {a:?} -> {b:?}");
        assert_eq!(a.1, b.1);
        // Limb 1 at the top of its swing loses its whole lift.
        let p = std::f32::consts::TAU * 0.25;
        let a = limb_shift(f1, &walk, Step::of_phase(p), &flat);
        let b = limb_shift(f1, &walk, Step::of_phase(p), &limping);
        assert!(a.1 < 0.0, "limb 1 is not lifted at the top: {a:?}");
        assert_eq!(b.1, 0.0, "a full limp still lifts {b:?}");
    }
}
