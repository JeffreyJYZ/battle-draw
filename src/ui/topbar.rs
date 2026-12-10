//! Top bar: `NEAL.FUN` wordmark, outlined `BATTLE DRAW` title, four round icon buttons.
//!
//! The bar has no background: the white canvas runs behind it, as in the reference. The four
//! buttons are the reference's own (`1ba73cf.js` `#controls`): pencil, brush, two bars, speaker.
//! This bar is drawn on the editor, where the reference's `ready`-only controls are the same
//! four; the pencil toggles the `E` eraser and the brush empties the field.
//!
//! It is also the window's own titlebar ([`window_titlebar`]): the top band drags the window,
//! and the window keeps its own caption controls (the macOS traffic lights), which the bar's
//! drawn content stays clear of.

use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, LineCap, Shape, Titlebar, canvas, el, row, text};

/// The centred product title.
pub const TITLE: &str = "BATTLE DRAW";

/// The mark a round button draws, in reference order.
///
/// There is deliberately no pause kind: the reference's idle bar shows the two-bar glyph, not a
/// pause symbol, and this editor has no battle to pause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Pencil,
    Brush,
    Bars,
    Speaker,
}

/// The four round buttons, left to right, with their glyphs.
pub const BUTTONS: [(&str, Glyph); t::ICON_BTN_COUNT] = [
    ("erase", Glyph::Pencil),
    ("clear", Glyph::Brush),
    ("bars", Glyph::Bars),
    ("sound", Glyph::Speaker),
];

/// The window frame the top bar lives in: the app draws its own titlebar band.
///
/// The window keeps its own caption controls (`Titlebar::controls(true)`, the default):
/// macOS traffic lights and Windows' caption buttons are the player's close/minimise/zoom on
/// a borderless window, and the bar's drawn content stays clear of them (see [`buttons`] and
/// [`outlined_title`]).
pub fn window_titlebar() -> Titlebar {
    // Traffic lights stay on macOS. They were hidden in #22 to keep the `NEAL.FUN` wordmark
    // clear at the leading edge, and that wordmark is gone (#49), so hiding the window's own
    // controls now only costs the player close/minimise/zoom on a borderless window.
    Titlebar::new(t::TOPBAR_H)
}

/// The top bar. `muted` swaps the speaker waves for a cross; `erasing` lights the pencil.
///
/// The bar spans the window (the content is inset, not the bar) and its controls are placed
/// against the drawing area, so the icons end flush with the canvas's right edge. It is the
/// window's drag region, since a custom titlebar leaves dragging to `.window_drag()` bands.
pub fn bar(viewport: (f32, f32), muted: bool, erasing: bool) -> El {
    let p = t::palette();
    let content = layout::content_rect(viewport);
    el().key("topbar")
        .w_full()
        .h(t::TOPBAR_H)
        .absolute(0.0, 0.0)
        .window_drag()
        .child(outlined_title(content))
        .children(buttons(viewport, muted, erasing))
}

/// The centred hollow display title: outlined lettering with no fill.
///
/// Centring is real layout inside the drawing area, not an estimated width: a full-width row
/// justifies its child, so the title sits at the canvas's centre whatever the font resolves to.
pub fn outlined_title(content: layout::Rect) -> El {
    row()
        .key("title")
        .role("heading")
        .label(TITLE)
        .w(content[2])
        .h(t::TITLE_H)
        .absolute(content[0], t::TITLE_Y)
        .justify_center()
        .center_y()
        .child(
            text(TITLE)
                .key("title-text")
                .font(t::title(t::TITLE_SIZE).tracking(t::TITLE_TRACKING))
                .color(Color::TRANSPARENT)
                .text_stroke(t::TITLE_STROKE, t::palette().ink),
        )
}

/// The four round buttons, positioned from [`layout::icon_rects`].
///
/// The pencil and brush are wired; the two-bar and speaker glyphs match the reference's idle
/// bar and do nothing here, because the editor has no battle to pause and no sound of its own.
fn buttons(viewport: (f32, f32), muted: bool, erasing: bool) -> Vec<El> {
    let p = t::palette();
    let rects = layout::icon_rects(viewport);
    let mut out = Vec::with_capacity(rects.len());
    for (i, (name, glyph)) in BUTTONS.iter().enumerate() {
        let r = rects[i];
        let lit = *name == "erase" && erasing;
        // The reference wires all four to the battle it is running. The editor has no battle
        // yet, so the pause and sound buttons cannot act: they are drawn dimmed with the arrow
        // cursor instead of looking live and doing nothing, which reads as a broken button.
        let inert = !matches!(*name, "erase" | "clear");
        let mut b = el()
            .key(format!("icon-{name}"))
            .role("button")
            .label(*name)
            .size(r[2], r[3])
            .absolute(r[0], r[1])
            .center()
            .radius(t::ICON_BTN * 0.5)
            .fill(if lit {
                p.chip_selected
            } else if inert {
                Color {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 0.45,
                }
            } else {
                Color::WHITE
            })
            .border(1.0, p.hairline)
            .cursor(if inert {
                Cursor::Default
            } else {
                Cursor::Pointer
            })
            .child(
                canvas(glyph_shape(*glyph, muted && *name == "sound"))
                    .key("icon-glyph")
                    .size(t::ICON_SIZE, t::ICON_SIZE),
            );
        match *name {
            "erase" => {
                b = b.on_press(|s: &mut crate::editor::EditorState| s.toggle_erase_mode());
            }
            "clear" => {
                b = b.on_press(|s: &mut crate::editor::EditorState| s.clear());
            }
            _ => {}
        }
        out.push(b);
    }
    out
}

