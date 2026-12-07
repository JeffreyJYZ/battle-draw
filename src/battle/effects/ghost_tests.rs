//! Ghost timing and the wavy hem: the `v_shape == 16` sprite's placement over its life.

use super::draw::pop_shape;
use super::ghost::{hem, pose};
use super::*;

/// The ghost waits `0.35 s`, then rises: `k = 10*size*w^1.6` over a `1.2 s` window
/// (`c3e6031.pretty.js:27220-27233`), centred `1.3 * size` over the death point.
#[test]
fn the_ghost_waits_its_delay_then_rises() {
    assert!(pose(GHOST_DELAY - 0.01, 300.0, 300.0, 8.0, 0.0).is_none());
    let birth = pose(GHOST_DELAY, 300.0, 300.0, 8.0, 0.0).expect("no ghost at its delay");
    assert_eq!(birth.alpha, 0.0, "the ghost starts visible");
    assert_close(birth.cy, 300.0 - GHOST_LIFT * 8.0);
    let mid = pose(1.0, 300.0, 300.0, 8.0, 0.0).expect("no ghost at 1.0 s");
    assert_close(mid.cy, 259.604137);
    assert!(mid.cy < birth.cy, "the ghost did not rise");
    let end = pose(GHOST_DELAY + GHOST_SPAN, 300.0, 300.0, 8.0, 0.0).expect("no ghost at its end");
    assert_eq!(end.alpha, 0.0, "the ghost outlived its fade");
}

/// The body window stays extracted: `1.1 s` life, full to `0.75 s`, gone over the last
/// `0.35 s` (`:27206`, `:27634-27636`).
#[test]
fn the_corpse_holds_then_fades_over_the_extracted_times() {
    assert_eq!(POP_TTL, 1.1, "body life drifted from the bundle");
    assert_eq!(POP_FADE_FROM, 0.75);
    assert_eq!(POP_FADE, 0.35);
    let (_, a0) = pop_shape(0.0, POP_TTL);
    let (_, a_hold) = pop_shape(POP_FADE_FROM, POP_TTL);
    let (_, a_mid) = pop_shape(POP_FADE_FROM + POP_FADE / 2.0, POP_TTL);
    let (_, a_end) = pop_shape(POP_TTL, POP_TTL);
    assert_eq!(a0, 1.0, "not full at birth");
    assert_eq!(a_hold, 1.0, "fade started before 0.75 s");
    assert!(a_mid < 1.0 && a_mid > 0.0, "no fade over the 0.35 s window");
    assert_eq!(a_end, 0.0, "not gone by 1.1 s");
}

/// The hem (`:22209`) is `0.78 + 0.1*sin(9x - 10t)`: it never leaves the band, it varies
/// across the sheet, and half a temporal period mirrors it about the base line.
#[test]
fn the_hem_waves_with_time_and_across_the_sheet() {
    assert_close(hem(0.0, 0.0), HEM_BASE);
    let a = hem(0.3, 1.0) - HEM_BASE;
    let b = hem(0.3, 1.0 + std::f32::consts::PI / HEM_RATE) - HEM_BASE;
    assert!((a + b).abs() < 1e-5, "hem did not run a half period");
    assert!(a.abs() <= HEM_AMP + 1e-6);
    assert!(
        (hem(0.0, 0.0) - hem(0.5, 0.0)).abs() > 1e-3,
        "hem flat across the sheet"
    );
}

fn assert_close(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-4, "{got} != {want}");
}
