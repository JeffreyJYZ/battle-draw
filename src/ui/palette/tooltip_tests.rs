//! Headless tooltip tests: no GUI launch, no focus, no capture.

use crate::ui::palette::brushes_for_tab;

#[test]
fn hovering_a_chip_shows_its_name_and_digit() {
    use crate::app::AppState;
    use crate::ui::layout;
    use crate::ui::theme as t;
    use rune::{Env, Pick, Runtime};
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut rt = Runtime::new(AppState::headless(), crate::app::view, size, Env::default());
    rt.frame(0.0);
    let panel = layout::panel_rect(size);
    let chips = layout::chip_rects(panel, brushes_for_tab(0).len());
    let (x, y) = (
        chips[0][0] + chips[0][2] * 0.5,
        chips[0][1] + chips[0][3] * 0.5,
    );
    rt.pointer_move(x, y);
    for _ in 0..5 {
        rt.frame(1.0 / 60.0);
    }
    let els = rt.elements();
    assert!(
        els.iter().any(|e| e.key.as_deref() == Some("tool-tip")),
        "no tooltip"
    );
    assert!(
        els.iter().any(|e| e.text.as_deref() == Some("Soldier")),
        "name missing"
    );
    assert!(
        els.iter()
            .any(|e| e.text.as_deref().map(|s| s.contains('1')).unwrap_or(false)),
        "digit missing"
    );
    // tooltip takes no pointer
    let tip = els
        .iter()
        .find(|e| e.key.as_deref() == Some("tool-tip"))
        .unwrap();
    let (cx, cy) = (
        tip.rect[0] + tip.rect[2] * 0.5,
        tip.rect[1] + tip.rect[3] * 0.5,
    );
    let hit = rt.element_at_with(cx, cy, Pick::new().interactive(true));
    assert!(
        hit.is_none() || hit.unwrap().key().map(|k| k != "tool-tip").unwrap_or(true),
        "tooltip takes pointer"
    );
}

#[test]
fn tooltip_has_the_reference_border_and_the_eight_pixel_arrow() {
    use crate::app::AppState;
    use crate::ui::layout;
    use crate::ui::theme as t;
    use rune::{Env, Runtime};
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut rt = Runtime::new(AppState::headless(), crate::app::view, size, Env::default());
    rt.frame(0.0);
    let panel = layout::panel_rect(size);
    let chips = layout::chip_rects(panel, brushes_for_tab(0).len());
    rt.pointer_move(
        chips[0][0] + chips[0][2] * 0.5,
        chips[0][1] + chips[0][3] * 0.5,
    );
    for _ in 0..5 {
        rt.frame(1.0 / 60.0);
    }
    let els = rt.elements();
    let border = t::palette().tooltip_border;
    let body = els
        .iter()
        .find(|e| e.key.as_deref() == Some("tool-tip-body"))
        .expect("tooltip body");
    assert_eq!(body.border_color, Some(border), "tooltip body border token");
    let arrow = els
        .iter()
        .find(|e| e.key.as_deref() == Some("tool-tip-arrow"))
        .expect("no rotated tool-tip arrow");
    assert_eq!(arrow.border_color, Some(border), "arrow border token");
    // An unrotated 8x8 square reports 8. The 45-degree turn reports the
    // diamond's 8*sqrt(2) bounding box, so this pins the rotation too.
    let diamond = 8.0 * 2.0_f32.sqrt();
    assert!(
        (arrow.rect[2] - diamond).abs() < 0.01,
        "arrow width {} want {diamond}",
        arrow.rect[2]
    );
    assert!(
        (arrow.rect[3] - diamond).abs() < 0.01,
        "arrow height {} want {diamond}",
        arrow.rect[3]
    );
    let tip = els
        .iter()
        .find(|e| e.key.as_deref() == Some("tool-tip"))
        .expect("tooltip");
    // bottom:-5px puts the unrotated square's top at tip+21; the turn grows
    // its reported box symmetrically about that square's centre.
    let want_y = tip.rect[1] + 21.0 + 4.0 - 4.0 * 2.0_f32.sqrt();
    assert!(
        (arrow.rect[1] - want_y).abs() < 0.01,
        "arrow top {} want {}",
        arrow.rect[1],
        want_y
    );
}

#[test]
fn leaving_a_chip_hides_its_tooltip() {
    use crate::app::AppState;
    use crate::ui::layout;
    use crate::ui::theme as t;
    use rune::{Env, Runtime};
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut rt = Runtime::new(AppState::headless(), crate::app::view, size, Env::default());
    rt.frame(0.0);
    let panel = layout::panel_rect(size);
    let chips = layout::chip_rects(panel, brushes_for_tab(0).len());
    let (x, y) = (
        chips[0][0] + chips[0][2] * 0.5,
        chips[0][1] + chips[0][3] * 0.5,
    );
    rt.pointer_move(x, y);
    for _ in 0..5 {
        rt.frame(1.0 / 60.0);
    }
    // move away
    rt.pointer_move(1000.0, 10.0);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    let els = rt.elements();
    assert!(
        !els.iter()
            .any(|e| e.key.as_deref() == Some("tool-tip") && !e.exiting),
        "tooltip stayed"
    );
}
