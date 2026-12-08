//! Water taint: a source spreads to its wet neighbours, fades on its expiry,
//! and never shows on a cell the shader does not count as deep.

use super::{TAINT_SPREAD_STEP, WaterField, spread_hash};
use crate::sim::terrain::{Shape, Terrain, TerrainKind};
use crate::sim::terrain_mask::{DEEP_LEVEL, WET_LEVEL};
use crate::types::Vec2;

fn water(pos: Vec2, radius: f32) -> Terrain {
    Terrain {
        kind: TerrainKind::Water,
        pos,
        radius,
        hp: 0.0,
        shape: Shape::Circle,
        afloat: false,
    }
}

#[test]
fn a_taint_source_spreads_to_deep_neighbours_and_fades_on_expiry() {
    let t = water(Vec2 { x: 200.0, y: 200.0 }, 40.0);
    let mut f = WaterField::over(std::slice::from_ref(&t), 400.0, 400.0);
    let src = Vec2 { x: 200.0, y: 200.0 };
    let centre = f.grid().index(src).expect("the source is on the grid");
    assert!(
        f.level_at_index(centre) >= DEEP_LEVEL,
        "the fixture's centre is not deep"
    );
    f.taint_at(src, 10.0, 0.0);
    assert!(f.tainted_at(src, 0.0), "the source did not take taint");
    // The hash gate may skip a pass, so spread until a neighbour catches.
    let mut caught = None;
    for _ in 0..40 {
        f.spread_taint(0.0, TAINT_SPREAD_STEP);
        caught = (0..f.grid().cells()).find(|&i| i != centre && f.taint_at_index(i) > 0.0);
        if caught.is_some() {
            break;
        }
    }
    let n = caught.expect("taint never left its source");
    assert!(
        f.taint_at_index(n) < 10.0,
        "a spread keeps a shorter expiry than its source"
    );
    assert!(f.tainted_at(f.grid().centre(n), 0.0));
    // The shader's blue: lit while the cell is live, dark at its expiry.
    assert!(
        f.taint_channel(5.0)[centre] > 0.0,
        "a live deep cell is dark"
    );
    assert_eq!(
        f.taint_channel(10.0)[centre],
        0.0,
        "taint outlived its expiry"
    );
}

#[test]
fn shallow_cells_stay_untainted() {
    let t = water(Vec2 { x: 200.0, y: 200.0 }, 40.0);
    let mut f = WaterField::over(std::slice::from_ref(&t), 400.0, 400.0);
    let shallow = (0..f.grid().cells())
        .find(|&i| {
            let l = f.level_at_index(i);
            (WET_LEVEL..DEEP_LEVEL).contains(&l)
        })
        .expect("a 40 px pond has a shallow rim");
    f.taint_at(f.grid().centre(shallow), 10.0, 0.0);
    // The bundle lets a shallow wet cell hold taint (its gate is 0.05,
    // `:12145`), but the shader's blue only shows at the deep threshold
    // (`:24592`), so the published field stays zero there.
    assert_eq!(
        f.taint_channel(1.0)[shallow],
        0.0,
        "a shallow cell showed taint"
    );
    // A dry cell never takes any at all.
    let dry = Vec2 { x: 390.0, y: 390.0 };
    f.taint_at(dry, 10.0, 0.0);
    let d = f.grid().index(dry).expect("the dry probe is on the grid");
    assert_eq!(f.taint_at_index(d), 0.0, "a dry cell took taint");
}

#[test]
fn the_spread_hash_matches_the_bundle() {
    // The bundle's own `E` (`:12315-12322`) evaluated as JS for the same inputs.
    let cases = [
        (0usize, 0u32, 0.5272655566222966f64),
        (1, 0, 0.49853657139465213),
        (2, 0, 0.40251844259910285),
        (0, 1, 0.7643501115962863),
        (7, 3, 0.4381268413271755),
        (123, 45, 0.14317435584962368),
    ];
    for (cell, step, want) in cases {
        let got = f64::from(spread_hash(cell, step));
        assert!(
            (got - want).abs() < 1e-6,
            "E({cell}, {step}) = {got}, bundle {want}"
        );
    }
}

#[test]
#[ignore]
fn bench_taint_spread() {
    use std::time::Instant;
    let t = water(Vec2 { x: 960.0, y: 540.0 }, 600.0);
    let mut f = WaterField::over(std::slice::from_ref(&t), 1920.0, 1080.0);
    let start = Instant::now();
    f.taint_at(Vec2 { x: 960.0, y: 540.0 }, 500.0, 0.0);
    for k in 0..300 {
        f.spread_taint(k as f32 * 0.5, TAINT_SPREAD_STEP);
    }
    let _ = f.taint_channel(10.0);
    let elapsed = start.elapsed();
    println!("BENCH TAINT 300 spreads on 1920x1080: {elapsed:?}");
    assert!(elapsed.as_secs_f64() < 6.0, "taint bench took {elapsed:?}");
}
