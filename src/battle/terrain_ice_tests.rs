//! Ice: the per-cell crack net against the published crack level, the lake tint and the sheen.

use super::*;
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain_ice::IceSheet;
use rune::shape::Op;

fn sheet(crack: f32, lake: bool) -> SnapTerrain {
    SnapTerrain {
        kind: 2,
        pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
        radius: 120.0,
        ice: Some(IceSheet { crack, lake }),
        ..SnapTerrain::default()
    }
}

fn rendered(t: SnapTerrain) -> Shape {
    let snap = Snapshot {
        terrains: vec![t],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn fills(sh: &Shape) -> Vec<rune::Color> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound { color, .. } => Some(*color),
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

/// Crack lines drawn: the net's ink colour, one stroke per shown cell edge.
fn cracks(crack: f32) -> usize {
    strokes(&rendered(sheet(crack, false)))
        .iter()
        .filter(|(c, p)| p.len() >= 2 && near(*c, CRACK_INK))
        .count()
}

#[test]
fn a_higher_crack_level_draws_more_crack_lines() {
    let (low, high) = (cracks(0.1), cracks(0.9));
    assert!(low >= 1, "a cracked sheet drew no crack lines");
    assert!(
        high > low,
        "crack 0.9 drew {high} lines, crack 0.1 drew {low}"
    );
    assert_eq!(cracks(0.0), 0, "an intact sheet drew cracks");
}

#[test]
fn a_lake_sheet_tints_differently_from_a_land_sheet() {
    let lake = fills(&rendered(sheet(0.3, true)));
    let land = fills(&rendered(sheet(0.3, false)));
    assert!(
        lake.iter().any(|c| near(*c, ICE_LAKE)),
        "a lake sheet has no lake tint"
    );
    assert!(
        !land.iter().any(|c| near(*c, ICE_LAKE)),
        "a land sheet drew the lake tint"
    );
    assert!(lake.len() > land.len(), "the lake tint added no fill");
}

#[test]
fn a_lake_sheet_tints_from_the_deep_mask() {
    use crate::sim::terrain_mask::WaterCells;
    // An ice row carrying the water window under it: the deep mask covers the left half.
    let n = 31u16;
    let (mut level, mut wet, mut deep) = (Vec::new(), Vec::new(), Vec::new());
    for _r in 0..n {
        for c in 0..n {
            level.push(1.0);
            wet.push(1.0);
            deep.push(if c < n / 2 { 1.0 } else { 0.0 });
        }
    }
    let mut t = sheet(0.0, false);
    t.water = Some(WaterCells {
        cols: n,
        rows: n,
        cell: 8.0,
        level,
        wet,
        deep,
        taint: Vec::new(),
        ripple: None,
    });
    let sh = rendered(t);
    // Every lake-tinted fill sits on the deep half, left of the sheet's middle.
    let mut tinted = 0;
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
            && near(*color, ICE_LAKE)
        {
            tinted += 1;
            let xs: Vec<f32> = contours.iter().flatten().map(|p| p[0]).collect();
            let mid = xs.iter().sum::<f32>() / xs.len() as f32;
            assert!(mid < 401.0, "a lake tint at x={mid} is off the deep mask");
        }
    }
    assert!(tinted > 0, "the deep mask drew no lake tint");
}

#[test]
fn an_ice_rows_lake_tint_reads_the_water_row_under_it() {
    use crate::sim::terrain_mask::WaterCells;
    // The sheet's own row carries no water window: only the water footprint under it does.
    let n = 31u16;
    let flat = vec![1.0f32; usize::from(n) * usize::from(n)];
    let mut deep = Vec::new();
    for _r in 0..n {
        for c in 0..n {
            deep.push(if c < n / 2 { 1.0 } else { 0.0 });
        }
    }
    let water = SnapTerrain {
        kind: 1,
        pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
        radius: 120.0,
        water: Some(WaterCells {
            cols: n,
            rows: n,
            cell: 8.0,
            level: flat.clone(),
            wet: flat,
            deep,
            taint: Vec::new(),
            ripple: None,
        }),
        ..SnapTerrain::default()
    };
    let snap = Snapshot {
        terrains: vec![water, sheet(0.0, true)],
        ..Snapshot::default()
    };
    let sh = crate::battle::field::shape(&snap, &[], 1280.0, 720.0);
    let mut tinted = 0;
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
            && near(*color, ICE_LAKE)
        {
            tinted += 1;
            let xs: Vec<f32> = contours.iter().flatten().map(|p| p[0]).collect();
            let mid = xs.iter().sum::<f32>() / xs.len() as f32;
            assert!(mid < 401.0, "a lake tint at x={mid} is off the deep mask");
        }
    }
    assert!(tinted > 0, "the water row under the ice drew no lake tint");
}

#[test]
fn ice_draws_cracks_and_a_sheen() {
    let sh = rendered(sheet(0.6, false));
    assert!(cracks(0.6) >= 1, "ice drew no crack lines");
    let sheen = fills(&sh)
        .iter()
        .filter(|c| c.r > 0.99 && c.g > 0.99 && c.a > 0.0 && c.a < 0.6)
        .count();
    assert!(sheen >= 1, "ice drew no sheen cells");
}

#[test]
fn the_crack_net_is_the_shaders_cell_size() {
    // A Voronoi edge exists only between two sites a cell apart, so every edge of the net lies
    // inside the bounding box of the sheet and spans less than a diagonal cell.
    let loops = mask(BrushId(24), crate::types::Vec2 { x: 400.0, y: 400.0 }, 80.0);
    let edges = super::voronoi_edges(&loops, ICE_CELL);
    assert!(!edges.is_empty(), "the ice sheet has no cells");
    for (_, e) in &edges {
        let len = (e[e.len() - 1][0] - e[0][0]).hypot(e[e.len() - 1][1] - e[0][1]);
        assert!(
            len <= ICE_CELL * 2.0,
            "an edge {len:.1} px long is not between neighbouring cells"
        );
    }
}
