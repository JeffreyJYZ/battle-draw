//! The remaining `beanFace`/`moodMarks` gaps, drawn: the per-call `squint` and the per-beast `at`
//! head offset. Each assertion reads the built `Shape` back, so the test compiles against the old
//! and the new draw path and only the numbers move.
//!
//! Bundle source (`c3e6031.pretty.js:22213`): `beanFace` sizes an eye
//! `float h = rr * (1.0 - min(0.7, squint * (1.0 - scared) + 0.4 * angry));` and its callers pass
//! `shape == 6 ? 0.4 : shape == 7 ? 0.25 : 0.0` (Sniper, Roman), `squint = 0.3` for a masked Ninja,
//! and `0.15` for the Cavalry rider. `moodMarks(acc, g, at, mood, daze, aa)` starts `vec2 q =
//! g - at;`, so each beast's marks sit at its own `at` offset.

use super::layers_fixture::{bbox, draw_moved, fills};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// One body radius at the fixture's 26-point quad (`quad / 6`).
const R: f32 = 26.0 / 6.0;
/// `IVORY` (`u_palette`, the eye white) and the sweat drop's blue (`:22213`).
const IVORY: (f32, f32, f32) = (0.984, 0.98, 0.965);
const SWEAT: (f32, f32, f32) = (0.5, 0.78, 1.0);

fn same(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.02 && (a.2 - b.2).abs() < 0.02
}

/// The one fill of colour `c` in a brush's draw, as its points.
fn one(brush: u32, m: Motion, c: (f32, f32, f32)) -> Vec<[f32; 2]> {
    let mut f: Vec<Vec<[f32; 2]>> = fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
        .into_iter()
        .filter(|(x, _)| same((x.r, x.g, x.b), c))
        .map(|(_, p)| p)
        .collect();
    assert_eq!(f.len(), 1, "brush {brush}: {} fills of {c:?}", f.len());
    f.remove(0)
}

fn height(pts: &[[f32; 2]]) -> f32 {
    let (_, y0, _, y1) = bbox(pts);
    y1 - y0
}

fn centre(pts: &[[f32; 2]]) -> [f32; 2] {
    let (x0, y0, x1, y1) = bbox(pts);
    [0.5 * (x0 + x1), 0.5 * (y0 + y1)]
}

#[test]
fn a_squinting_face_shuts_its_eye_by_the_bundle_amount() {
    // `h` at rest is `1 * (1 - squint)` (rr = 1); frightened, `rr = 1.25` and the squint term is
    // `squint * (1 - scared) = 0`, so `h = 1.25`. The height ratio is therefore
    // `(1 - squint) / 1.25`, whatever the brush's own eye geometry is.
    for (brush, squint) in [(2u32, 0.4f32), (3, 0.25), (7, 0.3), (6, 0.15)] {
        let rest = height(&one(brush, Motion::REST, IVORY));
        let scared = height(&one(
            brush,
            Motion {
                mood: 1.0,
                ..Motion::REST
            },
            IVORY,
        ));
        let got = rest / scared;
        let want = (1.0 - squint) / 1.25;
        assert!(
            (got - want).abs() < 1e-4,
            "brush {brush}: rest/scared eye height {got}, want {want} (squint {squint})"
        );
    }
}

#[test]
fn a_beasts_mood_marks_sit_at_its_own_head_offset() {
    // Every `moodMarks(acc, g, at, ...)` caller (`:22213`), by brush index. Ape passes
    // `vec2(1.0, mix(0.25, 1.15, lying))` with `lying = v_spring.y`, which the bundle writes 0
    // for every unit (`:26412`), so its standing 0.25 is exact.
    let at: [(u32, [f32; 2]); 9] = [
        (8, [0.0, 0.62]),   // Boar
        (9, [0.3, 0.62]),   // Rat
        (10, [0.2, 0.62]),  // Ant
        (11, [1.0, 0.25]),  // Ape (standing)
        (12, [0.85, 0.25]), // Alligator
        (15, [0.9, 0.5]),   // Cheetah
        (17, [0.0, 1.05]),  // Slime
        (19, [0.44, -0.8]), // Giant
        (20, [1.6, -0.2]),  // Dragon
    ];
    let drop = |brush| {
        centre(&one(
            brush,
            Motion {
                mood: 1.0,
                ..Motion::REST
            },
            SWEAT,
        ))
    };
    let bean = drop(0);
    for (brush, o) in at {
        let c = drop(brush);
        assert!(
            ((c[0] - bean[0]) - o[0] * R).abs() < 1e-3
                && ((c[1] - bean[1]) - o[1] * R).abs() < 1e-3,
            "brush {brush}: drop moved {:?} from the bean, want {:?}",
            [c[0] - bean[0], c[1] - bean[1]],
            [o[0] * R, o[1] * R]
        );
    }
}

