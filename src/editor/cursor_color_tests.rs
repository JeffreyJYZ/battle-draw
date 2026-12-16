//! Cursor colour and alpha: the bundle's black 7% disc and black/erase-red 0.8 ring
//! (`docs/reports/2026-12-16-ui-input-audit.md`).

use super::*;

fn ring(c: BrushCursor, diameter: f32, erasing: bool) -> Shape {
    cursor_shape(c, diameter, erasing, NEUTRAL_RING)
}

/// The normal ring is black at element opacity 0.8: the bundle's border is
/// `1.5px solid var(--brush-color,#000)` and `--brush-color` is never assigned (2026-12-16).
#[test]
fn the_normal_ring_is_black_at_0_8() {
    assert_eq!(ring_color(false).hex(), "#000000cc");
    assert_ne!(ring_color(false), ring_color(true));
}

/// The disc is black at 7% for every brush. The bundle declares `background:rgba(0,0,0,.07)`
/// and only replaces it with a brush tint under `@supports color-mix`; `--brush-color` is never
/// assigned anywhere in `1ba73cf.js` (two CSS uses only), so the fallback `#000` always wins.
/// Recorded 2026-12-16; this test used to pin the brush tint.
#[test]
fn the_fill_stays_black_for_every_brush() {
    let c = BrushCursor::at(true, 50.0, 50.0);
    let blue = ring(c, 20.0, false);
    let red = cursor_shape(c, 20.0, false, (0.9, 0.1, 0.1));
    let fill = |sh: &rune::Shape| {
        sh.ops
            .iter()
            .find_map(|op| match op {
                rune::shape::Op::Fill { color, .. } => Some(*color),
                _ => None,
            })
            .expect("no fill")
    };
    for (name, got) in [("blue", fill(&blue)), ("red", fill(&red))] {
        assert_eq!(
            (got.r, got.g, got.b),
            (0.0, 0.0, 0.0),
            "{name} brush tinted the disc"
        );
        assert!(
            (got.a - 0.07).abs() < 1e-6,
            "{name} brush fill alpha {}",
            got.a
        );
    }
    assert_eq!(
        fill(&blue).hex(),
        fill(&red).hex(),
        "two brushes left different discs"
    );
}
