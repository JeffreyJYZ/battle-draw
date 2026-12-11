//! Tests for the field's placement search, split out to keep the file small.

use super::super::terrain::{Terrain, TerrainKind, shape_for};
use super::*;

fn wall(pos: Vec2, radius: f32) -> Terrain {
    Terrain {
        kind: TerrainKind::Wall,
        pos,
        radius,
        hp: 0.0,
        shape: shape_for(TerrainKind::Wall, radius),
        afloat: false,
    }
}

/// The six candidates `place` will draw, for a given base and jitter.
fn tries(base: Vec2, jitter: f32, radius: f32, rng: &mut Rng) -> Vec<Vec2> {
    (0..6)
        .map(|_| {
            let ang = rng.next_f32() * std::f32::consts::TAU;
            let rad = jitter * rng.next_f32().sqrt();
            Vec2 {
                x: (base.x + ang.det_cos() * rad).clamp(radius, 1000.0 - radius),
                y: (base.y + ang.det_sin() * rad).clamp(radius, 1000.0 - radius),
            }
        })
        .collect()
}

/// A stamp whose cell is already taken moves to the try with the most room:
/// the search ranks the six, it does not force the first one.
#[test]
fn a_stamp_on_an_occupied_cell_takes_the_farthest_try() {
    let none: Vec<Terrain> = Vec::new();
    let mut place = FieldPlacement::new(1000.0, 1000.0, &none);
    let base = Vec2 { x: 500.0, y: 500.0 };
    place.occupy(base);
    let (jitter, spacing, radius) = (6.0f32, 20.0f32, 7.0f32);
    let mut probe = Rng::new(0x51ce);
    let mut rng = probe.clone();
    let candidates = tries(base, jitter, radius, &mut probe);
    let dist2 = |p: Vec2| (p.x - base.x).det_powi(2) + (p.y - base.y).det_powi(2);
    let best =
        candidates.iter().copied().fold(
            candidates[0],
            |a, b| if dist2(b) > dist2(a) { b } else { a },
        );
    let got = place.place(base, &mut rng, jitter, spacing, radius);
    assert_eq!(got, Some(best), "the farthest of six must win");
    assert!(
        dist2(best) > 0.0,
        "the chosen cell must differ from the occupied one"
    );
    assert_eq!(place.dropped(), 0);
}

/// A wall is the only thing that drops a stamp: when every try is solid the
/// stamp is left out and counted.
#[test]
fn a_stamp_with_every_try_in_a_wall_is_dropped() {
    let block = vec![wall(Vec2 { x: 100.0, y: 100.0 }, 400.0)];
    let mut place = FieldPlacement::new(1000.0, 1000.0, &block);
    let got = place.place(
        Vec2 { x: 100.0, y: 100.0 },
        &mut Rng::new(9),
        6.0,
        20.0,
        7.0,
    );
    assert_eq!(got, None);
    assert_eq!(place.dropped(), 1);
}

/// The candidate is clamped into `[radius, size - radius]`, as the bundle does.
#[test]
fn a_stamp_outside_the_canvas_is_clamped_in() {
    let none: Vec<Terrain> = Vec::new();
    let mut place = FieldPlacement::new(400.0, 300.0, &none);
    let radius = 12.0f32;
    let near = place
        .place(
            Vec2 {
                x: -500.0,
                y: -500.0,
            },
            &mut Rng::new(3),
            6.0,
            20.0,
            radius,
        )
        .expect("open canvas");
    assert!(near.x >= radius && near.y >= radius, "{near:?}");
    let far = FieldPlacement::new(400.0, 300.0, &none)
        .place(
            Vec2 {
                x: 4000.0,
                y: 4000.0,
            },
            &mut Rng::new(4),
            6.0,
            20.0,
            radius,
        )
        .expect("open canvas");
    assert!(
        far.x <= 400.0 - radius && far.y <= 300.0 - radius,
        "{far:?}"
    );
}
