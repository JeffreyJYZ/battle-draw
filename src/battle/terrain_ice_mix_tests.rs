//! The lake tint is the shader's colour mix: `mix(land, lake, smoothstep(0.2, 0.8, under))`.

use super::*;
use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::sim::terrain_ice::IceSheet;
use crate::sim::terrain_mask::WaterCells;
use rune::shape::Op;

/// An ice row carrying a water window whose left half is `shallow` deep and right half `deep`.
fn sheet_with(shallow: f32, deep: f32) -> SnapTerrain {
    let n = 16u16;
    let (mut level, mut wet, mut d) = (Vec::new(), Vec::new(), Vec::new());
    for _r in 0..n {
        for c in 0..n {
            level.push(1.0);
            wet.push(1.0);
            d.push(if c < n / 2 { shallow } else { deep });
        }
    }
    SnapTerrain {
        kind: 2,
        pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
        radius: 60.0,
        ice: Some(IceSheet {
            crack: 0.0,
            lake: false,
        }),
        water: Some(WaterCells {
            cols: n,
            rows: n,
            cell: 8.0,
            level,
            wet,
            deep: d,
            taint: Vec::new(),
            ripple: None,
        }),
        ..SnapTerrain::default()
    }
}

/// The alphas of the lake-coloured fills.
fn lake_alphas(t: SnapTerrain) -> Vec<f32> {
    let snap = Snapshot {
        terrains: vec![t],
        ..Snapshot::default()
    };
    let sh = crate::battle::field::shape(&snap, &[], 1280.0, 720.0);
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound { color, .. }
                if (color.r - ICE_LAKE.0).abs() < 0.02
                    && (color.g - ICE_LAKE.1).abs() < 0.02
                    && (color.b - ICE_LAKE.2).abs() < 0.02 =>
            {
                Some(color.a)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_lake_tint_equals_the_shaders_mix_at_two_depths() {
    // Band centres of the 8-step quantisation: 0.25 and 0.75 are exact.
    let a = lake_alphas(sheet_with(0.25, 0.75));
    assert_eq!(a.len(), 2, "expected two depth bands, got {}", a.len());
    let want = |d: f32| smoothstep(0.2, 0.8, d);
    let near = |v: f32, w: f32| (v - w).abs() < 1e-3;
    assert!(
        a.iter().any(|&v| near(v, want(0.25))) && a.iter().any(|&v| near(v, want(0.75))),
        "alphas {a:?} are not the shader's mix at 0.25 and 0.75"
    );
    assert!(want(0.75) > want(0.25));
}
