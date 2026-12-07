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

/// Every flat fill in a built shape, in paint order.
fn fills(sh: &Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } => Some((*color, contours.iter().flatten().copied().collect())),
            _ => None,
        })
        .collect()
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
fn the_depth_ramp_has_more_than_two_steps_that_increase_inwards() {
    // The shader's `c = mix(band, deep, m.g)`: every fill on that line is a depth step, and its
    // position along the line is the depth it samples.
    let f = fills(&rendered());
    let depth = |c: rune::Color| (WATER_BAND.0 - c.r) / (WATER_BAND.0 - WATER_DEEP.0);
    let on_line = |c: rune::Color| near(c, mix(WATER_BAND, WATER_DEEP, depth(c)));
    let steps: Vec<(f32, Vec<[f32; 2]>)> = f
        .into_iter()
        .filter(|(c, _)| on_line(*c))
        .map(|(c, p)| (depth(c), p))
        .collect();
    assert!(
        steps.len() > 2,
        "water drew {} depth steps, not more than two",
        steps.len()
    );
    // Each step is deeper than the one before, in paint order.
    for w in steps.windows(2) {
        assert!(
            w[1].0 > w[0].0 + 1e-3,
            "the depth ramp went {} then {}",
            w[0].0,
            w[1].0
        );
    }
    // And deeper means further in: every later step's box sits inside the first's.
    let span = |p: &[[f32; 2]]| {
        let (mut a, mut b) = (f32::MAX, f32::MIN);
        for q in p {
            a = a.min(q[0]);
            b = b.max(q[0]);
        }
        b - a
    };
    for w in steps.windows(2) {
        assert!(
            span(&w[1].1) < span(&w[0].1),
            "a deeper step is not narrower: {} against {}",
            span(&w[1].1),
            span(&w[0].1)
        );
    }
    // The last step is the shader's deep, not a half-way tint.
    assert!(
        steps.last().is_some_and(|s| s.0 > 0.99),
        "the ramp never reaches the deep"
    );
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
