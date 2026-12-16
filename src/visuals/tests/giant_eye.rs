//! The Giant's eye dart uses two hash multipliers (`c3:22213`, shader lines 2714-2721):
//! `43758.5` for X and `24634.6` for Y. The X sequence alone used to be applied to both axes.

use super::super::{
    EYE_DART_RATE, EYE_DART_SNAP, EYE_DART_X, EYE_DART_Y, HASH_X, HASH_Y, eye_dart,
};

/// Fail-on-old proof for the pupil sign (2026-12-16, `docs/reports/2026-12-16-chip-eye-dart.md`).
/// The bundle paints the Giant pupil at `eye centre + look * GIANT_HEAD` (shader 25137-25154),
/// and the palette chip draws that same live eye at seed 0 / time 0. Read the drawn centre from the
/// authored geometry plus the part transform, so a mirrored sign or a mirrored authored pupil
/// leaves the chip pupil above the disc centre instead of below it.
#[test]
fn chip_rest_pupil_sits_where_the_bundle_draws_it() {
    use super::super::{EYE_DISC_AT, GIANT_HEAD, PUPIL_AT, REST_LOOK, pupil_part};
    use crate::visuals::Motion;
    let dy = eye_dart(0.0, 0.0).1;
    let look_y = REST_LOOK.1 + dy; // 0.059176 at seed 0, time 0
    let authored_y = PUPIL_AT[1] - EYE_DISC_AT[1];
    let drawn_y = authored_y + pupil_part(&Motion::REST).shift.1;
    assert!(
        (drawn_y - look_y * GIANT_HEAD).abs() < 1e-4,
        "chip pupil {drawn_y} body radii, bundle {}",
        look_y * GIANT_HEAD
    );
    assert!(
        drawn_y > 0.0,
        "chip pupil must sit below the disc centre, not at the top edge"
    );
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Recompute one axis of `eyeDart` straight from the bundle's two hash constants. `y` selects the
/// multiplier, so the same helper can prove X still uses `43758.5` while Y uses `24634.6`.
fn bundle_axis(seed: f32, time: f32, y: bool) -> f32 {
    let t = time * EYE_DART_RATE + 0.45 * (time * 0.37 + seed * 6.0).sin() + seed * 10.0;
    let k = t.floor();
    let mv = smoothstep(0.0, EYE_DART_SNAP, fract(t));
    let m = if y { HASH_Y } else { HASH_X };
    let freq = if y { 39.346 } else { 12.9898 };
    let phase = if y { 11.1 } else { 78.2 };
    let from = fract(((k - 1.0) * freq + seed * phase).sin() * m);
    let to = fract((k * freq + seed * phase).sin() * m);
    (from + (to - from) * mv - 0.5) * if y { EYE_DART_Y } else { EYE_DART_X }
}

const SAMPLES: [(f32, f32); 6] = [
    (0.0, 0.0),
    (0.37, 0.2),
    (1.3, 0.8),
    (2.6, 1.7),
    (4.2, 3.3),
    (7.9, 8.1),
];

#[test]
fn the_y_dart_follows_its_own_hash_sequence() {
    for (seed, time) in SAMPLES {
        let got = eye_dart(seed, time).1;
        let want = bundle_axis(seed, time, true);
        assert!(
            (got - want).abs() < 1e-5,
            "seed {seed} time {time}: Y dart {got} != bundle {want}"
        );
    }
}

#[test]
fn the_x_dart_still_uses_its_own_hash_sequence() {
    for (seed, time) in SAMPLES {
        let got = eye_dart(seed, time).0;
        let want = bundle_axis(seed, time, false);
        assert!(
            (got - want).abs() < 1e-5,
            "seed {seed} time {time}: X dart {got} != bundle {want}"
        );
    }
}

#[test]
fn the_two_sequences_are_distinct_at_a_seeded_beat() {
    // On the old single-hash code these agreed; a sample where they differ by a visible amount
    // makes the fail-on-old proof real rather than a restatement of the constant.
    let (seed, time) = SAMPLES[3];
    let y = bundle_axis(seed, time, true);
    let x_multiplier_as_y = {
        let t = time * EYE_DART_RATE + 0.45 * (time * 0.37 + seed * 6.0).sin() + seed * 10.0;
        let k = t.floor();
        let mv = smoothstep(0.0, EYE_DART_SNAP, fract(t));
        let from = fract(((k - 1.0) * 39.346 + seed * 11.1).sin() * HASH_X);
        let to = fract((k * 39.346 + seed * 11.1).sin() * HASH_X);
        (from + (to - from) * mv - 0.5) * EYE_DART_Y
    };
    assert!(
        (y - x_multiplier_as_y).abs() > 0.01,
        "the X and Y hashes agree here, so the Y test would pass on the old code"
    );
}