const SNAKE: u32 = 14;
const STAR: (f32, f32, f32) = (1.0, 0.82, 0.25);
const ANGER: (f32, f32, f32) = (0.88, 0.19, 0.16);

fn marks(brush: u32, m: Motion, c: (f32, f32, f32)) -> Vec<Vec<[f32; 2]>> {
    fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
        .into_iter()
        .filter(|(x, _)| same((x.r, x.g, x.b), c))
        .map(|(_, p)| p)
        .collect()
}

#[test]
fn dazed_snake_stars_sit_at_its_exact_head_offset_and_scale() {
    // `:22213`: SNAKE_SLIM 0.551, SNAKE_HEAD_SCALE 2.3, SNAKE_HEAD_AT (-1.5, 0). The port draws the
    // Snake head in hq shifted by SNAKE_HEAD_AT: q = g/SNAKE_SLIM, hq = (q-HEAD_AT)/SCALE.
    let (slim, scale) = (0.551f32, 2.3f32);
    let at = [-1.5f32, -0.5 + 2.45 / (slim * scale)];
    let k = 1.0 / (slim * scale);
    for time in [0.0f32, std::f32::consts::PI / 9.0] {
        let mut m = Motion::REST;
        m.daze = 0.3;
        m.time = time;
        let bean = marks(0, m, STAR);
        let snake = marks(SNAKE, m, STAR);
        assert_eq!(bean.len(), 3, "bean control stars");
        assert_eq!(snake.len(), 3, "snake stars at time {time}");
        for i in 0..3 {
            let cb = centre(&bean[i]);
            let cs = centre(&snake[i]);
            let want = [
                AT.x + (at[0] + k * (cb[0] - AT.x) / R) * R,
                AT.y + (at[1] + k * (cb[1] - AT.y) / R) * R,
            ];
            assert!(
                (cs[0] - want[0]).abs() < 1e-3 * R && (cs[1] - want[1]).abs() < 1e-3 * R,
                "star {i} at time {time}: {cs:?}, want {want:?}"
            );
        }
        let (sb, ss) = (height(&bean[0]), height(&snake[0]));
        assert!(
            (ss - k * sb).abs() < 1e-3 * R,
            "star scale {ss} vs {sb} * {k}"
        );
    }
}

#[test]
fn snake_never_sweats_or_fumes_but_dazed_snake_stars() {
    for mood in [1.0f32, -1.0, 0.0] {
        let mut m = Motion::REST;
        m.mood = mood;
        assert!(marks(SNAKE, m, SWEAT).is_empty(), "mood {mood} sweated");
        assert!(marks(SNAKE, m, ANGER).is_empty(), "mood {mood} fumed");
        assert!(
            marks(SNAKE, m, STAR).is_empty(),
            "mood {mood} starred undazed"
        );
    }
    for mood in [1.0f32, -1.0, 0.0] {
        let m = Motion {
            daze: 0.3,
            mood,
            ..Motion::REST
        };
        assert_eq!(marks(SNAKE, m, STAR).len(), 3, "mood {mood} dazed stars");
        assert!(marks(SNAKE, m, SWEAT).is_empty(), "mood {mood} dazed sweat");
        assert!(marks(SNAKE, m, ANGER).is_empty(), "mood {mood} dazed anger");
    }
    let mut scared = Motion::REST;
    scared.mood = 1.0;
    assert_eq!(marks(0, scared, SWEAT).len(), 1, "bean control sweat");
}

#[test]
fn calm_snake_is_byte_identical_with_and_without_mood() {
    let calm = draw_moved(SNAKE, AT, 26.0, Step::Left, Motion::REST);
    for mood in [1.0f32, -1.0] {
        let mut m = Motion::REST;
        m.mood = mood;
        let sh = draw_moved(SNAKE, AT, 26.0, Step::Left, m);
        assert!(calm.ops == sh.ops, "mood {mood} changed the calm snake");
        assert!(
            format!("{:?}", calm.ops) == format!("{:?}", sh.ops),
            "mood {mood} debug bytes differ"
        );
    }
}
