//! The front canopy: whole for everyone, cut where a perched or hanging unit sits in it.

use super::*;
use crate::battle::field;
use crate::sim::pose::POSE_HANG;
use crate::sim::snapshot::{SnapTerrain, SnapUnit};
use crate::types::BrushId;
use rune::shape::Op;

fn green() -> (f32, f32, f32) {
    crate::battle::ground::terrain_color(crate::sim::terrain::TerrainKind::Tree)
}

fn tree() -> SnapTerrain {
    SnapTerrain {
        kind: 6,
        pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
        radius: 5.5,
        canopy: 5.5 * 3.2,
        ..SnapTerrain::default()
    }
}

fn unit(brush: u32, x: f32, y: f32, radius: f32, pose: u8) -> SnapUnit {
    SnapUnit {
        pos: crate::types::Vec2 { x, y },
        alive: true,
        brush: BrushId(brush),
        radius,
        color: crate::data::BRUSHES[brush as usize].color,
        pose,
        ..SnapUnit::default()
    }
}

fn render(units: Vec<SnapUnit>) -> Shape {
    let snap = Snapshot {
        terrains: vec![tree()],
        units,
        ..Snapshot::default()
    };
    let mut order: Vec<usize> = (0..snap.units.len()).collect();
    order.sort_by(|&a, &b| {
        snap.units[a]
            .pos
            .y
            .partial_cmp(&snap.units[b].pos.y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    field::shape(&snap, &order, 1280.0, 720.0)
}

/// The contour count of every fill in the tree's own green, in paint order: the back canopy, then
/// the front one.
fn canopy(sh: &Shape) -> Vec<usize> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } if (color.r - green().0).abs() < 0.01
                && (color.g - green().1).abs() < 0.01
                && (color.b - green().2).abs() < 0.01 =>
            {
                Some(contours.len())
            }
            _ => None,
        })
        .collect()
}

/// The bounding box `[x0, width, y0, height]` of every fill in the tree's own green, in paint
/// order: the back canopy, then the front one.
fn canopy_boxes(sh: &Shape) -> Vec<[f32; 4]> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } if (color.r - green().0).abs() < 0.01
                && (color.g - green().1).abs() < 0.01
                && (color.b - green().2).abs() < 0.01 =>
            {
                let (mut x0, mut x1) = (f32::MAX, f32::MIN);
                let (mut y0, mut y1) = (f32::MAX, f32::MIN);
                for p in contours.iter().flatten() {
                    x0 = x0.min(p[0]);
                    x1 = x1.max(p[0]);
                    y0 = y0.min(p[1]);
                    y1 = y1.max(p[1]);
                }
                Some([x0, x1 - x0, y0, y1 - y0])
            }
            _ => None,
        })
        .collect()
}

/// The front pass is the same canopy at the same size as the back one: a smaller front canopy
/// would cut a climber outside its tree.
#[test]
fn the_front_canopy_is_drawn_at_the_trees_own_size() {
    let b = canopy_boxes(&render(vec![unit(
        0,
        400.0,
        401.0,
        8.63,
        crate::sim::pose::POSE_REST,
    )]));
    assert_eq!(b.len(), 2, "a tree drew {} canopy fills", b.len());
    let (back, front) = (b[0], b[1]);
    for k in 0..4 {
        assert!(
            (back[k] - front[k]).abs() < 0.5,
            "the front canopy {front:?} is not the back one {back:?}"
        );
    }
}

#[test]
fn a_non_climber_keeps_the_whole_canopy_front() {
    let c = canopy(&render(vec![unit(
        0,
        400.0,
        401.0,
        8.63,
        crate::sim::pose::POSE_REST,
    )]));
    assert_eq!(
        c.len(),
        2,
        "a tree drew {} canopy fills, not a back and a front",
        c.len()
    );
    assert_eq!(c[0], 1, "the back canopy is not whole");
    assert_eq!(c[1], 1, "the front canopy is not whole over a non-climber");
}

#[test]
fn a_perched_sniper_cuts_the_canopy_front() {
    // A sniper held on the trunk's anchor (tree + 1 px) is perched; the sim gives it no pose, so
    // its position is the state the snapshot publishes.
    let c = canopy(&render(vec![unit(
        2,
        400.0,
        401.0,
        8.63,
        crate::sim::pose::POSE_REST,
    )]));
    assert_eq!(c.len(), 2, "the perched tree lost a canopy fill");
    assert_eq!(c[0], 1, "the back canopy was cut too");
    assert!(
        c[1] > 1,
        "the front canopy was not cut for the perched sniper: {} contour(s)",
        c[1]
    );
}

#[test]
fn a_hanging_ape_cuts_the_canopy_front() {
    let c = canopy(&render(vec![unit(11, 430.0, 400.0, 13.5, POSE_HANG)]));
    assert_eq!(c.len(), 2, "the hanging tree lost a canopy fill");
    assert!(c[1] > 1, "the front canopy was not cut for the hanging ape");
}

#[test]
fn a_climber_far_from_the_tree_cuts_nothing() {
    let c = canopy(&render(vec![
        unit(0, 200.0, 400.0, 8.63, crate::sim::pose::POSE_REST),
        unit(2, 700.0, 401.0, 8.63, crate::sim::pose::POSE_REST),
    ]));
    assert_eq!(c[1], 1, "a sniper across the field cut the tree");
}
