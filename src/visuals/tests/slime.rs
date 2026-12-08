//! The Slime's leap and its jelly, drawn: the body leaves the ground by the published lift,
//! and a landing wobble squashes it before it settles back to rest.
//!
//! `c3e6031.pretty.js:24300-24305` is the arc and `:22213` the jelly (`SLIME_WOBBLE`). These
//! tests read the built `Shape` back, so they hold what was drawn rather than the channels.

use super::layers_fixture::{bbox, draw_moved, fills};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
const QUAD: f32 = 26.0;
const SLIME: u32 = 17;

/// The drawn bounding box of a Slime in one motion state.
fn box_of(m: Motion) -> (f32, f32, f32, f32) {
    let pts: Vec<[f32; 2]> = fills(&draw_moved(SLIME, AT, QUAD, Step::Left, m))
        .into_iter()
        .flat_map(|(_, p)| p)
        .collect();
    bbox(&pts)
}

#[test]
fn a_slime_at_peak_lift_draws_higher_than_at_rest() {
    let r = QUAD / 6.0;
    let rest = box_of(Motion::REST);
    let peak = box_of(Motion {
        hop_lift: 0.9 * r,
        ..Motion::REST
    });
    // The whole body is drawn by the arc height, so even its lowest ink is that much higher.
    assert!(
        (rest.3 - peak.3 - 0.9 * r).abs() < 1e-3,
        "lift moved the bottom by {}, not {}",
        rest.3 - peak.3,
        0.9 * r
    );
    assert!(peak.1 < rest.1, "the peak is not above the rest");
}

#[test]
fn a_landing_wobble_squashes_the_slime_and_settles_back_to_rest() {
    let rest = box_of(Motion::REST);
    let landed = box_of(Motion {
        sway: 0.9,
        ..Motion::REST
    });
    // The jelly stretches its body up and shears its top over: `g.y / (1 - 0.5*|wob|)`.
    assert!(landed.1 < rest.1, "the landing did not stretch the slime");
    assert!(
        (landed.2 - rest.2).abs() > 0.1,
        "the landing did not shear the slime"
    );
    // The spring decays to nothing: at rest the draw is exactly the plain one again.
    assert_eq!(box_of(Motion::REST), rest);
}

#[test]
fn a_moving_slime_bounces_between_two_phases() {
    let rest = box_of(Motion::REST);
    let width = |b: (f32, f32, f32, f32)| b.2 - b.0;
    // `lt = 0.5 - 0.5 cos(2*phase)` (`:23971`): no pulse at phase 0, full at pi/2. The coil
    // (`0.07`, `:23984`) rides on both, so even the low phase is wider than the rest body.
    let low = box_of(Motion {
        walk_phase: 0.0,
        stride: 1.0,
        ..Motion::REST
    });
    let high = box_of(Motion {
        walk_phase: std::f32::consts::FRAC_PI_2,
        stride: 1.0,
        ..Motion::REST
    });
    assert!(width(low) > width(rest), "a moving slime did not swell");
    assert!(
        width(high) > width(low),
        "the stride did not pulse between its two phases"
    );
    // With no stride the pulse and the coil are both off: every phase is the plain draw.
    for phase in [0.0, std::f32::consts::FRAC_PI_2, 3.0] {
        assert_eq!(
            box_of(Motion {
                walk_phase: phase,
                ..Motion::REST
            }),
            rest
        );
    }
}

#[test]
fn a_slime_about_to_leap_coils_before_takeoff() {
    let rest = box_of(Motion::REST);
    let width = |b: (f32, f32, f32, f32)| b.2 - b.0;
    // The published `gt` at the takeoff deadline is the full pre-leap coil `1 + 0.12`
    // (`:24107`): wider and flatter than the grounded body, still at zero stride.
    let coiled = box_of(Motion {
        squash: 1.12,
        ..Motion::REST
    });
    assert!(
        width(coiled) > width(rest),
        "the pre-leap coil did not widen it"
    );
    assert!(
        coiled.3 - coiled.1 < rest.3 - rest.1,
        "the coil did not flatten it"
    );
}

#[test]
#[ignore = "wall clock: run alone, cargo test --lib moving_slime_bench -- --ignored --nocapture"]
fn drawing_5000_moving_slimes_stays_cheap() {
    use std::time::Instant;
    let build = || -> f64 {
        let mut sh = rune::Shape::new();
        let t = Instant::now();
        for i in 0..5000u32 {
            let m = Motion {
                walk_phase: i as f32 * 0.37,
                stride: 1.0,
                ..Motion::REST
            };
            let _ = fills(&draw_moved(
                SLIME,
                Vec2 {
                    x: (i % 100) as f32 * 12.0,
                    y: (i / 100) as f32 * 12.0,
                },
                QUAD,
                Step::Left,
                m,
            ));
        }
        t.elapsed().as_secs_f64() * 1000.0
    };
    let _ = build();
    let mut ms = f64::MAX;
    for _ in 0..3 {
        ms = ms.min(build());
    }
    println!("5000 moving slimes with gait bounce and coil: {ms:.1} ms");
    let budget = if std::env::var_os("CI").is_some() {
        100.0
    } else {
        16.7
    };
    assert!(
        ms < budget,
        "5000 moving slimes took {ms:.1} ms, over {budget} ms"
    );
}

#[test]
fn a_hop_squash_widens_the_slime_in_the_air_and_on_landing() {
    let rest = box_of(Motion::REST);
    let width = |b: (f32, f32, f32, f32)| b.2 - b.0;
    let height = |b: (f32, f32, f32, f32)| b.3 - b.1;
    // In the air the bundle narrows and stretches it (`1 - 0.12 sin`), on landing it flattens
    // (`1 + 0.22`): x times the factor, y over it (`:26205-26227`).
    let air = box_of(Motion {
        squash: 0.88,
        ..Motion::REST
    });
    assert!(
        width(air) < width(rest),
        "the airborne squash did not narrow it"
    );
    assert!(
        height(air) > height(rest),
        "the airborne squash did not stretch it"
    );
    let land = box_of(Motion {
        squash: 1.22,
        ..Motion::REST
    });
    assert!(width(land) > width(rest), "the landing did not widen it");
    assert!(
        height(land) < height(rest),
        "the landing did not flatten it"
    );
    // A factor of one is exactly the plain draw: the pulse settles back to rest.
    assert_eq!(
        box_of(Motion {
            squash: 1.0,
            ..Motion::REST
        }),
        rest
    );
}
