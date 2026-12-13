//! Projectiles draw as streaks along their velocity, not 4x4 squares.

use super::*;
use crate::sim::snapshot::{SnapProjectile, Snapshot};
use crate::types::Vec2;
use rune::shape::Op;

fn extent(s: &Snapshot) -> (f32, f32) {
    let sh = shape(s, &[], 1280.0, 720.0);
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for op in &sh.ops {
        match op {
            Op::Rect { rect, color, .. } => {
                if color.a < 1.0 {
                    continue;
                }
                // Skip the full-canvas background rect.
                if rect[0] == 0.0 && rect[1] == 0.0 && rect[2] >= 1279.0 && rect[3] >= 719.0 {
                    continue;
                }
                x0 = x0.min(rect[0]);
                x1 = x1.max(rect[0] + rect[2]);
                y0 = y0.min(rect[1]);
                y1 = y1.max(rect[1] + rect[3]);
            }
            Op::Fill { points, color, .. } => {
                if color.a < 1.0 {
                    continue;
                }
                for p in points {
                    x0 = x0.min(p[0]);
                    x1 = x1.max(p[0]);
                    y0 = y0.min(p[1]);
                    y1 = y1.max(p[1]);
                }
            }
            Op::FillCompound {
                contours, color, ..
            } => {
                if color.a < 1.0 {
                    continue;
                }
                for c in contours {
                    for p in c {
                        x0 = x0.min(p[0]);
                        x1 = x1.max(p[0]);
                        y0 = y0.min(p[1]);
                        y1 = y1.max(p[1]);
                    }
                }
            }
            Op::Stroke {
                points,
                color,
                width,
                ..
            } => {
                if color.a < 1.0 {
                    continue;
                }
                let h = width * 0.5;
                for p in points {
                    x0 = x0.min(p[0] - h);
                    x1 = x1.max(p[0] + h);
                    y0 = y0.min(p[1] - h);
                    y1 = y1.max(p[1] + h);
                }
            }
            _ => {}
        }
    }
    (x1 - x0, y1 - y0)
}

#[test]
fn a_right_moving_projectile_is_longer_along_than_across() {
    let s = Snapshot {
        projectiles: vec![SnapProjectile {
            pos: Vec2 { x: 300.0, y: 300.0 },
            vel: Vec2 { x: 500.0, y: 0.0 },
            ..SnapProjectile::default()
        }],
        ..Snapshot::default()
    };
    let (w, h) = extent(&s);
    assert!(w > h, "right-moving streak not longer along x: {w} vs {h}");
}

#[test]
fn a_down_moving_projectile_is_longer_along_than_across() {
    let s = Snapshot {
        projectiles: vec![SnapProjectile {
            pos: Vec2 { x: 300.0, y: 300.0 },
            vel: Vec2 { x: 0.0, y: 500.0 },
            ..SnapProjectile::default()
        }],
        ..Snapshot::default()
    };
    let (w, h) = extent(&s);
    assert!(h > w, "down-moving streak not longer along y: {h} vs {w}");
}

#[test]
fn a_grenade_class_projectile_is_larger_than_a_rifle_round() {
    let rifle = Snapshot {
        projectiles: vec![SnapProjectile {
            pos: Vec2 { x: 300.0, y: 300.0 },
            vel: Vec2 { x: 500.0, y: 0.0 },
            ..SnapProjectile::default()
        }],
        ..Snapshot::default()
    };
    let grenade = Snapshot {
        projectiles: vec![SnapProjectile {
            pos: Vec2 { x: 300.0, y: 300.0 },
            vel: Vec2 { x: 200.0, y: 0.0 },
            blast: 50.0,
            ..SnapProjectile::default()
        }],
        ..Snapshot::default()
    };
    let (rw, rh) = extent(&rifle);
    let (gw, gh) = extent(&grenade);
    assert!(
        gw * gh > rw * rh,
        "grenade not larger: {gw}x{gh} vs {rw}x{rh}"
    );
}
