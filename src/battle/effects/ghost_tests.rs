//! Ghost timing, the highlight, the hat handout and the wavy hem: the `v_shape == 16` sprite's
//! placement over its life (`c3e6031.pretty.js:22209`, `:27198-27246`).

use super::draw::pop_shape;
use super::ghost::{hem, highlight, pose, sheet};
use super::headgear;
use super::place::Frame;
use super::*;

/// The ghost waits `0.35 s`, then rises: `k = 10*size*w^1.6` over a `1.2 s` window
/// (`:27220-27233`), centred `1.3 * size` over the death point.
#[test]
fn the_ghost_waits_its_delay_then_rises() {
    assert!(pose(GHOST_DELAY - 0.01, 300.0, 300.0, 8.0, 0.0, 0).is_none());
    let birth = pose(GHOST_DELAY, 300.0, 300.0, 8.0, 0.0, 0).expect("no ghost at its delay");
    assert_eq!(birth.alpha, 0.0, "the ghost starts visible");
    assert_close(birth.frame.cy, 300.0 - GHOST_LIFT * 8.0);
    let mid = pose(1.0, 300.0, 300.0, 8.0, 0.0, 0).expect("no ghost at 1.0 s");
    assert_close(mid.frame.cy, 259.604_13);
    assert!(mid.frame.cy < birth.frame.cy, "the ghost did not rise");
    let end = pose(GHOST_DELAY + GHOST_SPAN, 300.0, 300.0, 8.0, 0.0, 0).expect("no ghost at 1.2");
    assert_eq!(end.alpha, 0.0, "the ghost outlived its fade");
}

/// The ghost's own window is `0.35 .. 1.55 s` (`y = h - 0.35`, `y > 1.2` at `:27220-27221`), so
/// it is **visible at 1.2 s**, past the body's `1.1 s` corpse window, and gone after `1.55 s`.
///
/// This is the correction the port needed: clipping the ghost at the body's `1.1 s` cut its fade
/// short at `w = (1.1 - 0.35)/1.2 = 0.625`, where the reference still has most of a fade to run.
#[test]
fn the_ghost_outlives_the_body_and_fades_to_one() {
    let visible = pose(1.2, 300.0, 300.0, 8.0, 0.0, 0).expect("no ghost at 1.2 s");
    assert!(visible.alpha > 0.0, "the ghost was gone at 1.2 s");
    // `w = (1.2 - 0.35)/1.2 = 0.7083`, still inside the fade that starts at `w = 0.55`.
    assert!(
        visible.alpha < GHOST_ALPHA,
        "the ghost had not begun to fade at 1.2 s"
    );
    let at_body_end = pose(POP_TTL, 300.0, 300.0, 8.0, 0.0, 0).expect("no ghost at the body's end");
    assert!(at_body_end.alpha > 0.0, "the body's window ended the ghost");
    assert!(
        pose(GHOST_DELAY + GHOST_SPAN + 1e-3, 300.0, 300.0, 8.0, 0.0, 0).is_none(),
        "the ghost outlived 1.55 s"
    );
    // `w` reaches `1` exactly at the window's end, which is where the fade is zero.
    let last = pose(GHOST_DELAY + GHOST_SPAN - 1e-4, 300.0, 300.0, 8.0, 0.0, 0);
    let last = last.expect("no ghost just inside its window");
    assert!(last.alpha < 1e-3, "the ghost was still bright at its end");
}

/// The body's window is unchanged: `1.1 s` life, full to `0.75 s`, gone over the last `0.35 s`
/// (`:27206`, `:27634-27636`).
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

/// The highlight is the shader's own ellipse: `max(sdEllipse(rot(g-(-0.45,-0.62), 0.3),
/// (0.15,0.28)), sheet + OL)`, so it is centred at `(-0.45, -0.62)` and **turned** by `rot`'s
/// `-0.3`, which is what makes it a highlight rather than a second eye (`:22209`).
#[test]
fn the_highlight_is_present_and_rotated() {
    let f = Frame {
        cx: 0.0,
        cy: 0.0,
        sx: 100.0,
        sy: 100.0,
        angle: 0.0,
        offset: (0.0, 0.0),
    };
    let pts = highlight(&f, 1.0);
    assert_eq!(pts.len(), 16, "the highlight lost its contour");
    // Its middle sits at the shader's own centre.
    let mx = pts.iter().map(|p| p[0]).sum::<f32>() / pts.len() as f32;
    let my = pts.iter().map(|p| p[1]).sum::<f32>() / pts.len() as f32;
    assert!((mx - -45.0).abs() < 1.0, "highlight x {mx} != -45");
    assert!((my - -62.0).abs() < 1.0, "highlight y {my} != -62");
    // It is rotated: the ellipse's own axes are not the quad's. A `0.15`-by-`0.28` ellipse turned
    // by 0.3 radians has its extreme x at cos(0.3)*7.5 + sin(0.3)*14 px, not at 7.5.
    let widest = pts.iter().map(|p| (p[0] - mx).abs()).fold(0.0f32, f32::max);
    let unturned = 0.15 * 100.0;
    assert!(
        widest > unturned + 0.5,
        "the highlight is not rotated: half-width {widest} vs {unturned}"
    );
    // A true ellipse has its two extreme radii along orthogonal axes; a turned one separates the
    // points of maximum x and maximum y, which an axis-aligned one would not.
    let left = pts
        .iter()
        .min_by(|a, b| a[0].total_cmp(&b[0]))
        .expect("empty");
    let top = pts
        .iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .expect("empty");
    assert!(
        (left[1] - top[1]).abs() > 1.0,
        "the highlight's axes are still the quad's"
    );
}

/// The sheet is the shader's `max(min(ellipse, box), g.y - hem)` (`:22209`) and its hem is
/// `0.78 + 0.1*sin(9x - 10t)`: it never leaves its band, it varies across the sheet, and half a
/// temporal period mirrors it about the base line.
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
    let f = Frame {
        cx: 0.0,
        cy: 0.0,
        sx: 10.0,
        sy: 10.0,
        angle: 0.0,
        offset: (0.0, 0.0),
    };
    let pts = sheet(&f, 1.0, 0.0);
    assert!(pts.len() > 20, "the sheet lost its hem");
    // Every hem point sits inside the band, in the sheet's own units.
    let lowest = pts[15..]
        .iter()
        .map(|p| p[1] / 10.0)
        .fold(f32::MIN, f32::max);
    assert!(
        lowest <= HEM_BASE + HEM_AMP + 1e-4,
        "the hem fell below its band"
    );
}

/// The hat is handed off with the ghost and carries the hatless bit (`:27239`). The knock-off
/// case is used here; re-recorded 2026-12-16 with the hat arm.
#[test]
fn the_ghost_wears_the_hat_it_died_in() {
    let hatted = pose(1.0, 0.0, 0.0, 8.0, 0.0, headgear::kind_of(0, 0.0, false)).expect("no ghost");
    let bare = pose(1.0, 0.0, 0.0, 8.0, 0.0, headgear::kind_of(0, 0.0, true)).expect("no ghost");
    assert!(headgear::Hat::of_kind(hatted.kind).gear.is_some());
    assert!(headgear::Hat::of_kind(bare.kind).gear.is_none());
}

fn assert_close(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-4, "{got} != {want}");
}
