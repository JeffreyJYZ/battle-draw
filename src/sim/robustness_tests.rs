//! Robustness hunts over raw drawing input: degenerate strokes, saturated
//! terrain, extreme populations, determinism and termination, all seeded.
//!
//! No window and no runtime: a [`Drawing`] goes straight into a [`Battle`] and
//! the tick loop is stepped. Every case is deterministic, so the seed in a
//! panic message replays it exactly; the generator and the invariants live in
//! [`harness`].

#[path = "robustness_harness.rs"]
mod harness;

#[path = "robustness_bench.rs"]
mod bench;

use self::harness::{DT, TERRAIN_BRUSHES, W, digest, drawing, run};
use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::types::{Drawing, Stroke, Vec2};
use harness::Rush;

#[test]
fn random_drawings_stay_finite() {
    let mut r = Rush(0x5eed_0001);
    for case in 0..5u64 {
        let left = drawing(&mut r, 80, 150.0, 12);
        let right = drawing(&mut r, 80, 150.0, 12);
        let mut b = Battle::new_normal(&left, &right, 0x1000 + case);
        run(&mut b, 80, &format!("random drawing {case}"));
    }
}

#[test]
fn four_thousand_strokes() {
    let mut r = Rush(0x4000);
    let left = drawing(&mut r, 2000, 5.0, 25);
    let right = drawing(&mut r, 2000, 5.0, 25);
    let mut b = Battle::new_normal(&left, &right, 7);
    run(&mut b, 3, "4000 strokes");
}

fn army(brush: u32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: -52_000.0, y }, Vec2 { x: 53_600.0, y }],
            width: 12.0,
            brush,
        }],
    }
}

#[test]
fn extreme_populations() {
    let soldier = index_of("Soldier") as u32;
    let empty = Drawing::default();
    let one = army(soldier, 360.0);
    // 0 vs 5000: the extracted win watch needs both sides fielded, so this can
    // never end; it must still step cleanly for a bounded stretch.
    let mut b = Battle::new_normal(&empty, &one, 11);
    // Bundle carry count (`J.paint:8810-8815`): radius 12 clamped area over
    // the soldier cell, floor = 6561 for this 105600px stroke, not the old
    // spacing walk's 5000 slots.
    assert_eq!(b.world.units.len(), 6561);
    run(&mut b, 80, "0 vs 6561");
    eprintln!(
        "extreme 0 vs 6561: {} ticks, {} bodies",
        b.world.tick,
        b.world.units.len()
    );
    assert!(!b.done, "a side that never fielded must not lose");
    // 6561 vs 6561.
    let mut b = Battle::new_normal(&one, &army(soldier, 400.0), 12);
    assert_eq!(b.world.units.len(), 13_122);
    run(&mut b, 4, "5000 vs 5000");
    eprintln!(
        "extreme 6561 vs 6561: {} ticks, {} bodies",
        b.world.tick,
        b.world.units.len()
    );
}

#[test]
fn saturated_terrain() {
    let soldier = index_of("Soldier") as u32;
    let army = Drawing {
        strokes: vec![Stroke {
            points: vec![
                Vec2 { x: 200.0, y: 360.0 },
                Vec2 {
                    x: 1080.0,
                    y: 360.0,
                },
            ],
            width: 8.0,
            brush: soldier,
        }],
    };
    for brush in TERRAIN_BRUSHES {
        let strokes = (0..4)
            .map(|k| Stroke {
                points: vec![
                    Vec2 {
                        x: 0.0,
                        y: 90.0 + k as f32 * 180.0,
                    },
                    Vec2 {
                        x: W,
                        y: 90.0 + k as f32 * 180.0,
                    },
                ],
                width: 120.0,
                brush,
            })
            .collect();
        let field = Drawing { strokes };
        let mut b = Battle::new_normal(&field, &army, 21);
        run(&mut b, 80, &format!("saturated terrain brush {brush}"));
    }
}

#[test]
fn deterministic_replay() {
    let mut r = Rush(0xdead_0007);
    let left = drawing(&mut r, 50, 150.0, 10);
    let right = drawing(&mut r, 50, 150.0, 10);
    let mut a = Battle::new_normal(&left, &right, 77);
    let mut b = Battle::new_normal(&left, &right, 77);
    run(&mut a, 200, "determinism a");
    run(&mut b, 200, "determinism b");
    assert_eq!(digest(&a), digest(&b), "same seed and drawing diverged");
}

#[test]
fn non_finite_strokes() {
    let soldier = index_of("Soldier") as u32;
    let inf = f32::INFINITY;
    let p = Vec2 { x: 100.0, y: 360.0 };
    let cases = [
        // A dot that is not finite would stamp one NaN body.
        vec![Vec2 {
            x: f32::NAN,
            y: 0.0,
        }],
        // Squared length overflows to infinity: walking it never returns.
        vec![Vec2 { x: inf, y: 0.0 }, p],
        // Same class on the other axis.
        vec![
            p,
            Vec2 {
                x: 0.0,
                y: f32::NEG_INFINITY,
            },
        ],
        // A width that is not finite makes an unbounded terrain footprint.
        vec![p, p],
    ];
    for (k, points) in cases.into_iter().enumerate() {
        let width = if k == 3 { inf } else { 28.0 };
        let brush = if k == 3 { 23 } else { soldier };
        let d = Drawing {
            strokes: vec![Stroke {
                points,
                width,
                brush,
            }],
        };
        let mut b = Battle::new_normal(&d, &d, 5);
        run(&mut b, 10, &format!("non-finite case {k}"));
    }
}

#[test]
fn battles_terminate() {
    for seed in 0..3u64 {
        let mut r = Rush(0x7e12 + seed);
        let left = drawing(&mut r, 12, 120.0, 0);
        let right = drawing(&mut r, 12, 120.0, 0);
        // 2026-12-16: `watchRound` is team-only (`c3e6031.pretty.js:10446`),
        // so a normal round can no longer be used as a termination fixture.
        let mut b = Battle::new_team(&left, &right, seed);
        b.started = true;
        let units = b.world.units.len();
        let mut t = 0;
        // 100 s at 60 Hz: the working assumption that a battle is over. This
        // is deliberately not a tolerance for a slow round. Before `src/sim`
        // moved onto `fmath`, the same run took 2405/3361/2164 ticks here and
        // seed 2 never ended on Linux at 12000: the trajectory diverged on the
        // platform's libm. That class is closed by the golden digest in
        // `determinism_tests`, which pins one trajectory across machines; these
        // three seeds are the broad smoke test over it. A round that needs more
        // than 100 s is telling us something is stuck, and the fix belongs in
        // the mechanism, never in this bound.
        while !b.done && t < 6_000 {
            b.tick(DT);
            t += 1;
        }
        println!("termination seed {seed}: {units} units, {t} ticks");
        assert!(
            b.done,
            "seed {seed} never reached a result in {t} ticks, {} units",
            b.world.units.len()
        );
        harness::check(&b, &format!("termination seed {seed}"));
    }
}
