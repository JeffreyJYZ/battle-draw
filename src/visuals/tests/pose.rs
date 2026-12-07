//! The pose branches and the layer masks.
//!
//! Three things are asserted that the rest-only file could not:
//!
//! 1. **Every pose matches its own SDF.** Each pose the shader branches on (Zombie jaw, Sniper prone,
//!    Ape hang, Snake agape, Roman `romanV` 0..4) is marched from its branch's SDF and checked against
//!    that SDF within 1% — so a pose is a real shape, not a relabelled rest silhouette.
//! 2. **The public API resolves a pose to the pose's loops**, and `silhouette` is exactly
//!    `silhouette_pose(_, Pose::Rest)`.
//! 3. **The three masks have the aspect their shader draws.** A wall ridge is `WALL_ASPECT` 2.5:1; the
//!    water band is wide and shallow; the ice sheet is wider than tall.

use super::*;
use data::{RowPose, compare_parts, rows};

/// The poses each brush must carry, matching `tools/geom/poses.ts`.
const ZOMBIE_POSES: [&str; 2] = ["jaw-open", "jaw-shut"];
const SNIPER_POSES: [&str; 1] = ["prone"];
const APE_POSES: [&str; 1] = ["hang"];
const SNAKE_POSES: [&str; 1] = ["agape"];
const ROMAN_POSES: [&str; 5] = ["roman0", "roman1", "roman2", "roman3", "roman4"];

fn poses_of(name: &str) -> Vec<RowPose> {
    rows()
        .into_iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("{name}"))
        .poses
}

fn bbox(loops: &[super::super::Loop]) -> (f32, f32) {
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for l in loops {
        for &(x, y) in l.pts {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    (x1 - x0, y1 - y0)
}

#[test]
fn every_pose_matches_its_branch_sdf() {
    let mut checked = 0usize;
    let mut worst = (0.0f32, String::new());
    for row in &rows() {
        for p in &row.poses {
            let (_, _, delta) = compare_parts(&p.sdf, &p.loops);
            assert!(
                delta < 0.01,
                "{}/{}: drawn vs its SDF {:.2}% apart",
                row.name,
                p.name,
                delta * 100.0
            );
            if delta > worst.0 {
                worst = (delta, format!("{}/{}", row.name, p.name));
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 10, "expected 10 pose extremes, checked {checked}");
    println!("worst pose delta: {} at {:.2}%", worst.1, worst.0 * 100.0);
}

#[test]
fn the_pose_families_are_all_present() {
    // Each branching family the shader has must appear, with the exact pose names the API resolves.
    let names =
        |brush: &str| -> Vec<String> { poses_of(brush).into_iter().map(|p| p.name).collect() };
    assert_eq!(names("Zombie"), ZOMBIE_POSES);
    assert_eq!(names("Sniper"), SNIPER_POSES);
    assert_eq!(names("Ape"), APE_POSES);
    assert_eq!(names("Snake"), SNAKE_POSES);
    assert_eq!(names("Roman"), ROMAN_POSES);
    // No other brush branches on a pose: a brush that gained one without the shader branch would be
    // a pose nobody draws.
    let all = rows();
    let mut with_poses: Vec<&str> = all
        .iter()
        .filter(|r| !r.poses.is_empty())
        .map(|r| r.name.as_str())
        .collect();
    with_poses.sort();
    assert_eq!(with_poses, ["Ape", "Roman", "Snake", "Sniper", "Zombie"]);
}

#[test]
fn a_zombie_jaw_opens_and_shuts() {
    // The two extremes differ: gaping is a deeper bite out of the face than clamped, so the drawn
    // area is smaller open than shut (the mouth hole is bigger).
    let open = silhouette_pose(BrushId(16), Pose::JawOpen);
    let shut = silhouette_pose(BrushId(16), Pose::JawShut);
    assert!(
        !open.is_empty() && !shut.is_empty(),
        "a jaw pose drew nothing"
    );
    let area = |l: &[Loop]| -> f32 {
        let mut a = 0.0;
        for lp in l {
            let mut s = 0.0;
            for i in 0..lp.pts.len() {
                let p = lp.pts[i];
                let q = lp.pts[(i + 1) % lp.pts.len()];
                s += p.0 * q.1 - q.0 * p.1;
            }
            a += (if lp.hole { -1.0 } else { 1.0 }) * (s / 2.0).abs();
        }
        a
    };
    assert!(
        area(open) < area(shut),
        "open jaw {} should cut more than shut {}",
        area(open),
        area(shut)
    );
}

#[test]
fn a_prone_sniper_lies_lower_than_it_stands() {
    let stand = bbox(silhouette(BrushId(2)));
    let prone = bbox(silhouette_pose(BrushId(2), Pose::Prone));
    assert!(
        prone.1 < stand.1,
        "prone {} not lower than {}",
        prone.1,
        stand.1
    );
    assert!(
        prone.0 > stand.0,
        "prone {} not longer than {}",
        prone.0,
        stand.0
    );
}

#[test]
fn the_roman_variants_differ() {
    // romanV 0 (plume/bronze, spear) and 4 (big scutum) are the two extremes; the brush's variant
    // alone must not be the rest silhouette for every look.
    let v0 = silhouette_pose(BrushId(3), Pose::Roman(0));
    let v4 = silhouette_pose(BrushId(3), Pose::Roman(4));
    let a0 = bbox(v0);
    let a4 = bbox(v4);
    assert!(
        (a0.1 - a4.1).abs() > 0.01 || (a0.0 - a4.0).abs() > 0.01,
        "roman 0 {a0:?} and roman 4 {a4:?} are the same shape"
    );
    // An out-of-range variant falls back to rest rather than drawing nothing.
    assert_eq!(
        silhouette_pose(BrushId(3), Pose::Roman(9)).as_ptr(),
        silhouette(BrushId(3)).as_ptr(),
        "an unknown romanV must fall back to rest"
    );
}

#[test]
fn rest_is_exactly_the_existing_silhouette() {
    for i in 0..29u32 {
        let b = BrushId(i);
        assert_eq!(
            silhouette_pose(b, Pose::Rest).as_ptr(),
            silhouette(b).as_ptr(),
            "brush {i}: rest and silhouette disagree"
        );
    }
    // A pose a brush has no branch for falls back to rest too.
    assert_eq!(
        silhouette_pose(BrushId(0), Pose::Prone).as_ptr(),
        silhouette(BrushId(0)).as_ptr()
    );
    assert!(silhouette_pose(BrushId(999), Pose::Rest).is_empty());
}

#[test]
fn the_wall_mask_is_the_ridge_aspect() {
    // The wall layer is the mask its shader samples: a ridge exactly 2.5× as wide as deep
    // (WALL_ASPECT in src/sim/terrain_shape.rs, which reads it off the walls fragment shader).
    let (w, h) = bbox(silhouette(BrushId(22)));
    let aspect = w / h;
    assert!(
        (aspect - 2.5).abs() < 0.05,
        "wall mask aspect {aspect:.3} is not the 2.5 ridge"
    );
}

#[test]
fn the_water_and_ice_masks_are_wide_bands() {
    // Water is a shallow surface band and ice a flat sheet: both wider than tall, unlike a unit.
    for (brush, name) in [(23u32, "water"), (24, "ice")] {
        let (w, h) = bbox(silhouette(BrushId(brush)));
        assert!(w > h * 1.8, "{name} mask {w:.2}x{h:.2} is not a wide band");
    }
}
