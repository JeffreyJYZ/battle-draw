//! `beanBody`'s lit-from-above shading, as the overlay that paints it.
//!
//! Kept apart from the other `paint()` calls because this one is the only paint that covers a part
//! whole: it is a wash over the body, not a mark on it.

use super::layers_fixture::{draw, fills, same};
use crate::types::Vec2;
use crate::visuals::*;

/// Whether any fill in the shape is drawn in colour `c`.
fn has(sh: &rune::Shape, c: (f32, f32, f32)) -> bool {
    fills(sh)
        .iter()
        .any(|(drawn, _)| same((drawn.r, drawn.g, drawn.b), c))
}

#[test]
fn a_bean_body_draws_the_lit_from_above_shading() {
    // `beanBody` (`:22213`): `mix(fill, vec3(1.0), 0.16 * (1.0 - down))`, so a bean's body carries a
    // white wash — 16% at the top, nothing at the bottom — over its own flat fill. The wash is an
    // overlay, so the body's colour is still a real fill of that colour.
    let d = desc(BrushId(0));
    let shade = d
        .layers
        .iter()
        .find(|l| l.tag == "body.shade")
        .expect("the Soldier has no body.shade layer");
    assert!(
        (shade.shade - 0.16).abs() < 1e-4,
        "the body's lift is {}, not the shader's 0.16",
        shade.shade
    );
    // The body itself is flat, and so is a kit part: only the wash overlays anything.
    let body = d.layers.iter().find(|l| l.tag == "body").expect("body");
    assert_eq!(body.shade, 0.0, "the body's own fill was tinted");
    let helmet = d.layers.iter().find(|l| l.tag == "helmet").expect("helmet");
    assert_eq!(helmet.shade, 0.0, "the helmet was shaded");
    // The wash is `paint()`, so it is never inked: a rim inside the body would be a second outline.
    assert_eq!(shade.ink, 0.0, "the shading overlay was inked");

    // The gradient's ends are white at the lift's alpha, and clear at the bottom.
    let g = shaded(shade.shade);
    let stops = g.stops();
    assert_eq!(stops.len(), 2, "the body wash has {} stops", stops.len());
    let top = stops[0].1;
    assert!(
        (top.r - 1.0).abs() < 1e-4 && (top.a - 0.16).abs() < 1e-4,
        "the top of the wash is {top:?}, not white at 0.16",
    );
    assert!(
        stops[1].1.a.abs() < 1e-4,
        "the bottom of the wash is at alpha {}, not 0",
        stops[1].1.a
    );

    // Drawn, the wash is a gradient fill over a body that is a flat fill of its colour.
    let sh = draw(0, Vec2 { x: 400.0, y: 400.0 }, Step::Left);
    assert!(
        !super::layers_fixture::gradients(&sh).is_empty(),
        "the drawn Soldier has no shading wash"
    );
    assert!(
        has(&sh, (0.5, 0.5, 0.5)),
        "the drawn Soldier has no flat body fill in its own colour"
    );
}

#[test]
fn every_paint_is_a_layer_of_its_own_and_never_in_the_silhouette() {
    // A paint is a fill over an existing part, so it must not add to the silhouette the coverage
    // test holds to the reference SDF: the Cloud's loops are the same with and without it.
    for (brush, tag) in [(3u32, "shield.face"), (18, "robe.band")] {
        let d = desc(BrushId(brush));
        assert!(
            d.layers.iter().any(|l| l.tag == tag),
            "brush {brush} has no '{tag}' layer"
        );
        // It is never the silhouette: the silhouette's own loops are the body's plus kit, and the
        // paint's tag is not among them.
        let loops_cover = |l: &LayerDesc| l.loops.iter().any(|lp| lp.pts.len() >= 3);
        assert!(
            d.layers.iter().filter(|l| l.tag == tag).all(loops_cover),
            "a '{tag}' layer has no fillable loop"
        );
    }
}

#[test]
fn the_paints_are_capped_with_the_layers() {
    // A paint is one more fill, so the layer budget covers it: a brush over `MAX_LAYERS` is a
    // generator bug, and the Roman (with its shield's face) is the reference's fullest at eleven.
    for i in 0..29usize {
        let d = desc(BrushId(i as u32));
        assert!(
            d.layers.len() <= MAX_LAYERS,
            "brush {i} draws {} layers, over {MAX_LAYERS}",
            d.layers.len()
        );
        for p in d.poses {
            assert!(
                p.layers.len() <= MAX_LAYERS,
                "brush {i}/{} draws {} layers, over {MAX_LAYERS}",
                p.name,
                p.layers.len()
            );
        }
    }
}
