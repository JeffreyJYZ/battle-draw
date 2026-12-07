//! Panning: the reference's `panAt` law, the ring carrying the source position, and the
//! rendered stereo image.

use super::events::Events;
use super::mixer::{Mixer, pan_at};
use super::*;

/// Extracted `0.75 * clamp(2x/width - 1, -1, 1)` (`c3e6031.pretty.js:8498-8501`).
#[test]
fn pan_follows_x_and_clamps() {
    let w = 100.0;
    assert!(pan_at(50.0, w).abs() < 1e-6, "centre is not 0");
    assert!((pan_at(0.0, w) + 0.75).abs() < 1e-6, "left edge");
    assert!((pan_at(100.0, w) - 0.75).abs() < 1e-6, "right edge");
    assert!((pan_at(-50.0, w) + 0.75).abs() < 1e-6, "left clamp");
    assert!((pan_at(250.0, w) - 0.75).abs() < 1e-6, "right clamp");
    // `Math.max(1, width)`: a degenerate width still divides by 1.
    assert!(pan_at(0.5, 0.0).abs() < 1e-6);
}

/// The ring stores the source x and the width it was measured against, and a caller
/// with no position gets the centre.
#[test]
fn the_ring_carries_the_source_x_and_width() {
    let mut e = Events::new();
    let seq = e.written();
    e.emit_at(Sfx::MeleeHit, 1.0, 12.0, 100.0);
    assert_eq!(e.position(seq), Some((12.0, 100.0)));
    e.emit(Sfx::Death, 1.0);
    assert_eq!(e.position(seq + 1), Some((0.5, 1.0)), "centre default");
    assert_eq!(e.position(seq + 2), None, "unwritten slot");
}

fn energy(buf: &[f32], channel: usize) -> f32 {
    buf.iter().skip(channel).step_by(2).map(|s| s * s).sum()
}

fn rendered(x: f32, width: f32) -> (f32, f32) {
    let mut m = Mixer::new();
    let mut e = Events::new();
    e.emit_at(Sfx::MeleeHit, 1.0, x, width);
    e.drain_into(&mut m);
    let mut buf = vec![0.0f32; 2048];
    m.render(&mut buf);
    (energy(&buf, 0), energy(&buf, 1))
}

/// A left source renders left-heavy, a right source right-heavy, and the centre is even.
#[test]
fn rendered_energy_follows_pan() {
    let (left, right) = rendered(0.0, 100.0);
    assert!(left > right * 4.0, "left source: L {left} R {right}");
    let (left, right) = rendered(100.0, 100.0);
    assert!(right > left * 4.0, "right source: L {left} R {right}");
    let (left, right) = rendered(50.0, 100.0);
    assert!(
        (left - right).abs() < left * 0.05,
        "centre: L {left} R {right}"
    );
}
