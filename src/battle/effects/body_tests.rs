//! The falling body: `writeBody`'s own window and animation (`c3e6031.pretty.js:27603-27707`).
//!
//! The point of the port is that ages `0..0.35 s` are no longer blank: the bundle draws the body
//! from the moment of death and only adds a ghost at `0.35 s` (`:27212-27221`).

use super::POP_TTL;
use super::body::{BEAN_LIFT, BEAST_BRUSHES, Body, FALL_TIME, SETTLE, TIP, TIP_BEAST, fade, pose};
use super::ghost;

const SOLDIER: u32 = 0;
const GIANT: u32 = 19;
const SLIME: u32 = 17;

fn at(age: f32) -> Option<Body> {
    pose(age, 300.0, 300.0, 8.0, 0.0, SOLDIER)
}

/// The body exists from the very first frame, through the whole ghost delay, and up to its own
/// `1.1 s` window (`:27206`, `Zt` at `:25037`).
#[test]
fn the_body_is_drawn_before_the_ghost_starts() {
    assert!(at(0.0).is_some(), "nothing at the moment of death");
    assert!(at(0.1).is_some(), "nothing at 0.1 s");
    assert!(at(0.34).is_some(), "nothing just before the ghost");
    assert!(
        ghost::pose(0.34, 300.0, 300.0, 8.0, 0.0, SOLDIER).is_none(),
        "the ghost started before the body handed off"
    );
    assert!(at(0.35).is_some(), "the body stopped handing off");
    assert!(at(POP_TTL - 0.01).is_some(), "the body left before 1.1 s");
}

/// And it is gone at and past its own window: the ghost owns the rest.
#[test]
fn the_body_is_gone_after_its_window() {
    assert!(at(POP_TTL).is_none(), "the body outlived 1.1 s");
    assert!(at(1.4).is_none(), "the body outlived 1.1 s");
    assert!(at(-0.01).is_none(), "the body drew before the death");
}

/// The topple is the bundle's own curve: `R = min(1, e/0.24)`, `L = R^2`, tipped
/// `1.45 * fall * L` (`:27615-27618`, `:27651`).
#[test]
fn the_body_topples_over_the_extracted_fall_time() {
    let birth = at(0.0).expect("no body at birth");
    assert_eq!(birth.frame.angle, 0.0, "the body fell at once");
    let mid = at(FALL_TIME / 2.0).expect("no body at half the fall");
    let want = TIP * 0.25;
    assert!(
        (mid.frame.angle - want).abs() < 1e-5,
        "tip {} != {want}",
        mid.frame.angle
    );
    let over = at(FALL_TIME).expect("no body at the fall's end");
    assert!(
        (over.frame.angle - TIP).abs() < 1e-5,
        "tip {} != {TIP}",
        over.frame.angle
    );
    // Past the fall the tip stays put: `L` is clamped by `min(1, ..)`.
    let later = at(FALL_TIME + SETTLE * 2.0).expect("no body after the fall");
    assert!(
        (later.frame.angle - TIP).abs() < 1e-5,
        "the tip kept turning"
    );
}

/// The settling bounce is `sin(PI*n/Vt)*(1 - n/Vt)` over `Vt = 0.16 s` (`:27620-27622`): zero at
/// both ends of its window and positive inside it.
#[test]
fn the_body_settles_and_comes_to_rest() {
    let t = FALL_TIME;
    let end = at(t + SETTLE).expect("no body at the settle's end");
    let start = at(t).expect("no body at the fall's end");
    assert!(
        (end.frame.sx - start.frame.sx).abs() < 1e-5,
        "the squash outlived its window"
    );
    let inside = at(t + SETTLE / 2.0).expect("no body mid-settle");
    assert!(inside.frame.sx > start.frame.sx, "the body never squashed");
}

/// A body faces the way it fell: `facing` is this sim's nearest field to the bundle's `fall[i]`.
#[test]
fn the_body_falls_the_way_it_faces() {
    let right = pose(0.2, 300.0, 300.0, 8.0, 0.0, SOLDIER).expect("no body");
    let left = pose(0.2, 300.0, 300.0, 8.0, std::f32::consts::PI, SOLDIER).expect("no body");
    assert!(right.frame.angle > 0.0, "facing +x did not fall right");
    assert!(left.frame.angle < 0.0, "facing -x did not fall left");
}

