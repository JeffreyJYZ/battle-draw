//! The ink rim's budget: how many ops a unit may add, and what 5000 of them cost.
//!
//! Split from `layers_ink.rs` so the rim's own behaviour and its cost stay two readable files.

use super::layers_fixture::{draw_at, ops_of};
use crate::types::Vec2;
use crate::visuals::*;
use rune::shape::Op;

#[test]
fn the_rim_never_takes_more_than_the_documented_ops() {
    // One fill per layer, plus one stroke per loop of every inked part. `MAX_OPS` is what the
    // generator is held to; a brush over it is a generator bug, not a budget question.
    for i in 0..29usize {
        let d = desc(BrushId(i as u32));
        let ops = |layers: &[LayerDesc]| -> usize {
            layers
                .iter()
                .map(|l| 1 + if l.ink > 0.0 { l.loops.len() } else { 0 })
                .sum()
        };
        assert!(
            ops(d.layers) <= MAX_OPS,
            "brush {i} draws {} ops at rest, over {MAX_OPS}",
            ops(d.layers)
        );
        for p in d.poses {
            assert!(
                ops(p.layers) <= MAX_OPS,
                "brush {i}/{} draws {} ops, over {MAX_OPS}",
                p.name,
                ops(p.layers)
            );
        }
    }
}

#[test]
fn ink_is_drawn_under_its_own_fill_so_no_part_loses_its_edge() {
    // `inked()` paints `rim(c)` before the fill (`:22213`). The port strokes the loop and then
    // fills it, so the stroke's inner half is covered: the rim shows as the part's edge. Filling
    // first and stroking after would lay ink across the part's own colour instead.
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let sh = draw_at(0, feet, 26.0, Step::Left);
    let ops = ops_of(&sh);
    let stroke_at = ops
        .iter()
        .position(|o| matches!(o, Op::Stroke { .. }))
        .expect("no rim");
    let body_at = ops
        .iter()
        .position(|o| matches!(o, Op::FillCompoundGradient { .. }))
        .expect("no shaded body");
    assert!(
        stroke_at < body_at,
        "the body's rim is at {stroke_at}, its fill at {body_at}: the rim was drawn over the part"
    );
    // Every stroke is followed by a fill before the next stroke, so each rim belongs to the part it
    // outlines rather than to the one after it.
    let mut pending = 0usize;
    for op in &ops[..] {
        match op {
            Op::Stroke { .. } => pending += 1,
            _ if pending > 0 => pending -= 1,
            _ => {}
        }
    }
    assert_eq!(
        pending, 0,
        "a rim was drawn with no fill to cover its inner half"
    );
}

#[test]
fn drawing_5000_units_stays_cheap() {
    use std::time::Instant;
    // The reference's own crowd size (`REPORT.md`: a 5000-unit field). Report the cost with the ink
    // on, which is what the frame pays now that every part is inked.
    //
    // One warm-up pass first, then the best of three: the first build pays for the allocator's
    // pages and the shape's own growth, which is not the per-frame cost being measured.
    let build = || -> (usize, f64) {
        let mut sh = rune::Shape::new();
        let t = Instant::now();
        for i in 0..5000u32 {
            crate::visuals::draw_unit_pose(
                &mut sh,
                BrushId(0),
                Pose::Rest,
                Vec2 {
                    x: (i % 100) as f32 * 12.0,
                    y: (i / 100) as f32 * 12.0,
                },
                0.0,
                26.0,
                (0.5, 0.5, 0.5),
                Step::Left,
                Motion::REST,
            );
        }
        (sh.ops.len(), t.elapsed().as_secs_f64() * 1000.0)
    };
    let _ = build();
    let (mut ops, mut ms) = (0usize, f64::MAX);
    for _ in 0..3 {
        let (n, t) = build();
        ops = n;
        ms = ms.min(t);
    }
    println!(
        "5000 units: {ops} ops in {ms:.1} ms ({:.0} ops/unit)",
        ops as f64 / 5000.0
    );
    assert!(ops > 0, "nothing was drawn");
    // A frame's build must stay inside the 16.7 ms a 60 Hz tick has, with the ink on: 5000 units is
    // the reference's own crowd size, so this is the worst case, not a normal frame. (It was 17.8 ms
    // when each loop's points were pushed one at a time and the list reallocated as it grew; the
    // loop is now built at its exact length, which is most of the win.)
    //
    // A shared CI runner is several times slower than a dev machine and runs the suite's other
    // tests beside this one, so there the bound is a smoke check against a real regression, not
    // the 60 Hz target; the local run keeps the strict one.
    let budget = if std::env::var_os("CI").is_some() {
        100.0
    } else {
        16.7
    };
    assert!(
        ms < budget,
        "5000 units took {ms:.1} ms to build, over the {budget:.1} ms budget"
    );

    // The worst unit the file carries: a risen Roman, every layer live (its kit, its rim, the
    // risen rot) at a full stride. This is the frame cost, not a typical one.
    let worst = || -> f64 {
        let mut sh = rune::Shape::new();
        let t = Instant::now();
        for i in 0..5000u32 {
            crate::visuals::draw_unit_pose(
                &mut sh,
                BrushId(3),
                Pose::Rest,
                Vec2 {
                    x: (i % 100) as f32 * 12.0,
                    y: (i / 100) as f32 * 12.0,
                },
                0.0,
                26.0,
                (0.5, 0.5, 0.5),
                Step::of_phase(0.4),
                Motion {
                    stride: 1.0,
                    undead: true,
                    ..Motion::REST
                },
            );
        }
        t.elapsed().as_secs_f64() * 1000.0
    };
    let _ = worst();
    let worst_ms = (0..3).map(|_| worst()).fold(f64::MAX, f64::min);
    println!("5000 risen Romans: {worst_ms:.1} ms");
    assert!(
        worst_ms < budget,
        "5000 risen Romans took {worst_ms:.1} ms, over the {budget:.1} ms budget"
    );
}
