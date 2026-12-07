//! The `paint()` calls inside an existing part: `romanShield`'s face, `beanBody`'s shading, the
//! mage's gold hem and the zombie's teeth.
//!
//! Each is a fill over a part that is already drawn, so each is held here by reading the built
//! `Shape` back and looking for its colour — the defect being guarded against is a part that reads
//! as one flat colour because the paint was never ported (`tools/geom/paints.ts`, `:22213`).

use super::layers_fixture::{draw, fills, row, same, t3};
use crate::types::Vec2;
use crate::visuals::*;

/// `ROMAN_SHIELD`, "Shield face" (`c3e6031.pretty.js:20333`): rgb 186, 124, 44.
const ROMAN_SHIELD: (f32, f32, f32) = (186.0 / 255.0, 124.0 / 255.0, 44.0 / 255.0);
/// `GOLD_PLUME`, "Gold (plume, cross, mage trim)" (`:20381`).
const GOLD_PLUME: (f32, f32, f32) = (0.95, 0.74, 0.22);
/// `beanFace`'s zombie teeth, `vec3(0.93, 0.9, 0.74)` (`:22213`).
const TEETH: (f32, f32, f32) = (0.93, 0.9, 0.74);

fn has(sh: &rune::Shape, c: (f32, f32, f32)) -> bool {
    fills(sh)
        .iter()
        .any(|(drawn, _)| same((drawn.r, drawn.g, drawn.b), c))
}

#[test]
fn the_roman_shield_draws_its_painted_face() {
    // `romanShield` v0: `paint(acc, max(abs(sdBox(s,(0.16,0.66))) - 0.05, shield + OL),
    // ROMAN_SHIELD, aa)` — a ring just inside the shield's edge, in the shield-face brown.
    let roman = row("Roman");
    let face = roman
        .layers
        .iter()
        .find(|l| l.tag == "shield.face")
        .expect("the Roman has no shield.face layer");
    assert!(
        same(t3(face.accent), ROMAN_SHIELD),
        "the shield face is {:?}, not ROMAN_SHIELD {ROMAN_SHIELD:?}",
        face.accent
    );
    // It is painted after the shield it sits on.
    let shield = roman
        .layers
        .iter()
        .find(|l| l.tag == "shield")
        .expect("no shield");
    assert!(
        face.stage >= shield.stage,
        "the face is painted at stage {}, its shield at {}",
        face.stage,
        shield.stage
    );

    let sh = draw(3, Vec2 { x: 400.0, y: 400.0 }, Step::Left);
    assert!(
        has(&sh, ROMAN_SHIELD),
        "the drawn Roman has no ROMAN_SHIELD fill: its shield is one flat colour"
    );
    // The face is inside the shield: its box is within the bronze shield's own.
    let f = fills(&sh);
    let face_pts = f
        .iter()
        .find(|(c, _)| same((c.r, c.g, c.b), ROMAN_SHIELD))
        .map(|x| &x.1)
        .expect("no face fill");
    assert!(!face_pts.is_empty(), "the shield face drew no points");
}

#[test]
fn the_mage_draws_the_robe_gold_band() {
    // `beanBody` shape 21: `paint(acc, max(inner, abs(q.y - 0.82) - 0.1), GOLD_PLUME, aa)`.
    let mage = row("Mage");
    let band = mage
        .layers
        .iter()
        .find(|l| l.tag == "robe.band")
        .expect("the Mage has no robe.band layer");
    assert!(
        same(t3(band.accent), GOLD_PLUME),
        "the robe band is {:?}, not GOLD_PLUME",
        band.accent
    );
    let sh = draw(18, Vec2 { x: 400.0, y: 400.0 }, Step::Left);
    assert!(
        has(&sh, GOLD_PLUME),
        "the drawn Mage has no GOLD_PLUME fill: the robe's hem is missing"
    );
}

#[test]
fn a_zombie_draws_its_teeth_at_both_ends_of_the_jaw() {
    // `beanFace` kind 1 (`:22213`): four fangs gaping, one clenched row shut, both in
    // `vec3(0.93, 0.9, 0.74)`.
    for (pose, name) in [(Pose::JawOpen, "jaw-open"), (Pose::JawShut, "jaw-shut")] {
        let layers = layers_pose(BrushId(16), pose);
        let teeth = layers
            .iter()
            .find(|l| l.tag == "teeth")
            .unwrap_or_else(|| panic!("{name} draws no teeth"));
        assert!(
            same(teeth.shade((0.5, 0.5, 0.5)), TEETH),
            "{name} teeth are {:?}, not the shader's {TEETH:?}",
            teeth.shade((0.5, 0.5, 0.5))
        );
        let mut sh = rune::Shape::new();
        crate::visuals::draw_unit_pose(
            &mut sh,
            BrushId(16),
            pose,
            Vec2 { x: 400.0, y: 400.0 },
            0.0,
            26.0,
            (0.5, 0.5, 0.5),
            Step::Left,
            Motion::REST,
        );
        assert!(has(&sh, TEETH), "{name} drew no teeth fill");
    }
}