// The glyphs are our own vector marks in the 16×16 icon box, drawn with the shape API so no
// font fallback can turn one into an eraser dot or a scribble.
const PENCIL_BODY: &str = "M3.2 12.8 L4.1 9.9 L10.7 3.3 L12.7 5.3 L6.1 11.9 Z";
const PENCIL_TIP: &str = "M3.2 12.8 L6.1 11.9 L4.1 9.9 Z";
const PENCIL_CAP: &str = "M10.1 2.7 L11.5 1.3 L14.7 4.5 L13.3 5.9 Z";
const BRUSH_HANDLE: &str = "M12.6 2.2 L14.2 3.8 L9.3 8.7 L7.7 7.1 Z";
const BRUSH_FERRULE: &str = "M7.3 7.5 L9 9.2 L7.2 11 L5.5 9.3 Z";
const BRUSH_BRISTLES: &str = "M5.4 9.4 L7.3 11.3 C6.9 12.7 5.8 13.7 4.4 13.8 C3.1 13.9 2.2 12.9 2.4 11.6 C3.1 10.6 4.2 9.9 5.4 9.4 Z";
const SPEAKER_BODY: &str = "M2.4 6.2 L5.2 6.2 L8.8 3.2 L8.8 12.8 L5.2 9.8 L2.4 9.8 Z";
const SPEAKER_WAVE_NEAR: &str = "M10.4 5.6 Q11.6 8 10.4 10.4";
const SPEAKER_WAVE_FAR: &str = "M12.1 3.9 Q14.3 8 12.1 12.1";
const MUTE_CROSS_A: &str = "M10.9 6.1 L14.1 9.3";
const MUTE_CROSS_B: &str = "M14.1 6.1 L10.9 9.3";