/// The brushes the bundle's `be()` calls four-legged barely turn (`:27637`, `:27649`), and a
/// slime squashes instead (`:27644-27647`).
#[test]
fn beasts_and_slimes_fall_their_own_way() {
    for brush in BEAST_BRUSHES {
        let b = pose(0.2, 0.0, 0.0, 8.0, 0.0, brush).expect("no beast body");
        assert!(
            b.frame.angle <= TIP_BEAST + 1e-6,
            "brush {brush} toppled like a humanoid"
        );
    }
    let slime = pose(0.2, 0.0, 0.0, 8.0, 0.0, SLIME).expect("no slime body");
    assert_eq!(slime.frame.angle, 0.0, "a slime toppled");
    // `z = 1 - 0.7L + 0.15P` shrinks its height while `D = 1 + 0.6L` widens it (`:27645-27646`).
    assert!(
        slime.frame.sx > slime.frame.sy * 2.0,
        "a slime did not squash flat"
    );
}

/// The fade is the bundle's product `(1 - max(0,(e-0.75)/0.35)) * (0.3 + 0.7*H)`
/// (`c3:27634-27636`). At `e = 0.9` the timing factor is `0.5714`: a fresh body keeps that, H=0.5
/// drops it to `0.3714` and H=0 to `0.1714`, a 0.4 alpha gap at the end of the fade.
#[test]
fn the_fade_is_scaled_by_the_remaining_meat_fraction() {
    let age = 0.9;
    let timing = 1.0 - (age - super::POP_FADE_FROM) / super::POP_FADE;
    let want = |h: f32| timing * (0.3 + 0.7 * h);
    assert!(
        (fade(age, 1.0) - want(1.0)).abs() < 1e-5,
        "a fresh body faded"
    );
    assert!((fade(age, 0.5) - want(0.5)).abs() < 1e-5, "H=0.5 is wrong");
    assert!((fade(age, 0.0) - want(0.0)).abs() < 1e-5, "H=0 is wrong");
    assert!(
        (want(1.0) - want(0.0) - 0.4).abs() < 1e-5,
        "the measured end-of-fade gap is not 0.4"
    );
}

/// The meat factor only scales; it never extends or shortens the body's own window. An eaten body
/// is still gone at `1.1 s`, and a fresh one still holds full alpha through `0.75 s`.
#[test]
fn the_meat_factor_keeps_the_timing_window() {
    assert_eq!(
        fade(0.4, 0.0),
        0.3,
        "an eaten body should still hold at 0.3"
    );
    assert_eq!(fade(0.75, 1.0), 1.0, "a fresh body lost alpha early");
    assert_eq!(
        fade(super::POP_TTL, 1.0),
        0.0,
        "a fresh body outlived 1.1 s"
    );
    assert_eq!(fade(-0.1, 0.5), 0.65, "a body drew before death");
}

/// A giant takes `1.6` times as long to fall (`:27615`), so at any instant it has tipped less and
/// hangs higher than a soldier would.
#[test]
fn a_giant_falls_slower_than_a_soldier() {
    let soldier = at(FALL_TIME / 2.0).expect("no soldier");
    let giant = pose(FALL_TIME / 2.0, 300.0, 300.0, 8.0, 0.0, GIANT).expect("no giant");
    assert!(
        giant.frame.angle.abs() < soldier.frame.angle.abs(),
        "the giant fell as fast as a soldier"
    );
    // Tipping swings the body about its feet, so hanging higher is what "not yet fallen" means.
    assert!(
        giant.frame.cy < soldier.frame.cy,
        "the giant had already sunk as far as a soldier"
    );
}

/// The quad is the living unit's own: `3*r` across, `2*r` up, centred `BEAN_LIFT` radii over the
/// feet (`:27693-27694`, `zt` at `:25019`).
#[test]
fn the_body_uses_the_unit_quad() {
    let b = at(0.0).expect("no body");
    assert!((b.frame.sx - 24.0).abs() < 1e-5, "quad across drifted");
    assert!((b.frame.sy - 16.0).abs() < 1e-5, "quad up drifted");
    assert!(
        (b.frame.cy - (300.0 - BEAN_LIFT * 8.0)).abs() < 1e-4,
        "the body is not BEAN_LIFT over its feet"
    );
    assert_eq!(
        b.frame.offset,
        (0.0, BEAN_LIFT),
        "the reading's frame drifted"
    );
}
