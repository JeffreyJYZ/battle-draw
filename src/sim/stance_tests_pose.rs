//! The stance ramps and the pose ids they resolve to, plus determinism.
//!
//! Split from `stance_tests.rs` so each file stays under the repo's per-file cap.

use crate::types::Vec2;

#[path = "stance_tests_fixtures.rs"]
#[allow(dead_code)] // shared fixtures: each includer uses only its subset
mod fixtures;
use fixtures::{AT, duel, index, run, tree};

#[test]
fn a_plain_unit_carries_no_stance_at_all() {
    let (mut w, me, them) = duel(index("Soldier"), 400.0);
    tree(
        &mut w,
        Vec2 {
            x: AT.x + 20.0,
            y: AT.y,
        },
    );
    run(&mut w, me, Some(them), 300, 1.0 / 60.0, false);
    let s = w.units[me].stance;
    assert_eq!(s.prone, 0.0, "only the sniper lies down");
    assert_eq!(s.perch, 0, "only the ape and sniper take trees");
    assert_eq!(s.climb, 0.0);
}

#[test]
fn the_same_seed_replays_the_same_stance() {
    fn once() -> (f32, u32, f32) {
        let (mut w, me, them) = duel(index("Sniper"), 400.0);
        let _ = tree(
            &mut w,
            Vec2 {
                x: AT.x + 20.0,
                y: AT.y,
            },
        );
        run(&mut w, me, Some(them), 200, 1.0 / 60.0, false);
        let s = w.units[me].stance;
        (s.prone, s.perch, s.climb)
    }
    assert_eq!(once(), once(), "the stance pass must be deterministic");
}

#[test]
fn the_pose_mapping_reads_this_state() {
    use crate::sim::pose::{POSE_HANG, POSE_PRONE, pose_for};
    // A sniper flat on the ground draws the prone silhouette.
    let (mut w, me, them) = duel(index("Sniper"), 400.0);
    run(&mut w, me, Some(them), 120, 1.0 / 60.0, false);
    assert_eq!(
        pose_for(&w.units[me]).0,
        POSE_PRONE,
        "prone must reach the pose"
    );
    // An ape up a tree draws the hang, and the same ape on the ground does not.
    let (mut w, me, them) = duel(index("Ape"), 400.0);
    tree(
        &mut w,
        Vec2 {
            x: AT.x + 20.0,
            y: AT.y,
        },
    );
    run(&mut w, me, Some(them), 200, 1.0 / 60.0, false);
    assert_eq!(
        pose_for(&w.units[me]).0,
        POSE_HANG,
        "a perched ape must hang"
    );
    w.units[me].stance.perch = 0;
    w.units[me].stance.climb = 0.0;
    assert_ne!(
        pose_for(&w.units[me]).0,
        POSE_HANG,
        "on the ground it must not"
    );
}
