//! The history pair's three looks, read off the painted shapes and the presented elements:
//! a live button wears the full ink, the live ring and the stepper's pale fill; a disabled
//! one wears exactly the top strip's inert ink and ring. Measured from what paints, never
//! from the enabled flag alone.

use crate::app::AppState;
use crate::ui::palette;
use crate::ui::theme as t;
use crate::ui::topbar::{BarMode, button_ink, button_ring};
use rune::color::srgb_encode;
use rune::{Color, Env, Runtime};

const V: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);
/// How much darker, in sRGB luminance bytes, a live glyph's ink must paint than a disabled
/// one's. The tokens sit 74 apart (#3f4247 against #8c8c8c); 40 leaves headroom for encoding.
const ENABLED_INK_MARGIN: i32 = 40;

fn runtime(state: AppState) -> Runtime<AppState> {
    let mut rt = Runtime::new(state, crate::app::view, V, Env::default());
    rt.frame(0.0);
    rt
}

fn state_with_history() -> AppState {
    let mut s = AppState::headless();
    s.editor
        .plan_push(crate::app::stroke(0, 200.0, 420.0, 320.0));
    s
}

fn presented(rt: &Runtime<AppState>, key: &str) -> (Color, Option<Color>) {
    let e = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"));
    (e.fill, e.border_color)
}

fn byte(lin: f32) -> i32 {
    (srgb_encode(lin) * 255.0).round() as i32
}

fn luminance(c: Color) -> i32 {
    let r = byte(c.r);
    let g = byte(c.g);
    let b = byte(c.b);
    (2126 * r + 7152 * g + 722 * b) / 10000
}

/// Every stroke colour the painted glyph shape carries.
fn glyph_inks(redo: bool, enabled: bool) -> Vec<Color> {
    palette::history_shape(redo, palette::history_ink(enabled))
        .ops
        .iter()
        .filter_map(|op| match op {
            rune::shape::Op::Stroke { color, .. } => Some(*color),
            _ => None,
        })
        .collect()
}

#[test]
fn painted_glyph_ink_is_full_when_history_is_live_and_muted_when_it_is_empty() {
    let p = t::palette();
    for redo in [false, true] {
        let live = glyph_inks(redo, true);
        assert!(
            !live.is_empty(),
            "a live glyph paints nothing (redo={redo})"
        );
        assert!(
            live.iter().all(|c| *c == p.icon),
            "a live glyph's strokes are not the full icon ink (redo={redo})"
        );
        let dead = glyph_inks(redo, false);
        assert!(
            dead.iter().all(|c| *c == p.ink_muted),
            "a disabled glyph's strokes are not the muted ink (redo={redo})"
        );
        assert!(
            luminance(p.ink_muted) - luminance(p.icon) >= ENABLED_INK_MARGIN,
            "enabled ink is not clearly darker than disabled ink"
        );
    }

    // Through the real view: with a stroke recorded, undo presents live and redo disabled;
    // with history empty, both present disabled. Read off the presented fill and ring.
    let rt = runtime(state_with_history());
    let (undo_fill, undo_ring) = presented(&rt, "history-undo");
    let (redo_fill, redo_ring) = presented(&rt, "history-redo");
    assert_eq!(undo_fill, p.chip_selected, "live undo lacks the live fill");
    assert_eq!(undo_ring, Some(p.hairline), "live undo lacks the live ring");
    assert_eq!(redo_fill, Color::WHITE, "disabled redo wears a live fill");
    assert_eq!(
        redo_ring,
        Some(p.hairline.alpha(0.5)),
        "disabled redo keeps the live ring"
    );

    let rt = runtime(AppState::headless());
    for key in ["history-undo", "history-redo"] {
        let (fill, ring) = presented(&rt, key);
        assert_eq!(fill, Color::WHITE, "{key} paints live with empty history");
        assert_eq!(
            ring,
            Some(p.hairline.alpha(0.5)),
            "{key} keeps the live ring with empty history"
        );
    }
}

#[test]
fn history_disabled_matches_the_strip_disabled_ring_and_ink() {
    // The strip's inert editor control is its two-bar mark; history's disabled look must be
    // that same look, token for token, or the palette has invented a second "disabled".
    assert_eq!(
        palette::history_ink(false),
        button_ink(BarMode::Editor, "bars"),
        "history's disabled ink is not the strip's disabled ink"
    );
    assert_eq!(
        palette::history_ring(false),
        button_ring(BarMode::Editor, "bars"),
        "history's disabled ring is not the strip's disabled ring"
    );
    assert_eq!(
        palette::history_ring(true),
        button_ring(BarMode::Editor, "erase"),
        "a live history ring is not the strip's live ring"
    );

    // Presented side by side in one frame, the disabled pair and the inert strip button
    // carry the identical ring colour.
    let rt = runtime(AppState::headless());
    let (_, hist_ring) = presented(&rt, "history-undo");
    let (_, strip_ring) = presented(&rt, "icon-bars");
    assert_eq!(
        hist_ring, strip_ring,
        "presented disabled rings disagree in hue or value"
    );
}
