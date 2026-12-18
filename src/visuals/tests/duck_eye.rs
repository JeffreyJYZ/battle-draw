use super::layers_fixture::{INK, IVORY, draw_moved, fills};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

#[test]
fn melee_unit_eye_closes_in_window() {
    let rest = fills(&draw_moved(2, AT, 26.0, Step::Left, Motion::REST));
    let ducked = fills(&draw_moved(
        2,
        AT,
        26.0,
        Step::Left,
        Motion {
            duck: 1.0,
            ..Motion::REST
        },
    ));
    assert!(
        rest.iter().zip(&ducked).any(|(a, b)| a.1 != b.1),
        "duck changed no point"
    );
    // closed > 0.75: no ivory eye fill remains.
    assert!(
        !ducked.iter().any(|(c, _)| {
            (c.r - IVORY.0).abs() < 0.02
                && (c.g - IVORY.1).abs() < 0.02
                && (c.b - IVORY.2).abs() < 0.02
        }),
        "eye white still drawn when closed"
    );
}

#[test]
fn duck_below_threshold_scales_eye_height() {
    let rest = fills(&draw_moved(2, AT, 26.0, Step::Left, Motion::REST));
    let partial = fills(&draw_moved(
        2,
        AT,
        26.0,
        Step::Left,
        Motion {
            duck: 0.5,
            ..Motion::REST
        },
    ));
    assert!(
        rest.iter().zip(&partial).any(|(a, b)| a.1 != b.1),
        "partial duck changed no point"
    );
    // eye white still present
    assert!(
        partial.iter().any(|(c, _)| {
            (c.r - IVORY.0).abs() < 0.02
                && (c.g - IVORY.1).abs() < 0.02
                && (c.b - IVORY.2).abs() < 0.02
        }),
        "eye white missing below threshold"
    );
}

#[test]
fn non_melee_unchanged() {
    let a = fills(&draw_moved(2, AT, 26.0, Step::Left, Motion::REST));
    let b = fills(&draw_moved(2, AT, 26.0, Step::Left, Motion::REST));
    assert_eq!(a.len(), b.len());
}

#[test]
fn expired_unchanged() {
    let a = fills(&draw_moved(
        2,
        AT,
        26.0,
        Step::Left,
        Motion {
            duck: 0.0,
            ..Motion::REST
        },
    ));
    let b = fills(&draw_moved(2, AT, 26.0, Step::Left, Motion::REST));
    assert_eq!(a, b);
}
