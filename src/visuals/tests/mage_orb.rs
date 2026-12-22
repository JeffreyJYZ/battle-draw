//! The Mage's orb: the shape-21 branch's glow, flare star and white glint
//! (`c3e6031.pretty.js:22213`), and the spell tints of its `more.w` (`:24223`).
//!
//! `flare = max(raise, pose.y)`: the star shows above `0.05` at `0.4 + 0.4 * flare`,
//! spinning `u_time * 6`; the glow is always there at `0.48 + 0.1 * sin(u_time * 4)`.

use super::layers_fixture::{draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::mage_orb::{
    self, ORB_DEFAULT, ORB_R, STAFF_REST, STAR_INNER, STAR_R, orb_center, orb_tint, star_points,
    star_radius,
};
use crate::visuals::*;

const MAGE: u32 = 18;
const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// `quad / 6`, the 26-point draw's body radius.
const R: f32 = 26.0 / 6.0;

fn has(sh: &rune::Shape, c: (f32, f32, f32)) -> bool {
    fills(sh)
        .iter()
        .any(|(col, _)| same((col.r, col.g, col.b), c))
}

fn points_of(sh: &rune::Shape, c: (f32, f32, f32)) -> Vec<[f32; 2]> {
    fills(sh)
        .into_iter()
        .find(|(col, _)| same((col.r, col.g, col.b), c))
        .map(|(_, p)| p)
        .unwrap_or_else(|| panic!("no fill of {c:?}"))
}

/// The farthest a fill's points sit from the orb's centre in the drawn frame.
fn reach(sh: &rune::Shape, c: (f32, f32, f32), m: &Motion) -> f32 {
    let o = orb_center(m);
    let at = [AT.x + o[0] * R, AT.y + o[1] * R];
    points_of(sh, c)
        .iter()
        .map(|p| (p[0] - at[0]).hypot(p[1] - at[1]))
        .fold(0.0f32, f32::max)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn mage(m: Motion) -> rune::Shape {
    draw_moved(MAGE, AT, 26.0, Step::Left, m)
}

#[test]
fn the_orb_centre_is_the_staff_turned_from_rest() {
    let o = orb_center(&Motion::REST);
    assert!(
        close(o[0], 1.029) && close(o[1], -2.6812),
        "rest orb {o:?}, want the extracted [1.029, -2.6812]"
    );
    // raise 1: -1.45 + 0.4; the orb rides (cos a, sin a) * 1.9 from HAND + (0.25, 0).
    let m = Motion {
        raise: 1.0,
        ..Motion::REST
    };
    let a = STAFF_REST + 0.4;
    let want = [0.8 + a.cos() * 1.9, -0.795 + a.sin() * 1.9];
    let o = orb_center(&m);
    assert!(close(o[0], want[0]) && close(o[1], want[1]), "orb {o:?}");
}

#[test]
fn the_flare_is_the_larger_of_raise_and_attack() {
    let at = |raise: f32, attack: f32| {
        mage_orb::flare(&Motion {
            raise,
            attack,
            ..Motion::REST
        })
    };
    assert_eq!(at(0.0, 0.0), 0.0);
    assert_eq!(at(0.5, 0.25), 0.5);
    assert_eq!(at(0.1, 0.9), 0.9);
    // The star's radius is 0.4 + 0.4 * flare.
    let m = Motion {
        attack: 0.5,
        ..Motion::REST
    };
    assert!(close(star_radius(&m), STAR_R + 0.2));
}

#[test]
fn the_orb_takes_each_spells_tint() {
    assert_eq!(orb_tint(0), ORB_DEFAULT);
    assert_eq!(orb_tint(1), (1.0, 0.42, 1.0));
    assert_eq!(orb_tint(2), (0.5, 0.85, 1.0));
    assert_eq!(orb_tint(3), (0.45, 1.0, 0.3));
    assert_eq!(orb_tint(4), ORB_DEFAULT);
}

#[test]
fn the_glow_is_always_drawn_and_swings_with_time() {
    let glow = mage_orb::mix_white(ORB_DEFAULT, 0.7);
    let rest = mage(Motion::REST);
    assert!(has(&rest, glow), "no glow at rest");
    let want = (0.48 + 0.1 * (0.0f32 * 4.0).sin()) * R;
    assert!(
        (reach(&rest, glow, &Motion::REST) - want).abs() < 1e-3,
        "glow radius {}",
        reach(&rest, glow, &Motion::REST)
    );
    let later = mage(Motion {
        time: std::f32::consts::FRAC_PI_2 / 4.0,
        ..Motion::REST
    });
    let o = orb_center(&Motion::REST);
    let at = [AT.x + o[0] * R, AT.y + o[1] * R];
    let far = |sh: &rune::Shape| {
        points_of(sh, glow)
            .iter()
            .map(|p| (p[0] - at[0]).hypot(p[1] - at[1]))
            .fold(0.0f32, f32::max)
    };
    assert!(
        (far(&later) - 0.58 * R).abs() < 1e-3,
        "glow did not swing to its top: {}",
        far(&later)
    );
}

#[test]
fn the_star_shows_only_past_the_flare_threshold() {
    let star = mage_orb::mix_white(ORB_DEFAULT, 0.35);
    assert!(!has(&mage(Motion::REST), star), "star at rest");
    let hit = mage(Motion {
        attack: 1.0,
        ..Motion::REST
    });
    assert!(has(&hit, star), "no star at full attack");
    let want = (STAR_R + 0.4) * R;
    assert!(
        (reach(
            &hit,
            star,
            &Motion {
                attack: 1.0,
                ..Motion::REST
            }
        ) - want)
            .abs()
            < 1e-3,
        "star radius {}",
        reach(
            &hit,
            star,
            &Motion {
                attack: 1.0,
                ..Motion::REST
            }
        )
    );
}

#[test]
fn the_star_has_five_tips_at_the_shaders_angle() {
    // At turn 0 the first tip is at +y (the shader's `p.y -= r`), and the inner vertices
    // sit at exactly half the outer radius.
    let pts = star_points([0.0, 0.0], 1.0, STAR_INNER, 0.0);
    assert_eq!(pts.len(), 10);
    assert!(
        close(pts[0][0], 0.0) && close(pts[0][1], 1.0),
        "tip {:?}",
        pts[0]
    );
    let inner = 1.0f32.hypot(0.0) * STAR_INNER;
    let d = pts[1][0].hypot(pts[1][1]);
    assert!(close(d, inner), "inner radius {d}, want {inner}");
    // A quarter turn of the frame rotates every point by it.
    let turned = star_points([0.0, 0.0], 1.0, STAR_INNER, std::f32::consts::FRAC_PI_2);
    assert!(
        close(turned[0][0], -1.0) && close(turned[0][1], 0.0),
        "{:?}",
        turned[0]
    );
}

#[test]
fn the_orb_and_glint_are_drawn_at_the_orb() {
    let sh = mage(Motion::REST);
    let orb = fills(&sh)
        .into_iter()
        .filter(|(c, _)| same((c.r, c.g, c.b), ORB_DEFAULT))
        .count();
    assert!(orb >= 2, "the orb layer and its repaint: {orb}");
    let white = (1.0, 1.0, 1.0);
    assert!(has(&sh, white), "no white glint");
    assert!(
        reach(&sh, white, &Motion::REST) < (ORB_R + 0.2) * R,
        "the glint left the orb"
    );
}
