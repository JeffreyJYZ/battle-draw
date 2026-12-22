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
    let (a, b) = (at(0.0), at(0.25));
    assert_eq!(a.len(), 3, "three stars, not {}", a.len());
    assert_eq!(b.len(), 3, "three stars, not {}", b.len());
    // A quarter second later each star has turned by 1 radian: the orbit centre moves
    // (cos(a + 1) - cos(a)) * 0.8 across and (sin(a + 1) - sin(a)) * 0.25 up.
    let want = [
        [-0.367758 * R, 0.210368 * R],
        [-0.399368 * R, -0.204662 * R],
        [0.766853 * R, -0.005846 * R],
    ];
    for (k, w) in want.iter().enumerate() {
        let (ca, cb) = (centre(&a[k]), centre(&b[k]));
        let got = [cb[0] - ca[0], cb[1] - ca[1]];
        assert!(
            (got[0] - w[0]).abs() < 1e-3 * R && (got[1] - w[1]).abs() < 1e-3 * R,
            "star {k} moved {got:?}, want {w:?}"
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
