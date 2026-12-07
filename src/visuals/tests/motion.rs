//! The sway and face channels, drawn: a weapon lagging and coming back to rest, a stride phase
//! bending it, a charging boar's red eye, a giant's darting pupil and its eating maw.
//!
//! Every channel here is the bundle's own (`c3e6031.pretty.js:22213`); each test reads the built
//! `Shape` back, so it holds what was drawn rather than the formula that fed it.

use super::layers_fixture::{draw_moved, fills, gradients, same};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn moved(brush: u32, m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
}

/// Whether any fill is drawn in `c`.
fn has(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| same((x.r, x.g, x.b), c))
}

#[test]
fn sway_bends_a_weapon_and_returns_to_rest() {
    let rest = moved(0, Motion::REST);
    let bent = moved(
        0,
        Motion {
            sway: 0.5,
            ..Motion::REST
        },
    );
    assert_eq!(rest.len(), bent.len(), "the sway changed the part count");
    assert!(
        rest.iter().zip(&bent).any(|(a, b)| a.1 != b.1),
        "the sway moved no part"
    );
    // The body does not move: the turn is the held weapon's, not the unit's.
    assert_eq!(
        gradients(&draw_moved(0, AT, 26.0, Step::Left, Motion::REST)),
        gradients(&draw_moved(
            0,
            AT,
            26.0,
            Step::Left,
            Motion {
                sway: 0.5,
                ..Motion::REST
            }
        )),
        "the sway moved the body"
    );
    // Back to rest: a zero spring draws exactly what no motion draws, so the bend is no offset.
    assert_eq!(
        moved(0, Motion::default()),
        moved(0, Motion::REST),
        "rest is not the untouched draw"
    );
}

#[test]
fn the_stride_phase_bends_the_weapon_and_stops_when_the_stride_does() {
    let at = |phase: f32, stride: f32| {
        moved(
            0,
            Motion {
                walk_phase: phase,
                stride,
                ..Motion::REST
            },
        )
    };
    let a = at(0.4, 1.0);
    let b = at(2.2, 1.0);
    assert!(
        a.iter().zip(&b).any(|(x, y)| x.1 != y.1),
        "two stride phases drew the same geometry"
    );
    // `min(walk.y, 1)`: with the gait stopped the bob is off, so the phase alone changes nothing.
    assert_eq!(at(0.4, 0.0), at(2.2, 0.0), "the bob ran without a stride");
}

#[test]
fn a_charging_boars_eye_is_the_angry_colour() {
    let calm = moved(BRUSH_BOAR, Motion::REST);
    let angry = moved(
        BRUSH_BOAR,
        Motion {
            angry: 1.0,
            ..Motion::REST
        },
    );
    assert!(!has(&calm, ANGRY_EYE), "a calm boar's eye is already red");
    assert!(has(&angry, ANGRY_EYE), "a charging boar's eye is not red");
    // Below the shader's 0.5 weight it stays ink.
    let half = moved(
        BRUSH_BOAR,
        Motion {
            angry: 0.4,
            ..Motion::REST
        },
    );
    assert!(
        !has(&half, ANGRY_EYE),
        "a boar reddened under the threshold"
    );
}

/// The giant's pupil fill: the only ink-coloured fill its layers draw.
fn pupil(brush: u32, m: Motion) -> Vec<[f32; 2]> {
    moved(brush, m)
        .into_iter()
        .find(|(c, _)| same((c.r, c.g, c.b), INK))
        .map(|(_, p)| p)
        .expect("no pupil")
}

#[test]
fn a_giants_pupil_moves_between_two_times() {
    // 0.9 beats a second, so 1.4 s apart is a different beat, not the same held look.
    let a = pupil(
        BRUSH_GIANT,
        Motion {
            time: 0.0,
            dart_seed: 0.3,
            ..Motion::REST
        },
    );
    let b = pupil(
        BRUSH_GIANT,
        Motion {
            time: 1.4,
            dart_seed: 0.3,
            ..Motion::REST
        },
    );
    assert_eq!(a.len(), b.len(), "the pupil changed shape, not place");
    assert!(
        a.iter()
            .zip(&b)
            .any(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]) > 0.1),
        "the pupil did not dart between the two times"
    );
}

#[test]
fn the_eating_face_appears_only_while_eating() {
    let plain = moved(BRUSH_GIANT, Motion::REST);
    let fed = moved(
        BRUSH_GIANT,
        Motion {
            eating: 0.5,
            ..Motion::REST
        },
    );
    assert!(!has(&plain, MAW), "a giant that is not eating has a maw");
    assert!(has(&fed, MAW), "an eating giant draws no maw");
    assert!(has(&fed, TEETH), "the maw is drawn with no teeth");
}

#[test]
fn a_false_naked_flag_leaves_the_boars_tone_unchanged() {
    // `if (naked) base = mix(NAKED_SKIN, base, undead ? 0.45 : 0.0)`: a false flag is the identity.
    let plain = moved(BRUSH_BOAR, Motion::REST);
    let off = moved(
        BRUSH_BOAR,
        Motion {
            naked: false,
            ..Motion::REST
        },
    );
    assert_eq!(plain, off, "a false naked flag changed the boar");
    let on = moved(
        BRUSH_BOAR,
        Motion {
            naked: true,
            ..Motion::REST
        },
    );
    assert_ne!(plain, on, "a naked boar drew as a furred one");
    assert!(has(&on, NAKED_SKIN), "a naked boar drew no skin");
    // Risen, it keeps 45% of its own colour, the fixture's 0.5 grey.
    let tone = |c: f32| c * 0.55 + 0.5 * 0.45;
    let risen = moved(
        BRUSH_BOAR,
        Motion {
            naked: true,
            undead: true,
            ..Motion::REST
        },
    );
    let want = (tone(NAKED_SKIN.0), tone(NAKED_SKIN.1), tone(NAKED_SKIN.2));
    assert!(has(&risen, want), "a risen naked boar is not {want:?}");
}