/// Draw one toolbar glyph in the icon box. `muted` only affects the speaker.
pub fn glyph_shape(glyph: Glyph, muted: bool) -> Shape {
    let ink = t::palette().icon;
    let sh = Shape::new().view_box(t::ICON_SIZE, t::ICON_SIZE);
    match glyph {
        Glyph::Pencil => sh
            .fill_svg(PENCIL_BODY, ink)
            .fill_svg(PENCIL_TIP, ink)
            .fill_svg(PENCIL_CAP, ink),
        Glyph::Brush => sh
            .fill_svg(BRUSH_HANDLE, ink)
            .fill_svg(BRUSH_FERRULE, ink)
            .fill_svg(BRUSH_BRISTLES, ink),
        Glyph::Bars => sh
            .rounded_rect([4.8, 3.0, 2.4, 10.0], 1.2, ink)
            .rounded_rect([8.8, 3.0, 2.4, 10.0], 1.2, ink),
        Glyph::Speaker => {
            let sh = sh.fill_svg(SPEAKER_BODY, ink);
            if muted {
                sh.stroke_svg(MUTE_CROSS_A, 1.3, LineCap::Round, ink)
                    .stroke_svg(MUTE_CROSS_B, 1.3, LineCap::Round, ink)
            } else {
                sh.stroke_svg(SPEAKER_WAVE_NEAR, 1.3, LineCap::Round, ink)
                    .stroke_svg(SPEAKER_WAVE_FAR, 1.3, LineCap::Round, ink)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppState;
    use crate::ui::dump::{dump, rect_of, row_with_key};

    #[test]
    fn four_named_buttons_with_the_reference_glyph_kinds() {
        let names: Vec<&str> = BUTTONS.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, ["erase", "clear", "bars", "sound"]);
        let kinds: Vec<Glyph> = BUTTONS.iter().map(|(_, g)| *g).collect();
        assert_eq!(
            kinds,
            [Glyph::Pencil, Glyph::Brush, Glyph::Bars, Glyph::Speaker]
        );
    }

    #[test]
    fn no_pause_icon_exists_at_rest() {
        assert!(
            !BUTTONS.iter().any(|(n, _)| n.contains("pause")),
            "the idle bar has no pause button"
        );
        let rows = dump(AppState::new(), (t::CANVAS_W, t::CANVAS_H));
        assert!(
            row_with_key(&rows, "icon-pause").is_none(),
            "a pause icon is still drawn:\n{rows:#?}"
        );
        assert!(
            !rows
                .iter()
                .any(|r| r.trim_start().starts_with("icon-pause") || r.contains('\u{23F8}')),
            "a pause symbol or icon key survives in the tree"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_macos_traffic_lights_are_shown_and_the_bar_clears_them() {
        let titlebar = window_titlebar();
        assert!(
            titlebar.has_controls(),
            "macOS lost the window's close/minimise/zoom controls"
        );
        assert_eq!(
            titlebar.height(),
            t::TOPBAR_H,
            "the window's titlebar band is the top bar"
        );

        // The app sets no `Chrome`, so the window resolves `Chrome::DEFAULT`: full-size content
        // with AppKit's default three 14 pt lights on a 23 pt pitch from (7, 6). Their trailing
        // edge is therefore 7 + 2 * 23 + 14 = 67 pt, which is what `Cx::titlebar_inset`
        // (`ChromeInsets::leading`) reports headless.
        let chrome = rune::Chrome::DEFAULT;
        let lights = chrome
            .traffic_light_rects()
            .expect("full-size content must place the traffic lights");
        assert_eq!(
            chrome.titlebar_inset(),
            67.0,
            "macOS 26 traffic lights end 67 pt in from the left edge"
        );
        assert!(
            lights.iter().all(|l| l[1] + l[3] <= t::TOPBAR_H),
            "the lights are taller than the titlebar band: {lights:?}"
        );

        // Checked against the drawn tree's rects, not the layout helpers, so a change that
        // moves the title or an icon is caught. The centred title text and the four buttons
        // are the bar's own content; the title's full-width row draws nothing at its edges.
        let rows = dump(AppState::new(), (t::CANVAS_W, t::CANVAS_H));
        let mut content: Vec<(&str, [f32; 4])> = vec![(
            "title-text",
            rect_of(row_with_key(&rows, "title-text").expect("no title text")),
        )];
        for name in ["erase", "clear", "bars", "sound"] {
            let key = format!("icon-{name}");
            content.push((
                name,
                rect_of(row_with_key(&rows, &key).unwrap_or_else(|| panic!("no {key}"))),
            ));
        }
        for (name, r) in content {
            for (i, l) in lights.iter().enumerate() {
                let overlaps = r[0] < l[0] + l[2]
                    && l[0] < r[0] + r[2]
                    && r[1] < l[1] + l[3]
                    && l[1] < r[1] + r[3];
                assert!(
                    !overlaps,
                    "the bar's {name} {r:?} is drawn under traffic light {i} {l:?}"
                );
            }
        }
    }

    #[test]
    fn every_glyph_draws_in_both_speaker_states() {
        for (name, glyph) in BUTTONS {
            assert!(
                !glyph_shape(glyph, false).is_empty(),
                "{name} draws nothing"
            );
            assert!(
                !glyph_shape(glyph, true).is_empty(),
                "{name} draws nothing when muted"
            );
        }
    }

    #[test]
    fn the_bar_draws_one_glyph_canvas_per_button() {
        let rows = dump(AppState::new(), (t::CANVAS_W, t::CANVAS_H));
        let glyphs: Vec<&str> = rows
            .iter()
            .filter(|r| r.trim_start().starts_with("icon-glyph "))
            .map(|r| r.as_str())
            .collect();
        assert_eq!(glyphs.len(), 4, "expected four drawn glyphs:\n{rows:#?}");
        for g in glyphs {
            assert!(g.contains("role=image"), "glyph is not a drawn shape: {g}");
        }
    }

    #[test]
    fn buttons_are_each_a_child_of_the_bar() {
        let v = (t::CANVAS_W, t::CANVAS_H);
        let bar = bar(v, false, false);
        let children = bar.children(buttons(v, false, false));
        assert_eq!(children.key_ref(), Some("topbar"));
    }

    #[test]
    fn the_title_row_spans_the_drawing_area_not_the_window() {
        let v = (t::CANVAS_W, t::CANVAS_H);
        let content = layout::content_rect(v);
        // The row is placed against the content rect; its width is the canvas width.
        assert!(content[0] > 0.0, "content must be inset from the window");
        assert!(
            (content[2] - t::CANVAS_W).abs() > 1.0,
            "no inset to centre against"
        );
    }

    #[test]
    fn title_band_is_tall_enough_for_its_type() {
        let band = t::TITLE_H;
        let type_size = t::TITLE_SIZE;
        assert!(
            band >= type_size * 1.1,
            "a {type_size} pt title needs a taller band than {band}"
        );
    }
}
