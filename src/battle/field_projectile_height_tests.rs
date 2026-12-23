//! The bundle's projectile height law (`c3e6031.pretty.js:28113-28145`): exact
//! lifts, the arrow's pitched direction, and the ground shadow staying put.

use super::*;
use crate::sim::snapshot::SnapProjectile;
use crate::types::Vec2;
use rune::Shape;
use rune::shape::Op;

fn grenade(apex: f32, life: f32, max_life: f32, trail: f32) -> SnapProjectile {
    SnapProjectile {
        pos: Vec2 { x: 300.0, y: 300.0 },
        vel: Vec2 { x: 100.0, y: 0.0 },
        blast: 50.0,
        apex,
        life,
        max_life,
        trail,
        ..SnapProjectile::default()
    }
}

fn drawn(s: &SnapProjectile) -> Shape {
    let snap = Snapshot {
        projectiles: vec![s.clone()],
        ..Snapshot::default()
    };
    let mut sh = Shape::new();
    draw(&mut sh, &snap);
    sh
}

/// Every fill point, with its colour's alpha, from one projectile's shape.
fn fills(sh: &Shape) -> Vec<([f32; 2], f32)> {
    let mut out = Vec::new();
    for op in &sh.ops {
        if let Op::Fill { points, color, .. } = op {
            for p in points {
                out.push((*p, color.a));
            }
        }
    }
    out
}

#[test]
fn the_lifts_are_the_bundle_formulas() {
    // apex 20 at half flight: 4*20*0.5*0.5 = 20, plus 8*0.5 for a live trail.
    assert!((grenade_lift(20.0, 5.0, 10.0, 0.0) - 24.0).abs() < 1e-6);
    // A spent trail adds nothing (`c3:28115`).
    assert!((grenade_lift(20.0, 5.0, 10.0, -1.0) - 20.0).abs() < 1e-6);
    // Arrow: 4*20*0.5*0.5 + 8*0.5.
    assert!((arrow_lift(20.0, 5.0, 10.0) - 24.0).abs() < 1e-6);
    // Both start and land at their own base height.
    assert!((grenade_lift(20.0, 10.0, 10.0, 0.0) - 8.0).abs() < 1e-6);
    assert!((grenade_lift(20.0, 0.0, 10.0, -1.0)).abs() < 1e-6);
}

#[test]
fn the_arrow_pitch_flips_from_climb_to_descent() {
    // At launch c = 0: h = (4*20 - 8)/10 = 7.2, so the drawn vy is -7.2 (up).
    assert!((arrow_pitch(20.0, 10.0, 10.0) - 7.2).abs() < 1e-6);
    // At half flight c = 0.5: h = -0.8, so the drawn vy is 0.8 (down).
    assert!((arrow_pitch(20.0, 5.0, 10.0) + 0.8).abs() < 1e-6);
}

#[test]
fn an_arrow_streak_points_up_then_down() {
    let mut up = grenade(20.0, 10.0, 10.0, -1.0);
    up.blast = 0.0;
    up.kind = ARROW;
    assert!(drawn_vel(&up).y < 0.0, "launch arrow does not climb");
    let mut down = up.clone();
    down.life = 5.0;
    assert!(drawn_vel(&down).y > 0.0, "mid-arc arrow does not descend");
}

#[test]
fn a_grenade_body_lifts_while_its_shadow_stays_on_the_ground() {
    let pts = fills(&drawn(&grenade(20.0, 5.0, 10.0, -1.0)));
    let body: Vec<[f32; 2]> = pts
        .iter()
        .filter(|(_, a)| *a == 1.0)
        .map(|(p, _)| *p)
        .collect();
    let lowest = body.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
    // The body is drawn at y - 20, half a 12 px width each way: 274..286.
    assert!((lowest - 286.0).abs() < 1e-4, "body lowest {lowest}");
    let shadow: Vec<[f32; 2]> = pts
        .iter()
        .filter(|(_, a)| *a < 1.0)
        .map(|(p, _)| *p)
        .collect();
    assert!(!shadow.is_empty(), "no ground shadow");
    for p in shadow {
        assert!((p[1] - 300.0).abs() <= 2.5 + 1e-4, "shadow left the ground");
    }
}

#[test]
fn a_flat_shot_keeps_its_old_streak() {
    let p = SnapProjectile {
        pos: Vec2 { x: 300.0, y: 300.0 },
        vel: Vec2 { x: 100.0, y: 0.0 },
        ..SnapProjectile::default()
    };
    assert_eq!(lift(&p), 0.0, "a plain bullet must not lift");
    let pts = fills(&drawn(&p));
    let lo = pts.iter().map(|(p, _)| p[1]).fold(f32::MAX, f32::min);
    let hi = pts.iter().map(|(p, _)| p[1]).fold(f32::MIN, f32::max);
    // A horizontal 3 px-wide streak plus its round cap: symmetric about 300.
    assert!(
        (lo - 298.5).abs() < 1e-4 && (hi - 301.5).abs() < 1e-4,
        "{lo} {hi}"
    );
}
