//! The beasts' faces: every beast brush draws an eye and its pupil in the shader's own colours.
//!
//! The defect this holds shut is a faceless beast: eleven brushes painted their eye by hand in the
//! shader and this port drew none of them, so a Giant came out as a body with no face. Each test
//! reads the built `Shape` back, so it holds what is drawn rather than the data that fed it.

use super::layers_fixture::{INK, IVORY, draw, fills, row, same, t3};
use crate::types::Vec2;
use crate::visuals::tests::data::{RowLayer, idx};
use crate::visuals::*;

/// The eleven brushes the shader draws with a beast function of their own (`:22213`).
const BEASTS: &[&str] = &[
    "Cavalry",
    "Boar",
    "Rat",
    "Ant",
    "Ape",
    "Alligator",
    "Piranha",
    "Snake",
    "Cheetah",
    "Giant",
    "Dragon",
];

/// The colour the renderer paints a layer: its own, blended towards the body tint (0.5 grey in
/// these draws) and multiplied, exactly as `LayerDesc::shade` does.
fn painted(l: &RowLayer) -> (f32, f32, f32) {
    let c = t3(l.accent);
    let body = 0.5;
    let mix = |v: f32| (v + (body - v) * l.blend) * l.mul;
    (mix(c.0), mix(c.1), mix(c.2))
}

#[test]
fn every_beast_draws_its_eye_and_pupil_in_the_extracted_colours() {
    let feet = Vec2 { x: 400.0, y: 400.0 };
    for name in BEASTS {
        let r = row(name);
        let eyes: Vec<&RowLayer> = r
            .layers
            .iter()
            .filter(|l| l.tag.starts_with("eye."))
            .collect();
        assert!(
            eyes.len() >= 2,
            "{name} draws {} eye parts, not an eye and its pupil",
            eyes.len()
        );
        let f = fills(&draw(idx(name) as u32, feet, Step::Left));
        for l in eyes {
            let want = painted(l);
            let got = f.iter().find(|(c, _)| same((c.r, c.g, c.b), want));
            let (_, pts) =
                got.unwrap_or_else(|| panic!("{name}/{} was not drawn in {want:?}", l.tag));
            assert!(!pts.is_empty(), "{name}/{} drew no points", l.tag);
        }
    }

    // The colours that tell one beast's face from another's, read off the drawn fills: the boar's
    // ivory and ink, the gator's gold iris, the dragon's yellow eye, the cheetah's amber and the
    // snake's pale one. (A boar's pupil turns red only while it charges, and the snapshot carries
    // no charge state, so it draws ink.)
    const MARKS: &[(&str, (f32, f32, f32))] = &[
        ("Boar", IVORY),
        ("Boar", INK),
        ("Alligator", (0.86, 0.74, 0.22)),
        ("Dragon", (0.98, 0.82, 0.2)),
        ("Cheetah", (0.93, 0.68, 0.2)),
        ("Snake", (0.98, 0.97, 0.93)),
        ("Giant", IVORY),
        ("Giant", INK),
    ];
    for (name, want) in MARKS {
        let f = fills(&draw(idx(name) as u32, feet, Step::Left));
        assert!(
            f.iter().any(|(c, _)| same((c.r, c.g, c.b), *want)),
            "{name} drew nothing in the shader's {want:?}"
        );
    }
}

#[test]
fn an_eyes_rim_is_the_shaders_own() {
    // `inked()` around the eye disc only where the shader inks it: a boar's eye has a rim, a rat's
    // beady dot and a horse's do not, and nothing painted *inside* an eye (a pupil, a glint, an
    // iris, a brow) may carry one, or it would read as a second eye.
    let inked = [
        "Boar",
        "Ape",
        "Alligator",
        "Piranha",
        "Snake",
        "Cheetah",
        "Giant",
        "Dragon",
    ];
    for name in BEASTS {
        let r = row(name);
        for l in r.layers.iter().filter(|l| l.tag.starts_with("eye.")) {
            if l.tag == "eye.disc" {
                assert_eq!(
                    l.ink > 0.0,
                    inked.contains(name),
                    "{name}'s eye rim is {}",
                    l.ink
                );
            } else {
                assert_eq!(
                    l.ink, 0.0,
                    "{name}/{} is painted inside an eye, not inked",
                    l.tag
                );
            }
        }
    }
}

#[test]
fn a_beasts_pupil_sits_inside_its_eye() {
    // In the transcribed geometry the pupil's box must lie within the eye's, in body radii: a
    // pupil off its eye is a face in pieces. The brow is deliberately outside and not checked.
    let box_of = |pts: &[[f32; 2]]| {
        let (mut x0, mut x1) = (f32::MAX, f32::MIN);
        let (mut y0, mut y1) = (f32::MAX, f32::MIN);
        for p in pts {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
        (x0, y0, x1, y1)
    };
    for name in BEASTS {
        let r = row(name);
        let disc = r
            .layers
            .iter()
            .find(|l| l.tag == "eye.disc")
            .unwrap_or_else(|| panic!("{name} has no eye"));
        let inner = r
            .layers
            .iter()
            .find(|l| l.tag == "eye.pupil" || l.tag == "eye.glint" || l.tag == "eye.iris")
            .unwrap_or_else(|| panic!("{name} has no pupil"));
        let (ex0, ey0, ex1, ey1) = box_of(&disc.loops[0].pts);
        let (px0, py0, px1, py1) = box_of(&inner.loops[0].pts);
        assert!(
            px0 >= ex0 - 0.02 && px1 <= ex1 + 0.02 && py0 >= ey0 - 0.02 && py1 <= ey1 + 0.02,
            "{name}'s {} {:?} is not inside its eye {:?}",
            inner.tag,
            (px0, py0, px1, py1),
            (ex0, ey0, ex1, ey1)
        );
    }
}
