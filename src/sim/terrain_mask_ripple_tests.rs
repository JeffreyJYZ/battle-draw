//! Ripples: the height field varies with time, spreads from its source and decays.

use super::*;
use crate::types::Vec2;

fn splashed() -> RippleField {
    let mut f = RippleField::over(160.0, 160.0);
    f.splat(Vec2 { x: 80.0, y: 80.0 }, 6.0, 1.0);
    f.step(0.0, None);
    f
}

#[test]
fn ripples_vary_with_time_and_decay_from_their_source() {
    let mut f = splashed();
    let (mid, first) = (Vec2 { x: 80.0, y: 80.0 }, f.sample(80.0, 80.0));
    assert!(first > 0.05, "the splat did not land: {first}");
    // It spreads: a texel well outside the splat's gaussian core rises as the wave reaches it.
    let far = 95.0;
    let before_spread = f.sample(far, 80.0);
    let mut spread = before_spread;
    for _ in 0..8 {
        f.step(1.0 / 40.0, None);
        spread = spread.max(f.sample(far, 80.0));
    }
    assert!(
        spread > before_spread + 0.005,
        "the ripple never left its source: {spread} from {before_spread}"
    );
    // It decays: a second of steps lowers the peak.
    let before = f.peak();
    for _ in 0..40 {
        f.step(1.0 / 40.0, None);
    }
    assert!(
        f.peak() < before,
        "the peak {} did not decay from {before}",
        f.peak()
    );
    // And time matters: the height at the source is not the same at two moments.
    let mut g = splashed();
    let h0 = g.sample(mid.x, mid.y);
    g.step(0.25, None);
    assert!((g.sample(mid.x, mid.y) - h0).abs() > 1e-6, "no time term");
}

#[test]
fn a_step_is_whole_40hz_frames_and_a_splat_forces_one() {
    let mut f = RippleField::over(64.0, 64.0);
    f.step(0.001, None);
    assert_eq!(
        f.peak(),
        0.0,
        "a sub-frame with nothing owed stepped anyway"
    );
    f.splat(Vec2 { x: 32.0, y: 32.0 }, 4.0, 1.0);
    f.step(0.001, None);
    assert!(
        f.peak() > 0.0,
        "a pending splat was dropped below one frame"
    );
}

#[test]
fn the_mask_holds_the_field_flat_off_the_water() {
    use crate::sim::terrain::{Shape, Terrain, TerrainKind};
    let pond = Terrain {
        kind: TerrainKind::Water,
        pos: Vec2 { x: 48.0, y: 48.0 },
        radius: 30.0,
        hp: 0.0,
        shape: Shape::Circle,

        afloat: false,
    };
    let water = WaterField::over(std::slice::from_ref(&pond), 96.0, 96.0);
    let mut f = RippleField::over(96.0, 96.0);
    f.splat(Vec2 { x: 48.0, y: 48.0 }, 20.0, 1.0);
    f.step(0.0, Some(&water));
    assert!(f.sample(48.0, 48.0) > 0.0, "the pond cell lost its ripple");
    assert_eq!(f.sample(2.0, 2.0), 0.0, "a dry corner rippled");
}

#[test]
fn a_view_is_a_window_of_the_field() {
    let f = splashed();
    let v = f.view(64.0, 64.0, 96.0, 96.0);
    assert!(v.cols > 0 && v.rows > 0);
    assert_eq!(v.height.len(), v.cols * v.rows);
    assert!((v.sample(80.0, 80.0) - f.sample(80.0, 80.0)).abs() < 1e-6);
}
