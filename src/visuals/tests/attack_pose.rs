//! The attack and aim curves and the per-part transforms they resolve to.
//!
//! The expected numbers are evaluated by hand from the shader's own formulas
//! (`c3e6031.pretty.js:22213`), never by calling the function under test.

use super::layers_fixture::{draw_moved, fills, gradients};
use crate::types::{BrushId, Vec2};
use crate::visuals::frame::Part;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn angle(p: Part) -> f32 {
    p.turn.unwrap_or(([0.0; 2], 0.0)).1
}

#[test]
fn jab_is_the_shaders_curve() {
    // t = 1 - a; the first fifth eases out as 1 - (1 - s)^3, the rest is (1 - u)^2 cos(K u).
    assert!(close(jab(1.0), 0.0));
    assert!(close(jab(0.9), 0.875)); // s = 0.5
    assert!(close(jab(0.8), 1.0)); // u = 0
    assert!(close(jab(0.6), 0.215_259_4)); // 0.5625 * cos(1.178097)
    assert!(close(jab(0.4), -0.176_776_7)); // 0.25 * cos(2.356194)
    assert!(close(jab(0.2), -0.057_742_5)); // 0.0625 * cos(3.534292)
    assert!(close(jab(0.0), 0.0));
}

#[test]
fn recoil_is_the_shaders_curve() {
    // (1 - t)^2 cos(K t) with t = 1 - a.
    assert!(close(recoil(1.0), 1.0));
    assert!(close(recoil(0.8), 0.376_182_6)); // 0.64 * cos(0.942478)
    assert!(close(recoil(0.5), -0.176_776_7)); // 0.25 * cos(2.356194)
    assert!(close(recoil(0.0), 0.0));
}

#[test]
fn sword_swing_is_the_shaders_curve() {
    assert!(close(sword_swing(0.0), 0.0));
    assert!(close(sword_swing(0.06), 0.27)); // (0.5)^2 * 1.08
    assert!(close(sword_swing(0.12), 1.08));
    assert!(close(sword_swing(0.2), 1.026_398_6)); // 1.08 - 0.08 * 0.670018
    assert!(close(sword_swing(0.25), 1.0));
    assert!(close(sword_swing(0.675), 0.5)); // smoothstep at its midpoint
    assert!(close(sword_swing(1.0), 0.0));
}

#[test]
fn a_rifle_kicks_back_and_follows_the_aim() {
    let m = Motion {
        attack: 0.8,
        aim: 0.3,
        ..Motion::REST
    };
    let p = layer_part(BrushId(0), "rifle", &m).expect("no rifle transform");
    assert!(close(angle(p), 0.3 - 0.376_182_6 * 0.35));
    assert!(close(p.shift.0, 0.376_182_6 * 0.35));
    assert!(close(p.shift.1, 0.0));
}

#[test]
fn a_spear_thrusts_and_turns_by_point_seven_of_the_aim() {
    let m = Motion {
        attack: 0.8,
        aim: 0.3,
        ..Motion::REST
    };
    for tag in ["spear", "spear.head"] {
        let p = layer_part(BrushId(3), tag, &m).expect("no spear transform");
        assert!(close(angle(p), 0.21), "{tag}");
        assert!(close(p.shift.0, -0.4), "{tag}");
    }
}

#[test]
fn a_bow_turns_with_the_aim() {
    let m = Motion {
        aim: 0.3,
        ..Motion::REST
    };
    let p = layer_part(BrushId(5), "bow", &m).expect("no bow transform");
    assert!(close(angle(p), 0.3));
}

#[test]
fn a_katana_cuts_and_turns_by_point_four() {
    let m = Motion {
        attack: 0.8,
        aim: 0.3,
        ..Motion::REST
    };
    let p = layer_part(BrushId(7), "katana.blade", &m).expect("no katana transform");
    // cut = -0.95 + 2.15 * swordSwing(0.2) = 1.256757.
    assert!(close(angle(p), 0.12 + 1.256_757));
    let pivot = p.turn.expect("no pivot").0;
    assert!(close(pivot[0], HAND[0] - 0.05));
    assert!(close(pivot[1], HAND[1] - 0.05));
}

#[test]
fn a_lance_lunges_by_half_the_jab() {
    let m = Motion {
        attack: 0.8,
        ..Motion::REST
    };
    let p = layer_part(BrushId(6), "lance", &m).expect("no lance transform");
    assert!(close(p.shift.0, -0.5));
}

#[test]
fn a_zombie_arm_reaches_and_turns() {
    let m = Motion {
        attack: 0.8,
        aim: 0.3,
        ..Motion::REST
    };
    let p = layer_part(BrushId(16), "arm.near", &m).expect("no zombie arm transform");
    assert!(close(angle(p), 0.15));
    let (pivot, k) = p.scale.expect("no reach scale");
    assert!(close(pivot[0], -0.3));
    assert!(close(k[0], 1.7 / 1.35));
    assert!(close(k[1], 1.0));
}

#[test]
fn an_unsupported_tag_and_a_resting_unit_are_the_identity() {
    assert!(layer_part(BrushId(0), "body", &Motion::REST).is_none());
    let p = layer_part(BrushId(0), "rifle", &Motion::REST).expect("no rifle transform");
    assert!(close(angle(p), 0.0));
    assert!(close(p.shift.0, 0.0));
}

#[test]
fn the_attack_moves_the_weapon_and_leaves_the_body() {
    let rest = draw_moved(0, AT, 26.0, Step::Left, Motion::REST);
    let hit = draw_moved(
        0,
        AT,
        26.0,
        Step::Left,
        Motion {
            attack: 0.8,
            ..Motion::REST
        },
    );
    assert!(fills(&rest) != fills(&hit), "the attack moved no layer");
    // The body is the gradient fill; only the weapon is a flat fill that turns.
    assert_eq!(
        gradients(&rest),
        gradients(&hit),
        "the attack moved the body"
    );
    // The aim alone reaches the rifle too.
    let aimed = draw_moved(
        0,
        AT,
        26.0,
        Step::Left,
        Motion {
            aim: 0.3,
            ..Motion::REST
        },
    );
    assert!(fills(&rest) != fills(&aimed), "the aim moved no weapon");
}
