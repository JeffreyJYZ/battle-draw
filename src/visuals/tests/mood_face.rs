//! The `beanFace` eye and pupil sizes, resolved and drawn. The formulas are the shader's
//! (`c3e6031.pretty.js:22213`); each assertion reads the `Part` or the built `Shape` back.

use super::layers_fixture::{draw_moved, fills};
use crate::types::{BrushId, Vec2};
use crate::visuals::mood_marks as mm;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

#[test]
fn the_eye_and_pupil_take_the_bundle_sizes() {
    let layers = layers_pose(BrushId(0), Pose::Rest);
    let find = |t| layers.iter().find(|l| l.tag == t).expect(t);
    let pupil = find("pupil");
    let (_, r0) = mm::disc(pupil).expect("pupil geometry");
    assert_eq!(
        mm::face_part(BrushId(0), pupil, &Motion::REST),
        None,
        "the rest face moved"
    );
    let aim = mm::face_part(
        BrushId(0),
        pupil,
        &Motion {
            aim: 0.5,
            ..Motion::REST
        },
    )
    .expect("no aim transform");
    assert!(
        (aim.shift.1 - 0.5f32.sin() * 0.7 * r0).abs() < 1e-6,
        "{aim:?}"
    );
    assert_eq!(aim.shift.0, 0.0, "a level gaze shifted across");
    let scared = mm::face_part(
        BrushId(0),
        pupil,
        &Motion {
            mood: 1.0,
            ..Motion::REST
        },
    )
    .expect("no fright transform");
    assert!((scared.shift.0 - 0.175 * r0).abs() < 1e-6, "{scared:?}");
    let (_, k) = scared.scale.expect("no pupil scale");
    assert!(
        (k[0] - 0.55).abs() < 1e-6 && (k[1] - 0.55).abs() < 1e-6,
        "frightened pupil {k:?}"
    );
    let angry = mm::face_part(
        BrushId(0),
        pupil,
        &Motion {
            mood: -1.0,
            ..Motion::REST
        },
    )
    .expect("no anger transform");
    let (_, k) = angry.scale.expect("no pupil scale");
    assert!((k[1] - 0.96).abs() < 1e-6, "angry pupil {k:?}");
    let eye = find("eye");
    let k = |mood| {
        mm::face_part(
            BrushId(0),
            eye,
            &Motion {
                mood,
                ..Motion::REST
            },
        )
        .expect("no eye transform")
        .scale
        .expect("no eye scale")
        .1
    };
    assert_eq!(k(1.0), [1.25, 1.25], "a frightened eye is not 25% bigger");
    assert!(
        (k(-1.0)[1] - 0.6).abs() < 1e-6,
        "an angry eye is not 40% shut"
    );
}

#[test]
fn the_face_transform_reaches_the_draw() {
    // 0.5 is under both mark thresholds, so only the eye and pupil change.
    let moved = |m| fills(&draw_moved(0, AT, 26.0, Step::Left, m));
    let calm = moved(Motion::REST);
    let scared = moved(Motion {
        mood: 0.5,
        ..Motion::REST
    });
    assert_eq!(calm.len(), scared.len(), "the face change added a part");
    assert!(
        calm.iter().zip(&scared).any(|(a, b)| a.1 != b.1),
        "no face part moved"
    );
}
