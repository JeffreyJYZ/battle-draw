//! Water's motion as geometry: two wave bands, a bright crest and the wobbled shore.

use super::*;
use crate::sim::snapshot::Snapshot;
use rune::shape::Op;

fn rendered() -> Shape {
    let snap = Snapshot {
        terrains: vec![SnapTerrain {
            kind: 1,
            pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
            radius: 40.0,
            ..SnapTerrain::default()
        }],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn strokes(sh: &Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { points, color, .. } => Some((*color, points.clone())),
            _ => None,
        })
        .collect()
}

fn near(a: rune::Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 0.02 && (a.g - b.1).abs() < 0.02 && (a.b - b.2).abs() < 0.02
}

#[test]
fn water_draws_two_wave_bands_and_a_crest() {
    let st = strokes(&rendered());
    // The shader's wave multiplies the colour by `1 +/- 0.04`: the two bands are the bright and
    // the dark pass of it, each a run of more than one point.
    let bands = st
        .iter()
        .filter(|(c, p)| {
            p.len() > 2
                && (near(
                    *c,
                    (WATER_BAND.0 * 1.1, WATER_BAND.1 * 1.1, WATER_BAND.2 * 1.1),
                ) || near(
                    *c,
                    (WATER_BAND.0 * 0.9, WATER_BAND.1 * 0.9, WATER_BAND.2 * 0.9),
                ))
        })
        .count();
    assert!(bands >= 2, "water drew {bands} wave bands, not two");
    let crests = st
        .iter()
        .filter(|(c, p)| p.len() > 2 && near(*c, CREST))
        .count();
    assert!(crests >= 1, "water drew no ripple crest");
}

#[test]
fn the_shore_rim_wobbles() {
    // The rim is the shader's wobbled cut, not a plain inset: the noise it is placed by varies
    // along it, and the rim is drawn at all.
    let st = strokes(&rendered());
    let rim = st
        .iter()
        .find(|(c, p)| near(*c, RIM) && p.len() >= 8)
        .expect("water drew no shore rim");
    let w: Vec<f32> = rim.1.iter().map(|p| wobble(p[0], p[1])).collect();
    let (lo, hi) = w
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    assert!(
        hi - lo > 0.02,
        "the shore is a plain inset: wobble spread {:.3}",
        hi - lo
    );
}
