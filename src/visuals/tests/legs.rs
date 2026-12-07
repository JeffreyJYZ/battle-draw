//! Beast legs: the hip stays put and the ankle swings with the stride phase.
//!
//! `sdTaper` in the shader runs from a fixed hip to a moving foot (`c3e6031.pretty.js:22213`); the
//! baked walk tables only translate the whole leg (`tools/geom/walk.ts` `LEG_APPROX`). These tests
//! hold the redraw: the hip end of each leg is where the geometry put it at every phase, the
//! ankle end moves, and a bean's feet are not touched.

use super::*;
use crate::types::Vec2;
use crate::visuals::*;

/// The five tapered beasts, by catalogue index.
const BEASTS: [u32; 5] = [8, 9, 11, 15, 19];

/// Every leg layer of a brush, as `(limb, loop)`.
fn legs_of(brush: u32) -> Vec<(i8, &'static [Loop])> {
    desc(BrushId(brush))
        .layers
        .iter()
        .filter(|l| is_beast_leg(BrushId(brush), l))
        .map(|l| (l.limb, l.loops))
        .collect()
}

#[test]
fn a_beasts_leg_hip_stays_fixed_while_its_ankle_moves() {
    for b in BEASTS {
        let layers = legs_of(b);
        assert!(!layers.is_empty(), "brush {b} has no beast leg");
        let walk = walk_of(BrushId(b));
        assert!(walk.has, "brush {b} has no walk table");
        for (limb, loops) in layers {
            let e = leg_ends(loops).expect("a leg with ends");
            // The shader's own offset at the two halves of the cycle, at full stride.
            let at = |phase: f32| {
                let (x, y) = foot_step(phase + limb as f32 * std::f32::consts::PI);
                (x * walk.reach, -y * walk.lift)
            };
            let (a, b2) = (at(0.0), at(std::f32::consts::PI));
            assert!(
                (a.0 - b2.0).abs() > 0.1 || (a.1 - b2.1).abs() > 0.1,
                "brush {b} limb {limb} does not move between the phases"
            );
            let (qa, qb) = (leg_quad(&e, a), leg_quad(&e, b2));
            // Point 3 is the hip itself: the pivot, unmoved by any phase.
            assert_eq!(
                qa[3], e.hip,
                "brush {b} limb {limb}: the hip is not its own point"
            );
            assert_eq!(
                qa[3], qb[3],
                "brush {b} limb {limb}: the hip moved with the foot"
            );
            // The rest of the hip cap stays a cap round it.
            for k in [2usize, 4] {
                let d = (qa[k][0] - e.hip[0]).hypot(qa[k][1] - e.hip[1]);
                assert!(
                    (d - e.w0 * 0.5).abs() < 1e-3,
                    "brush {b} limb {limb}: hip point {k} is {d} from the hip"
                );
            }
            // Points 0, 1 and 5 are the ankle's: they move.
            let moved = [0usize, 1, 5]
                .iter()
                .any(|&k| (qa[k][0] - qb[k][0]).hypot(qa[k][1] - qb[k][1]) > 0.05);
            assert!(moved, "brush {b} limb {limb}: the ankle did not move");
        }
    }
}

#[test]
fn a_cheetahs_knee_and_an_apes_elbow_move_between_two_phases() {
    for (brush, name) in [(15u32, "cheetah"), (11u32, "ape")] {
        let (limb, loops) = legs_of(brush).into_iter().next().expect("no beast leg");
        let e = leg_ends(loops).expect("a leg with ends");
        let walk = walk_of(BrushId(brush));
        let at = |phase: f32| {
            let (x, y) = foot_step(phase + limb as f32 * std::f32::consts::PI);
            let ankle = [e.ankle[0] + x * walk.reach, e.ankle[1] - y * walk.lift];
            let j = leg_joint(BrushId(brush), &e, ankle).expect("no joint");
            let mid = [(e.hip[0] + ankle[0]) * 0.5, (e.hip[1] + ankle[1]) * 0.5];
            (j.at, mid)
        };
        let (a, am) = at(0.0);
        let (b, _) = at(std::f32::consts::PI);
        assert!(
            (a[0] - b[0]).abs() + (a[1] - b[1]).abs() > 0.1,
            "{name}'s joint did not move between the phases"
        );
        // Not just the midpoint: the shader bends the limb off the straight line.
        let off = (a[0] - am[0]).hypot(a[1] - am[1]);
        assert!(off > 0.05, "{name}'s joint sits on the midpoint ({off})");
    }
}

#[test]
fn a_giants_stomp_lifts_its_foot_and_sets_it_down() {
    // The shader's `raised` through a stomp (`more.z` 3..4): up over GIANT_STOMP_HIT, down after.
    let hit = 0.5714;
    assert_eq!(giant_stomp_raise(0.0), 0.0);
    let up = giant_stomp_raise(hit * 0.5);
    assert!(up > 0.4 && up < 1.0, "halfway up the lift is {up}");
    assert!(
        (giant_stomp_raise(hit) - 1.0).abs() < 1e-3,
        "not at the top at the hit"
    );
    assert!(
        giant_stomp_raise(hit + 0.03) < 0.5,
        "the foot did not come down"
    );
    assert_eq!(giant_stomp_raise(1.0), 0.0);
}

#[test]
fn a_bean_foot_is_not_a_beast_leg() {
    // The soldier's feet are two exact rigid offsets, so the redraw must leave them alone.
    let soldier = BrushId(0);
    for l in desc(soldier).layers.iter().filter(|l| l.limb >= 0) {
        assert!(
            !is_beast_leg(soldier, l),
            "the soldier's {} was taken for a beast leg",
            l.tag
        );
    }
}

#[test]
fn the_drawn_boar_keeps_its_hips_across_the_cycle() {
    // End to end: the boar drawn at two phases, its leg fills read back. A leg is the six-point
    // hexagon the redraw builds, and its hip-most point (the top, -y up) is the same in both.
    let draw = |phase: f32| {
        let mut sh = rune::Shape::new();
        draw_unit_pose(
            &mut sh,
            BrushId(8),
            Pose::Rest,
            Vec2 { x: 400.0, y: 400.0 },
            0.0,
            26.0,
            (0.5, 0.5, 0.5),
            Step::Left,
            Motion {
                walk_phase: phase,
                stride: 1.0,
                ..Motion::REST
            },
        );
        sh
    };
    let leg_fills = |sh: &rune::Shape| -> Vec<Vec<[f32; 2]>> {
        sh.ops
            .iter()
            .filter_map(|op| match op {
                rune::shape::Op::FillCompound { contours, .. } => {
                    let pts: Vec<[f32; 2]> = contours.iter().flatten().copied().collect();
                    (pts.len() == 6).then_some(pts)
                }
                _ => None,
            })
            .collect()
    };
    let a = leg_fills(&draw(0.0));
    let b = leg_fills(&draw(std::f32::consts::PI));
    // Four legs, far pair first: the shader's loop draws k 0..3.
    assert_eq!(a.len(), 4, "the boar drew {} six-point legs", a.len());
    assert_eq!(a.len(), b.len(), "the phases drew different leg counts");
    for (la, lb) in a.iter().zip(&b) {
        // Point 3 of the hexagon is the hip (`legs.rs`).
        let (ta, tb) = (la[3], lb[3]);
        assert!(
            (ta[0] - tb[0]).abs() < 1e-3 && (ta[1] - tb[1]).abs() < 1e-3,
            "a boar hip moved with the stride: {ta:?} against {tb:?}"
        );
        assert!(la != lb, "a boar leg did not move at all");
    }
}
