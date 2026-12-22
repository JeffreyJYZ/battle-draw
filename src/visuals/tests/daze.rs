//! The daze stars drawn, and their precedence: `moodMarks` circles three five-point stars
//! above a dazed head *instead of* the sweat drop, while the anger mark stays a separate `if`.
//!
//! Bundle source `c3e6031.pretty.js:22213`: `a = u_time * 4.0 + k * 2.094`, `sdStar5(q -
//! vec2(cos(a) * 0.8, -2.74 + sin(a) * 0.25), 0.26, 0.45)`. Each test reads the built `Shape`
//! back, so it holds what was drawn rather than the formula that fed it.

use super::daze_fixture::*;
use crate::visuals::daze_star as ds;
use crate::visuals::*;

#[test]
fn a_dazed_face_circles_three_stars_on_the_bundles_orbit() {
    let at = |t| {
        of(
            &moved(Motion {
                time: t,
                daze: 0.3,
                ..Motion::REST
            }),
            ds::STAR_COLOR,
        )
    };
    // A ninth of a PI later the wobble is back at sin(PI) = 0, so the body is unturned at both
    // samples and only the orbit has moved; the orbit runs at 4 radians a second (`:22213`).
    let dt = std::f32::consts::PI / 9.0;
    let wobble = |t: f32| {
        Motion {
            time: t,
            daze: 0.3,
            ..Motion::REST
        }
        .daze_turn()
    };
    assert!(wobble(dt).abs() < 1e-6, "the sample is not unturned");
    let (a, b) = (at(0.0), at(dt));
    assert_eq!(a.len(), 3, "three stars, not {}", a.len());
    assert_eq!(b.len(), 3, "three stars, not {}", b.len());
    let step = 4.0 * dt;
    for k in 0..3 {
        let angle = k as f32 * 2.094;
        let want = [
            (angle + step).cos() * 0.8 * R - angle.cos() * 0.8 * R,
            (angle + step).sin() * 0.25 * R - angle.sin() * 0.25 * R,
        ];
        let (ca, cb) = (centre(&a[k]), centre(&b[k]));
        let got = [cb[0] - ca[0], cb[1] - ca[1]];
        assert!(
            (got[0] - want[0]).abs() < 1e-3 * R && (got[1] - want[1]).abs() < 1e-3 * R,
            "star {k} moved {got:?}, want {want:?}"
        );
    }
}

#[test]
fn daze_takes_precedence_over_sweat_and_keeps_anger() {
    let frightened = dazed(Motion {
        mood: 1.0,
        ..Motion::REST
    });
    assert_eq!(of(&frightened, ds::STAR_COLOR).len(), 3);
    assert!(!has(&frightened, SWEAT), "a dazed face still sweats");
    let angry = dazed(Motion {
        mood: -1.0,
        ..Motion::REST
    });
    assert_eq!(of(&angry, ds::STAR_COLOR).len(), 3, "daze starved anger");
    assert_eq!(
        of(&angry, ANGER).len(),
        4,
        "a dazed anger mark is not four strokes"
    );
}

#[test]
fn a_daze_at_the_threshold_draws_nothing_new() {
    // `if (daze > 0.2)`: exactly 0.2 is still the old face.
    assert_eq!(
        moved(Motion {
            daze: 0.2,
            ..Motion::REST
        }),
        moved(Motion::REST),
        "the 0.2 threshold already drew a daze"
    );
    assert_eq!(
        moved(Motion {
            daze: 0.0,
            ..Motion::REST
        }),
        moved(Motion::REST),
        "a zero daze changed the neutral draw"
    );
}
