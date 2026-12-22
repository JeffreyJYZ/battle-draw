//! The Mage's staff: the shape-21 weapon branch turns it about `HAND + (0.25, 0)` by
//! `-1.45 + 0.4 * raise - 0.3 * attack` with no held-weapon lean (`c3e6031.pretty.js:22213`).
//! The extracted geometry is that branch at rest, already turned `-1.45` about the same
//! pivot, so the live transform is the difference from rest: a single turn about it.

use super::layers_fixture::{draw_moved, fills, gradients};
use crate::types::{BrushId, Vec2};
use crate::visuals::frame::Part;
use crate::visuals::layer_rules::part_of;
use crate::visuals::*;

const MAGE: BrushId = BrushId(18);
/// `HAND + (0.25, 0)`: HAND is (0.55, -0.795).
const PIVOT: [f32; 2] = [0.8, -0.795];
const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn staff(tag: &str, m: &Motion) -> Part {
    let layer = layers_pose(MAGE, Pose::Rest)
        .iter()
        .find(|l| l.tag == tag)
        .unwrap_or_else(|| panic!("the Mage has no {tag} layer"));
    part_of(MAGE, layer, m)
}

fn turned(tag: &str, m: &Motion) -> ([f32; 2], f32) {
    staff(tag, m)
        .turn
        .unwrap_or_else(|| panic!("{tag} did not turn"))
}

#[test]
fn the_mage_staff_turns_about_hand_plus_a_quarter_by_the_attack() {
    let m = Motion {
        attack: 0.5,
        ..Motion::REST
    };
    for tag in ["staff", "staff.orb"] {
        let (p, a) = turned(tag, &m);
        assert!(
            close(p[0], PIVOT[0]) && close(p[1], PIVOT[1]),
            "{tag}: pivot {p:?}, want {PIVOT:?}"
        );
        // -0.3 * pose.y, the branch's only term at raise 0.
        assert!(close(a, -0.15), "{tag}: angle {a}, want -0.15");
    }
}

#[test]
fn the_mage_staff_raise_adds_four_tenths_and_the_attack_takes_three() {
    let m = Motion {
        raise: 0.75,
        attack: 0.5,
        ..Motion::REST
    };
    let (p, a) = turned("staff", &m);
    // 0.4 * 0.75 - 0.3 * 0.5.
    assert!(close(a, 0.15), "angle {a}, want 0.15");
    assert!(close(p[0], PIVOT[0]) && close(p[1], PIVOT[1]));
    // The raise alone leans it forward, the attack alone kicks it back.
    let up = turned(
        "staff",
        &Motion {
            raise: 1.0,
            ..Motion::REST
        },
    )
    .1;
    let hit = turned(
        "staff",
        &Motion {
            attack: 1.0,
            ..Motion::REST
        },
    )
    .1;
    assert!(close(up, 0.4), "raise-only {up}");
    assert!(close(hit, -0.3), "attack-only {hit}");
}

#[test]
fn the_mage_staff_does_not_take_the_held_weapon_lean() {
    let m = Motion {
        sway: 1.0,
        walk_phase: 1.0,
        stride: 1.0,
        ..Motion::REST
    };
    let (_, a) = turned("staff", &m);
    assert!(
        close(a, 0.0),
        "lean {a}, want 0: the branch reads no held.x"
    );
}

#[test]
fn the_mage_staff_at_rest_is_the_identity_turn() {
    let (p, a) = turned("staff", &Motion::REST);
    assert!(close(a, 0.0), "rest angle {a}");
    assert!(
        close(p[0], PIVOT[0]) && close(p[1], PIVOT[1]),
        "rest pivot {p:?}"
    );
}

#[test]
fn the_raise_moves_no_other_weapon() {
    let cases = [
        (BrushId(0), "rifle"),
        (BrushId(3), "spear"),
        (BrushId(5), "bow"),
        (BrushId(6), "lance"),
        (BrushId(7), "katana.blade"),
    ];
    for (brush, tag) in cases {
        let base = Motion {
            attack: 0.4,
            aim: 0.2,
            ..Motion::REST
        };
        let raised = Motion { raise: 1.0, ..base };
        assert_eq!(
            layer_part(brush, tag, &base),
            layer_part(brush, tag, &raised),
            "{tag} moved with the Mage's raise"
        );
    }
}

#[test]
fn the_raise_turns_the_drawn_staff_and_leaves_the_body() {
    let rest = draw_moved(18, AT, 26.0, Step::Left, Motion::REST);
    let up = draw_moved(
        18,
        AT,
        26.0,
        Step::Left,
        Motion {
            raise: 0.5,
            ..Motion::REST
        },
    );
    assert_ne!(fills(&rest), fills(&up), "the raise moved no layer");
    // The body is the gradient fill; only the staff is a flat fill that turns.
    assert_eq!(gradients(&rest), gradients(&up), "the raise moved the body");
}
