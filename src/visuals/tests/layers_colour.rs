//! The layers the shader paints in colour: an eye white and its pupil are separate fills, and a kit
//! accent is not the body's colour.
//!
//! The defect this replaces drew each unit as one even-odd silhouette: the eyes were holes cut out of
//! the body and the kit was the body colour. Each test here reads the built `Shape` back, so it holds
//! the fix rather than the data that fed it.

use super::layers_fixture::{INK, IVORY, bbox, draw, fills, layers_of, row, same, t3};
use crate::types::Vec2;
use crate::visuals::*;

#[test]
fn eye_whites_and_pupils_are_separate_draws_in_the_reference_colours() {
    // A soldier: the shader draws its face as an ink ring, the ivory inside it, the pupil over that.
    let soldier = row("Soldier");
    let whites = layers_of(&soldier, "eye");
    let pupils = layers_of(&soldier, "pupil");
    assert_eq!(whites.len(), 1, "the eye whites are one layer");
    assert_eq!(pupils.len(), 1, "the pupils are one layer");
    assert!(
        same(t3(whites[0].accent), IVORY),
        "the eye is {:?}",
        whites[0].accent
    );
    assert!(
        same(t3(pupils[0].accent), INK),
        "the pupil is {:?}",
        pupils[0].accent
    );
    // The pupil is painted after the white, which is what puts it inside the eye.
    assert!(
        pupils[0].stage > whites[0].stage,
        "the pupil is painted before the eye"
    );

    // And the drawn shape carries them as two fills in those colours, not one hole.
    let sh = draw(0, Vec2 { x: 400.0, y: 400.0 }, Step::Left);
    let f = fills(&sh);
    let eye = f
        .iter()
        .find(|(c, _)| same((c.r, c.g, c.b), IVORY))
        .expect("no ivory fill: the eye white was not drawn");
    let pupil = f
        .iter()
        .find(|(c, _)| same((c.r, c.g, c.b), INK))
        .expect("no ink fill: the pupil was not drawn");
    assert!(!eye.1.is_empty(), "the eye white drew no points");
    assert!(!pupil.1.is_empty(), "the pupil drew no points");
    // The pupil sits inside the eye: its box is within the white's.
    let (eb, pb) = (bbox(&eye.1), bbox(&pupil.1));
    assert!(
        pb.0 >= eb.0 - 0.5 && pb.2 <= eb.2 + 0.5 && pb.1 >= eb.1 - 0.5 && pb.3 <= eb.3 + 0.5,
        "the pupil is not inside the eye: {pb:?} against {eb:?}"
    );
}

#[test]
fn a_kit_accent_differs_from_the_body_colour() {
    // A Roman's crest is red, its helmet bronze and its body the brush's own tint. That is the
    // point of the layers: the kit is coloured, not the silhouette.
    let roman = row("Roman");
    let crest = layers_of(&roman, "crest");
    assert_eq!(crest.len(), 1, "the Roman has no crest layer");
    let body = (0.5, 0.5, 0.5);
    let crest_shaded = desc(BrushId(3))
        .layers
        .iter()
        .find(|l| l.tag == "crest")
        .expect("the drawn Roman has no crest")
        .shade(body);
    assert!(
        !same(crest_shaded, body),
        "the crest drew as the body's own colour {body:?}"
    );
    assert!(
        crest_shaded.0 > crest_shaded.1 + 0.2 && crest_shaded.0 > crest_shaded.2 + 0.2,
        "the crest is not red: {crest_shaded:?}"
    );

    // Drawn, the crest is a fill of its own and its colour is not the body's.
    let sh = draw(3, Vec2 { x: 400.0, y: 400.0 }, Step::Left);
    let f = fills(&sh);
    assert!(
        f.iter().any(|(c, _)| same((c.r, c.g, c.b), body)),
        "the Roman drew no body fill"
    );
    assert!(
        f.iter().any(|(c, _)| same((c.r, c.g, c.b), crest_shaded)),
        "the Roman drew no crest fill in {crest_shaded:?}"
    );
    // Every bean with kit draws at least one accent that is not the body's colour.
    for name in [
        "Soldier",
        "Sniper",
        "Roman",
        "Archer",
        "Ninja",
        "Necromancer",
    ] {
        let r = row(name);
        let accented = r
            .layers
            .iter()
            .filter(|l| l.tag != "body" && l.tag != "eye" && l.tag != "pupil")
            .filter(|l| !same(t3(l.accent), (1.0, 1.0, 1.0)))
            .count();
        assert!(accented > 0, "{name} draws no kit accent");
    }
}
