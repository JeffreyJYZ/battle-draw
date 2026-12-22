//! The daze branches of `beanFace` drawn: the shut eye forced open, the spinning ring and dot
//! in place of the pupil, the mouth, and the row that carries the channel.
//!
//! Bundle source `c3e6031.pretty.js:22213`: `closed = daze > 0.2 ? 0.0 : ...`, `q =
//! rot((g - c) * vec2(1, rr / h), u_time * 6 + side)`, `m = vec2(ex + 0.05 * s, eyeY + 0.55 * s)`
//! and the mouth `sdEllipse(g - m, vec2(0.1, 0.13) * s)`. Each test reads the built `Shape` back.

use super::daze_fixture::*;
use crate::sim::snapshot::SnapMotion;
use crate::visuals::daze_face as df;
use crate::visuals::*;

#[test]
fn daze_overrides_a_closed_eye_open() {
    // `closed = daze > 0.2 ? 0.0 : ...`: the shut-eye segment gives way to the eye white.
    let shut = moved(Motion {
        duck: 1.0,
        ..Motion::REST
    });
    let open = dazed(Motion {
        duck: 1.0,
        ..Motion::REST
    });
    assert!(!has(&shut, IVORY), "the ducked eye was not shut");
    assert!(has(&open, IVORY), "daze did not force the eye open");
}

#[test]
fn daze_spins_a_ring_and_a_dot_in_place_of_the_pupil() {
    let ink = |sh: &rune::Shape| {
        contours(sh)
            .into_iter()
            .filter(|(c, l)| same((c.r, c.g, c.b), INK) && l.len() == 2)
            .map(|(_, l)| l.concat())
            .collect::<Vec<_>>()
    };
    let rest = draw_moved(0, AT, 26.0, Step::Left, Motion::REST);
    let dazed = draw_moved(
        0,
        AT,
        26.0,
        Step::Left,
        Motion {
            daze: 0.3,
            ..Motion::REST
        },
    );
    assert_eq!(ink(&rest).len(), 1, "the rest pupil is not one fill");
    let rings = ink(&dazed);
    assert_eq!(rings.len(), 2, "one ring per eye, not {}", rings.len());
    let rr = 0.21 + 0.09 * ink_weight(26.0 / 6.0);
    let want = [AT.x - 0.1 * R, AT.x + 0.66 * R];
    for (k, ring) in rings.iter().enumerate() {
        let (x0, _, x1, _) = bbox(ring);
        let c = 0.5 * (x0 + x1);
        assert!(
            (c - want[k]).abs() < 1e-2 * R,
            "ring {k} at {c}, want {}",
            want[k]
        );
        assert!(
            ((x1 - x0) - 2.0 * (rr * 0.5 + 0.05) * R).abs() < 1e-2 * R,
            "ring {k} is {} wide, want {}",
            x1 - x0,
            2.0 * (rr * 0.5 + 0.05) * R
        );
    }
    // The dot spins at rr*0.2 from the eye's centre, by the eye's own angle.
    let dots: Vec<[f32; 2]> = contours(&dazed)
        .into_iter()
        .filter(|(c, l)| same((c.r, c.g, c.b), INK) && l.len() == 1)
        .map(|(_, l)| centre(&l.concat()))
        .collect();
    for want in [
        [AT.x - 0.061812 * R, AT.y - 1.719474 * R],
        [AT.x + 0.698188 * R, AT.y - 1.600526 * R],
    ] {
        assert!(
            dots.iter()
                .any(|p| (p[0] - want[0]).abs() < 1e-2 * R && (p[1] - want[1]).abs() < 1e-2 * R),
            "no dot at {want:?}; dots {dots:?}"
        );
    }
}

#[test]
fn the_daze_mouth_is_the_bundles_ellipse() {
    // For the Soldier (ex 0.28, eyeY -1.66) the mouth centre is (0.33, -1.11) body radii,
    // an ellipse `vec2(0.1, 0.13) * s` across and up.
    let mouth = of(&dazed(Motion::REST), df::MOUTH_COLOR);
    assert_eq!(mouth.len(), 1, "one mouth, not {}", mouth.len());
    let (x0, y0, x1, y1) = bbox(&mouth[0]);
    assert!(
        ((x1 - x0) - 0.2 * R).abs() < 1e-3 * R,
        "mouth is {} across",
        x1 - x0
    );
    assert!(
        ((y1 - y0) - 0.26 * R).abs() < 1e-3 * R,
        "mouth is {} up",
        y1 - y0
    );
    let c = [0.5 * (x0 + x1), 0.5 * (y0 + y1)];
    assert!(
        (c[0] - (AT.x + 0.33 * R)).abs() < 1e-3 * R && (c[1] - (AT.y - 1.11 * R)).abs() < 1e-3 * R,
        "mouth at {c:?}"
    );
}

#[test]
fn the_motion_row_carries_daze() {
    let s = SnapMotion {
        daze: 0.4,
        ..SnapMotion::default()
    };
    let m = Motion::from_snap(&s, 0.0, 1.0, 0.0, (0.5, 0.5, 0.5));
    assert_eq!(m.daze, 0.4, "the daze channel was lost in the mapping");
    assert_eq!(Motion::REST.daze, 0.0, "rest is not a zero daze");
}
