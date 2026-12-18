use super::layers_fixture::{draw_moved, fills};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

#[test]
fn duck_changes_a_melee_unit_draw() {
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
}
