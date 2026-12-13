//! The wall face's courses: staggered joints between rows, and no white seam where
//! neighbouring stamps meet.

use super::*;
use crate::battle::terrain_detail::mask;
use crate::battle::terrain_wall::{BLOCK, WALL_FACE_PX};
use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::types::{BrushId, Vec2};
use rune::shape::Op;

#[test]
fn course_offsets_differ_between_rows() {
    // A running bond: the vertical joints of one course sit half a block from the next
    // course's, so the face reads as staggered brickwork, never one tick row.
    let loops = mask(BrushId(22), Vec2 { x: 400.0, y: 400.0 }, 80.0);
    let step = WALL_FACE_PX / COURSES as f32;
    let mut by_course: Vec<Vec<f32>> = vec![Vec::new(); COURSES];
    for l in course_lines(&loops) {
        let vertical = l.len() >= 2 && l.iter().all(|p| (p[0] - l[0][0]).abs() < 0.01);
        if !vertical {
            continue;
        }
        let Some(b) = ridge_bottom(&loops, l[0][0]) else {
            continue;
        };
        let course = ((l[0][1] - b) / step).round() as usize;
        if course < COURSES {
            by_course[course].push(l[0][0] % BLOCK);
        }
    }
    for pair in by_course.windows(2) {
        assert!(
            !pair[0].is_empty() && !pair[1].is_empty(),
            "a course drew no joints: {:?}",
            by_course.iter().map(|v| v.len()).collect::<Vec<_>>()
        );
        let differs = pair[0].iter().any(|a| {
            pair[1]
                .iter()
                .any(|b| ((a - b).abs() - BLOCK * 0.5).abs() < 1.0)
        });
        assert!(differs, "adjacent courses share their joint offsets");
    }
}

#[test]
fn a_wall_run_leaves_no_white_seam_between_stamps() {
    // Three stamps at the stroke spacing: the centreline through the top and face is
    // inked all the way across each boundary, never canvas showing through.
    let r = 14.0;
    let spacing = 2.0 * r;
    let terrains: Vec<SnapTerrain> = (0..3)
        .map(|i| SnapTerrain {
            kind: 0,
            pos: Vec2 {
                x: 400.0 + i as f32 * spacing,
                y: 400.0,
            },
            radius: r,
            ..SnapTerrain::default()
        })
        .collect();
    let snap = Snapshot {
        terrains,
        ..Snapshot::default()
    };
    let sh = crate::battle::field::shape(&snap, &[], 1280.0, 720.0);
    let contours: Vec<Vec<Vec<[f32; 2]>>> = sh
        .ops
        .iter()
        .skip(1)
        .filter_map(|op| match op {
            Op::FillCompound { contours, .. } => Some(contours.clone()),
            _ => None,
        })
        .collect();
    for y in [400.0, 400.0 + WALL_FACE_PX * 0.5] {
        let mut x = 400.0;
        while x <= 400.0 + 2.0 * spacing {
            assert!(
                contours
                    .iter()
                    .any(|c| crate::battle::terrain_detail::inside(c, [x, y])),
                "white seam in a wall run at ({x:.1}, {y:.1})"
            );
            x += 0.5;
        }
    }
}
