//! The cost of a skeleton: 5000 risen bodies, cage, ink and pinprick.
//!
//! Split from `skeleton.rs` so each file stays one responsibility and under the repo's cap.
//!
//! The always-run test holds the deterministic work: the shape ops, fills and points one unit
//! draws, against the generator's own budgets, and that 5000 units are exactly 5000 of them.
//! Wall time is a property of the machine's load while the suite runs in parallel, so the
//! 60 Hz check is a bench, `#[ignore]`d like `effects_bench`:
//! `cargo test --lib skeleton_bench -- --ignored --nocapture`.

use crate::types::Vec2;
use crate::visuals::*;
use rune::shape::Op;

/// The reference's own crowd size (`REPORT.md`).
const UNITS: usize = 5000;

fn skeleton() -> Motion {
    Motion {
        undead: true,
        skeletal: true,
        ..Motion::REST
    }
}

/// Draw `n` risen Roman skeletons into `sh`: the worst unit the file carries, its cage and ink
/// live beside every layer it already draws.
fn draw(sh: &mut rune::Shape, n: usize) {
    for i in 0..n as u32 {
        crate::visuals::draw_unit_pose(
            sh,
            BrushId(3),
            Pose::Rest,
            Vec2 {
                x: (i % 100) as f32 * 12.0,
                y: (i / 100) as f32 * 12.0,
            },
            0.0,
            26.0,
            (0.5, 0.5, 0.5),
            Step::Left,
            skeleton(),
        );
    }
}

/// A built shape's `(ops, fills, points)`: every stroke's points and every fill contour's.
fn counts(sh: &rune::Shape) -> (usize, usize, usize) {
    let (mut fills, mut points) = (0usize, 0usize);
    for op in &sh.ops {
        match op {
            Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
                fills += 1;
                points += contours.iter().map(Vec::len).sum::<usize>();
            }
            Op::Stroke { points: pts, .. } => points += pts.len(),
            _ => {}
        }
    }
    (sh.ops.len(), fills, points)
}

#[test]
fn drawing_5000_skeletons_stays_within_its_op_budget() {
    let mut one = rune::Shape::new();
    draw(&mut one, 1);
    let (ops, fills, points) = counts(&one);
    // The generator's own per-unit budgets (`MAX_OPS`, `MAX_LAYERS`): a skeleton's cage and ink
    // are already counted in them, so a brush over is a generator bug, not a budget question.
    assert!(ops <= MAX_OPS, "a skeleton draws {ops} ops, over {MAX_OPS}");
    assert!(
        fills <= MAX_LAYERS,
        "a skeleton draws {fills} fills, over {MAX_LAYERS}"
    );
    assert!(points > 0, "a skeleton drew no points");
    // 5000 of them are exactly 5000 of one: no per-unit state leaks and no layer is dropped
    // when the field is crowded.
    let mut all = rune::Shape::new();
    draw(&mut all, UNITS);
    assert_eq!(
        counts(&all),
        (ops * UNITS, fills * UNITS, points * UNITS),
        "5000 skeletons are not 5000 of one"
    );
}

#[test]
#[ignore = "wall clock: run alone, cargo test --lib skeleton_bench -- --ignored --nocapture"]
fn drawing_5000_skeletons_stays_cheap() {
    use std::time::Instant;
    let build = || -> f64 {
        let mut sh = rune::Shape::new();
        let t = Instant::now();
        draw(&mut sh, UNITS);
        t.elapsed().as_secs_f64() * 1000.0
    };
    let _ = build();
    let ms = (0..3).map(|_| build()).fold(f64::MAX, f64::min);
    println!("5000 risen Roman skeletons: {ms:.1} ms");
    // A shared CI runner is several times slower; the local run keeps the 60 Hz target.
    let budget = if std::env::var_os("CI").is_some() {
        100.0
    } else {
        16.7
    };
    assert!(
        ms < budget,
        "5000 skeletons took {ms:.1} ms, over {budget} ms"
    );
}
