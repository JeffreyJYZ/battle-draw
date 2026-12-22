//! Prefix stability of the stamp walk: appending a tail point never moves an
//! earlier stamp, and distinct strokes that share a start still diverge.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::spawn;
use crate::types::{Drawing, Stroke, Vec2};

fn stroke(points: Vec<Vec2>, width: f32, brush: u32) -> Stroke {
    Stroke {
        points,
        width,
        brush,
    }
}

fn line(n: usize, width: f32, brush: u32) -> Stroke {
    let pts = (0..=n)
        .map(|i| Vec2 {
            x: i as f32 * 20.0,
            y: 0.0,
        })
        .collect();
    stroke(pts, width, brush)
}

fn arc(n: usize) -> Stroke {
    // A quarter turn: 0.4 rad a step on a 80 px radius, so every chord is well
    // over the 6 px that resolves a facing.
    let pts = (0..=n)
        .map(|i| {
            let a = i as f32 * 0.4;
            Vec2 {
                x: 200.0 + 80.0 * a.cos(),
                y: 200.0 - 80.0 * a.sin(),
            }
        })
        .collect();
    stroke(pts, 16.0, 0)
}

fn assert_prefix_kept(a: &Stroke, b: &Stroke, spacing: f32) {
    let sa = spawn::stamp_points(a, spacing, spawn::stamp_budget(a, spacing));
    let sb = spawn::stamp_points(b, spacing, spawn::stamp_budget(b, spacing));
    assert!(!sa.is_empty(), "the shorter stroke must stamp");
    assert!(
        sb.len() >= sa.len(),
        "appending must not shrink stamp count"
    );
    for (i, (pa, ha)) in sa.iter().enumerate() {
        let (pb, hb) = sb[i];
        assert_eq!(pa.x.to_bits(), pb.x.to_bits(), "stamp {i} x moved");
        assert_eq!(pa.y.to_bits(), pb.y.to_bits(), "stamp {i} y moved");
        assert_eq!(ha.to_bits(), hb.to_bits(), "stamp {i} heading moved");
    }
}

#[test]
fn appending_a_tail_point_keeps_earlier_preview_stamps() {
    let spacing = UNIT_DEFS[0].brush_spacing;
    for n in 1..6 {
        assert_prefix_kept(&line(n, 20.0, 0), &line(n + 1, 20.0, 0), spacing);
    }
}

#[test]
fn a_curved_stroke_keeps_its_prefix() {
    let spacing = UNIT_DEFS[0].brush_spacing;
    for n in 1..5 {
        assert_prefix_kept(&arc(n), &arc(n + 1), spacing);
    }
}

#[test]
fn width_brush_and_spacing_keep_prefix_stability() {
    for (width, brush) in [(8.0f32, 0u32), (20.0, 0), (12.0, 3), (18.0, 8)] {
        let spacing = UNIT_DEFS[brush as usize].brush_spacing;
        for n in 1..4 {
            assert_prefix_kept(&line(n, width, brush), &line(n + 1, width, brush), spacing);
        }
    }
}

/// Units one drawing spawns, in stamp order.
fn units(strokes: Vec<Stroke>) -> Vec<crate::sim::world::Unit> {
    spawn::spawn_units(&Drawing { strokes }, 0)
}

#[test]
fn two_identical_strokes_in_one_drawing_draw_different_stamps() {
    let st = line(4, 20.0, 0);
    let n = units(vec![st.clone()]).len();
    assert!(n > 0, "the stroke must stamp");
    let both = units(vec![st.clone(), st]);
    assert_eq!(both.len(), 2 * n, "each stroke keeps its own stamp count");
    let same = (0..n).all(|i| {
        let (a, b) = (&both[i], &both[n + i]);
        a.pos.x.to_bits() == b.pos.x.to_bits() && a.pos.y.to_bits() == b.pos.y.to_bits()
    });
    assert!(
        !same,
        "two identical strokes in one drawing must not share every stamp"
    );
}

#[test]
fn appending_to_the_second_stroke_keeps_its_earlier_stamps() {
    let first = line(2, 20.0, 0);
    let n0 = units(vec![first.clone()]).len();
    let st = line(3, 20.0, 0);
    let before = units(vec![first.clone(), st.clone()]);
    let mut grown = st;
    grown.points.push(Vec2 { x: 400.0, y: 0.0 });
    let after = units(vec![first, grown]);
    let tail = &before[n0..];
    assert!(!tail.is_empty(), "the second stroke must stamp");
    assert!(after.len() - n0 >= tail.len());
    for (i, (a, b)) in tail.iter().zip(&after[n0..]).enumerate() {
        assert_eq!(a.pos.x.to_bits(), b.pos.x.to_bits(), "stamp {i} x moved");
        assert_eq!(a.pos.y.to_bits(), b.pos.y.to_bits(), "stamp {i} y moved");
        assert_eq!(
            a.facing.to_bits(),
            b.facing.to_bits(),
            "stamp {i} heading moved"
        );
    }
}

#[test]
fn two_strokes_sharing_a_start_diverge() {
    let spacing = UNIT_DEFS[0].brush_spacing;
    let a = stroke(
        vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 60.0, y: 0.0 },
            Vec2 { x: 120.0, y: 0.0 },
        ],
        12.0,
        0,
    );
    let b = stroke(
        vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 60.0, y: 4.0 },
            Vec2 { x: 120.0, y: 0.0 },
        ],
        12.0,
        0,
    );
    let sa = spawn::stamp_points(&a, spacing, spawn::stamp_budget(&a, spacing));
    let sb = spawn::stamp_points(&b, spacing, spawn::stamp_budget(&b, spacing));
    assert!(!sa.is_empty() && !sb.is_empty());
    assert!(
        sa.iter()
            .zip(&sb)
            .any(|(p, q)| p.0.x.to_bits() != q.0.x.to_bits() || p.0.y.to_bits() != q.0.y.to_bits()),
        "strokes that share a start but not a path must not share every stamp"
    );
}
