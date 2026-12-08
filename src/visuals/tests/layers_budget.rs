//! The ink rim's budget: how many ops a unit may add, and what 5000 of them cost.
//!
//! Split from `layers_ink.rs` so the rim's own behaviour and its cost stay two readable files.
//!
//! The always-run test holds the deterministic work: one unit's ops, layers and points against
//! the generator's budgets, and that 5000 units are exactly 5000 of one. Wall time depends on the
//! machine's load while the suite runs in parallel, so the 60 Hz check is a bench, `#[ignore]`d
//! like `skeleton_bench`: `cargo test --lib layers_budget -- --ignored --nocapture`.

use super::layers_fixture::{counts, draw_at, ops_of};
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

/// The reference's own crowd size (`REPORT.md`: a 5000-unit field).
const UNITS: usize = 5000;

/// Draw `n` of one unit kind into `sh`, each at its own spot on a 100-wide grid: the same unit
/// everywhere, so a count over the field is exactly `n` of one.
fn draw(sh: &mut rune::Shape, n: usize, brush: u32, step: Step, motion: Motion) {
    for i in 0..n as u32 {
        crate::visuals::draw_unit_pose(
            sh,
            BrushId(brush),
            Pose::Rest,
            Vec2 {
                x: (i % 100) as f32 * 12.0,
                y: (i / 100) as f32 * 12.0,
            },
            0.0,
            26.0,
            (0.5, 0.5, 0.5),
            step,
            motion,
        );
    }
}

/// The two draws the frame pays: the resting crowd, and the worst unit the file carries (a risen
/// Roman with every layer live, at a full stride).
fn kinds() -> [(&'static str, u32, Step, Motion); 2] {
    [
        ("resting units", 0, Step::Left, Motion::REST),
        (
            "worst units",
            3,
            Step::of_phase(0.4),
            Motion {
                stride: 1.0,
                undead: true,
                ..Motion::REST
            },
        ),
    ]
}

#[test]
fn drawing_5000_units_stays_within_its_op_budget() {
    // One unit's own cost against the generator's budgets, then 5000 of it: a count that is not
    // 5000 of one means per-unit state leaked or a layer was dropped when the field is crowded.
    for (what, brush, step, motion) in kinds() {
        let mut one = rune::Shape::new();
        draw(&mut one, 1, brush, step, motion);
        let (ops, layers, points) = counts(&one);
        assert!(ops <= MAX_OPS, "{what} draw {ops} ops, over {MAX_OPS}");
        assert!(
            layers <= MAX_LAYERS,
            "{what} draw {layers} layers, over {MAX_LAYERS}"
        );
        assert!(points > 0, "{what} drew no points");
        let mut all = rune::Shape::new();
        draw(&mut all, UNITS, brush, step, motion);
        assert_eq!(
            counts(&all),
            (ops * UNITS, layers * UNITS, points * UNITS),
            "5000 {what} are not 5000 of one"
        );
    }
}

#[test]
#[ignore = "wall clock: run alone, cargo test --lib layers_budget -- --ignored --nocapture"]
fn drawing_5000_units_stays_cheap() {
    use std::time::Instant;
    // One warm-up pass first, then the best of three: the first build pays for the allocator's
    // pages and the shape's own growth, which is not the per-frame cost being measured.
    for (what, brush, step, motion) in kinds() {
        let build = || -> f64 {
            let mut sh = rune::Shape::new();
            let t = Instant::now();
            draw(&mut sh, UNITS, brush, step, motion);
            t.elapsed().as_secs_f64() * 1000.0
        };
        let _ = build();
        let ms = (0..3).map(|_| build()).fold(f64::MAX, f64::min);
        println!("5000 {what}: {ms:.1} ms");
        // A frame's build must stay inside the 16.7 ms a 60 Hz tick has: 5000 units is the
        // reference's own crowd size, so this is the worst case, not a normal frame.
        //
        // A shared CI runner is several times slower than a dev machine and runs the suite's
        // other tests beside this one, so there the bound is a smoke check against a real
        // regression, not the 60 Hz target; the local run keeps the strict one.
        let budget = if std::env::var_os("CI").is_some() {
            100.0
        } else {
            16.7
        };
        assert!(
            ms < budget,
            "5000 {what} took {ms:.1} ms, over the {budget:.1} ms budget"
        );
    }
}
