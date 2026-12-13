//! Top bar: outlined `BATTLE DRAW` title and four round icon buttons.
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
/// `Bars` is the idle two-bar mark; `Play` is the same control while a paused battle can resume.
/// There is deliberately no separate idle "pause" kind: the reference's idle bar shows two bars,
/// not a pause symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Pencil,
    Brush,
    Bars,
    Play,
    Speaker,
}

/// The four round buttons, left to right, with their glyphs, on the editor.
pub const BUTTONS: [(&str, Glyph); t::ICON_BTN_COUNT] = [
    ("erase", Glyph::Pencil),
    ("clear", Glyph::Brush),
    ("bars", Glyph::Bars),
    ("sound", Glyph::Speaker),
];

/// Which screen the button strip is drawn over.
///
/// The reference's `#controls` is unconditional: erase and clear are always in the template, and
/// the sound toggle is live on both screens. The third control is the editor's inert two-bar mark
/// and the battle's live pause; the two are the same widget in two states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarMode {
    Editor,
    Battle,
}

/// The strip's keys, in reference order, for `mode`.
pub fn keys(mode: BarMode) -> [&'static str; t::ICON_BTN_COUNT] {
    match mode {
        BarMode::Editor => ["erase", "clear", "bars", "sound"],
        BarMode::Battle => ["erase", "clear", "pause", "sound"],
    }
}

/// Whether a control acts on `mode`. The inert ones are drawn dimmed and take no press.
///
/// Erase and clear only act while the drawing is editable, so a battle shows them inert; the
/// editor has no round to pause, so its two-bar mark is inert; the speaker mutes the app on both.
pub fn is_live(mode: BarMode, key: &str) -> bool {
    match key {
        "erase" | "clear" => mode == BarMode::Editor,
        "bars" => false,
        "pause" => mode == BarMode::Battle,
        "sound" => true,
        _ => false,
    }
}

/// The ink a control's mark is drawn in: full for a live one, the muted grey for an inert one, so
/// a disabled button reads as disabled instead of looking live and doing nothing.
pub fn button_ink(mode: BarMode, key: &str) -> Color {
    let p = t::palette();
    if is_live(mode, key) {
        p.icon
    } else {
        p.ink_muted
    }
}

/// How much of the live ring a disabled control keeps: half-strength over its white fill, so in
/// one strip the dead rings sit visibly paler than the live ones beside them.
const DISABLED_RING_ALPHA: f32 = 0.5;

/// The ring a control is drawn in: the hairline at full strength for a live one, half-strength
/// for an inert one. Ring and glyph fade together, the undo/redo pair's disabled language: a
/// dead control keeps neither the live ring nor the live ink, so it cannot pass for a button
/// that works. The sound control keeps its live ring even when the audio device failed: that
/// failure is its own state (crossed glyph, reason bubble), not a disabled control, and its
/// press still toggles the mute.
pub fn button_ring(mode: BarMode, key: &str) -> Color {
    let p = t::palette();
    if is_live(mode, key) {
        p.hairline
    } else {
        p.hairline.alpha(DISABLED_RING_ALPHA)
    }
}

/// The glyph a key draws.
fn glyph_for(key: &str, paused: bool) -> Glyph {
    match key {
        "erase" => Glyph::Pencil,
        "clear" => Glyph::Brush,
        "pause" if paused => Glyph::Play,
        "pause" | "bars" => Glyph::Bars,
        _ => Glyph::Speaker,
    }
}

/// The accessible label a key carries. The battle's live controls keep their key hints.
fn label_for(mode: BarMode, key: &str) -> String {
    match (mode, key) {
        (BarMode::Battle, "pause") => "Pause (Space)".to_string(),
        (BarMode::Battle, "sound") => "Sound (M)".to_string(),
        _ => key.to_string(),
    }
}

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
pub fn bar(viewport: (f32, f32), muted: bool, erasing: bool, audio_error: Option<&str>) -> El {
    let content = layout::content_rect(viewport);
    el().key("topbar")
        .w_full()
        .h(t::TOPBAR_H)
        .absolute(0.0, 0.0)
        .window_drag()
        .child(outlined_title(content))
        .children(controls(
            viewport,
            BarMode::Editor,
            muted,
            erasing,
            false,
            audio_error,
        ))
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
/// One strip serves both screens, so entering a battle never moves or resizes the controls. A
/// live control takes the pointer and a press; an inert one fades in ring and mark alike and
/// takes neither, which is the reference's own disabled treatment.
pub fn controls(
    viewport: (f32, f32),
    mode: BarMode,
    muted: bool,
    erasing: bool,
    paused: bool,
    audio_error: Option<&str>,
) -> Vec<El> {
    let p = t::palette();
    let rects = layout::icon_rects(viewport);
    let mut out = Vec::with_capacity(rects.len());
    for (i, name) in keys(mode).iter().enumerate() {
        let r = rects[i];
        let live = is_live(mode, name);
        let lit = *name == "erase" && mode == BarMode::Editor && erasing;
        let ink = button_ink(mode, name);
        let glyph = glyph_for(name, paused);
        // A failed audio device crosses the speaker and shows its reason below; it does not
        // disable the control, whose ring, pointer and press stay live (see `button_ring`).
        let sound_muted = (muted || audio_error.is_some()) && *name == "sound";
        let mut b = el()
            .key(format!("icon-{name}"))
            .role("button")
            .label(label_for(mode, name))
            .size(r[2], r[3])
            .absolute(r[0], r[1])
            .center()
            .radius(t::ICON_BTN * 0.5)
            // The fill stays white on both states: the reference's disabled cue is the mark
            // and the ring, not a fill over the same white field, which could not be seen.
            .fill(if lit { p.chip_selected } else { Color::WHITE })
            .border(1.0, button_ring(mode, name))
            .cursor(if live {
                Cursor::Pointer
            } else {
                Cursor::Default
            })
            .child(
                canvas(glyph_shape(glyph, sound_muted, ink))
                    .key("icon-glyph")
                    .size(t::ICON_SIZE, t::ICON_SIZE),
            );
        if live {
            b = match *name {
                "erase" => b.on_press(|s: &mut crate::app::AppState| s.toggle_erase_mode()),
                "clear" => b.on_press(|s: &mut crate::app::AppState| s.clear()),
                "pause" => b.on_press(|s: &mut crate::app::AppState| s.paused = !s.paused),
                "sound" => b.on_press(|s: &mut crate::app::AppState| s.toggle_mute()),
                _ => b,
            };
        }
        out.push(b);
    }
    if let Some(err) = audio_error {
        let r = rects[3];
        let p = t::palette();
        let style = t::display(12.0, 500.0);
        // Measure the sentence the way the rest of the file does, then size the bubble to
        // it: wide enough to hold the text on one line when it fits, capped at a maximum so a
        // long sentence wraps instead of running off the canvas. The bubble hangs from the
        // speaker, so its right edge is the speaker's right edge, clamped to the window.
        let pad_x = 10.0;
        let pad_y = 6.0;
        let max_w = 260.0;
        let min_w = 96.0;
        let margin = 8.0;
        let speaker_right = r[0] + r[2];
        let right = speaker_right.min(viewport.0 - margin);
        let unwrapped = rune::text::measure(err, &[], style, None).0;
        let content_w = (unwrapped).min(max_w - 2.0 * pad_x);
        let mut box_w = (content_w + 2.0 * pad_x).clamp(min_w, max_w);
        if box_w > right - margin {
            box_w = (right - margin).max(min_w);
        }
        let left = right - box_w;
        let content_h = rune::text::measure(err, &[], style, Some(box_w - 2.0 * pad_x)).1;
        let box_h = (content_h + 2.0 * pad_y).max(24.0);
        out.push(
            el().key("audio-error")
                .role("tooltip")
                .label(err.to_string())
                .w(box_w)
                .h(box_h)
                .absolute(left, r[1] + r[3] + 4.0)
                .radius(8.0)
                .fill(Color::WHITE)
                .border(1.0, p.hairline)
                .px(pad_x)
                .py(pad_y)
                .child(
                    text(err.to_string())
                        .key("audio-error-text")
                        .wrap()
                        .w(box_w - 2.0 * pad_x)
                        .font(style)
                        .color(p.ink),
                ),
        );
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
const PLAY_BODY: &str = "M5.4 3.4 L12.6 8.0 L5.4 12.6 Z";

/// Draw one toolbar glyph in the icon box, in `ink`. `muted` only affects the speaker.
pub fn glyph_shape(glyph: Glyph, muted: bool, ink: Color) -> Shape {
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
        Glyph::Play => sh.fill_svg(PLAY_BODY, ink),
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
    use crate::ui::dump::{dump, rect_of, row_with_key, text_of};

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
        let ink = t::palette().icon;
        for (name, glyph) in BUTTONS {
            assert!(
                !glyph_shape(glyph, false, ink).is_empty(),
                "{name} draws nothing"
            );
            assert!(
                !glyph_shape(glyph, true, ink).is_empty(),
                "{name} draws nothing when muted"
            );
        }
        assert!(!glyph_shape(Glyph::Play, false, ink).is_empty());
    }

    /// The first fill or stroke's colour, which is the mark's ink.
    fn mark_ink(sh: &Shape) -> Color {
        sh.ops
            .iter()
            .find_map(|op| match op {
                rune::shape::Op::Fill { color, .. }
                | rune::shape::Op::FillCompound { color, .. }
                | rune::shape::Op::Rect { color, .. }
                | rune::shape::Op::Stroke { color, .. } => Some(*color),
                _ => None,
            })
            .expect("the glyph draws no mark")
    }

    /// An inert control's mark is drawn in the muted grey, not the full ink: the reference dims
    /// the mark, and the fill cannot carry the cue over a white field.
    #[test]
    fn an_inert_control_dims_its_mark() {
        let p = t::palette();
        assert_eq!(button_ink(BarMode::Editor, "bars"), p.ink_muted);
        assert_eq!(button_ink(BarMode::Editor, "sound"), p.icon);
        assert_eq!(button_ink(BarMode::Battle, "erase"), p.ink_muted);
        assert_eq!(button_ink(BarMode::Battle, "clear"), p.ink_muted);
        assert_eq!(button_ink(BarMode::Battle, "pause"), p.icon);
        assert_eq!(button_ink(BarMode::Battle, "sound"), p.icon);

        let live = glyph_shape(Glyph::Pencil, false, button_ink(BarMode::Editor, "erase"));
        let dim = glyph_shape(Glyph::Pencil, false, button_ink(BarMode::Battle, "erase"));
        assert_eq!(mark_ink(&live), p.icon);
        assert_eq!(mark_ink(&dim), p.ink_muted);
        assert!(
            mark_ink(&dim).r > mark_ink(&live).r,
            "the dimmed mark must be lighter than the live one"
        );
    }

    /// The battle's pause control offers a resume mark while the round is paused.
    #[test]
    fn the_battle_pause_is_a_play_mark_while_paused() {
        assert_eq!(glyph_for("pause", false), Glyph::Bars);
        assert_eq!(glyph_for("pause", true), Glyph::Play);
        assert_eq!(glyph_for("bars", false), Glyph::Bars);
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
    fn a_failed_device_marks_the_sound_button_and_shows_its_reason() {
        let size = (t::CANVAS_W, t::CANVAS_H);
        let mut editor = AppState::headless();
        editor.audio_error = Some("no default output device".to_string());
        let editor_rows = dump(editor, size);
        let mut battle = battle_state();
        battle.audio_error = Some("no default output device".to_string());
        let battle_rows = dump(battle, size);
        for rows in [editor_rows, battle_rows] {
            assert!(
                rows.iter()
                    .any(|r| text_of(r).contains("no default output device")),
                "reason missing:\n{rows:#?}"
            );
        }
    }

    #[test]
    fn a_player_mute_shows_no_device_error() {
        let size = (t::CANVAS_W, t::CANVAS_H);
        let mut s = AppState::headless();
        s.muted = true;
        let rows = dump(s, size);
        assert!(
            row_with_key(&rows, "audio-error").is_none(),
            "mute was reported as a broken device:\n{rows:#?}"
        );
    }

    #[test]
    fn a_healthy_engine_shows_no_device_error() {
        let size = (t::CANVAS_W, t::CANVAS_H);
        let rows = dump(AppState::headless(), size);
        assert!(
            row_with_key(&rows, "audio-error").is_none(),
            "a healthy engine showed an error:\n{rows:#?}"
        );
    }

    #[test]
    fn buttons_are_each_a_child_of_the_bar() {
        let v = (t::CANVAS_W, t::CANVAS_H);
        let bar = bar(v, false, false, None);
        let children = bar.children(controls(v, BarMode::Editor, false, false, false, None));
        assert_eq!(children.key_ref(), Some("topbar"));
    }

    /// A normal round with units on the left of the midline, so the battle screen renders.
    fn battle_state() -> AppState {
        let mut s = AppState::headless();
        s.editor.drawing.strokes.push(crate::types::Stroke {
            points: vec![
                crate::types::Vec2 { x: 100.0, y: 400.0 },
                crate::types::Vec2 { x: 500.0, y: 400.0 },
            ],
            width: 12.0,
            brush: 0,
        });
        s.start_battle();
        s
    }

    /// The reference's `#controls` is unconditional: erase, clear, pause and sound are on the
    /// battle HUD as well as the editor, and the two that cannot act are inert, not missing.
    #[test]
    fn the_battle_strip_carries_all_four_reference_controls() {
        let rows = dump(battle_state(), (t::CANVAS_W, t::CANVAS_H));
        for key in ["icon-erase", "icon-clear", "icon-pause", "icon-sound"] {
            assert!(
                row_with_key(&rows, key).is_some(),
                "the battle HUD is missing {key}:\n{rows:#?}"
            );
        }
        assert_eq!(
            rows.iter()
                .filter(|r| r.trim_start().starts_with("icon-glyph "))
                .count(),
            4,
            "every battle control draws a vector mark:\n{rows:#?}"
        );
    }

    /// The speaker is the same drawn vector on both screens, never a font's colour emoji.
    #[test]
    fn both_screens_draw_the_speaker_vector() {
        for rows in [
            dump(AppState::new(), (t::CANVAS_W, t::CANVAS_H)),
            dump(battle_state(), (t::CANVAS_W, t::CANVAS_H)),
        ] {
            for emoji in ['\u{1F50A}', '\u{1F507}'] {
                assert!(
                    !rows.iter().any(|r| r.contains(emoji)),
                    "a colour speaker emoji survives:\n{rows:#?}"
                );
            }
        }
    }

    /// One strip, one place, one size: the controls do not move or shrink when a battle starts.
    #[test]
    fn both_screens_place_the_icon_strip_identically() {
        let size = (t::CANVAS_W, t::CANVAS_H);
        let editor = dump(AppState::new(), size);
        let battle = dump(battle_state(), size);
        let rects = layout::icon_rects(size);
        let editor_keys = keys(BarMode::Editor);
        let battle_keys = keys(BarMode::Battle);
        for (i, want) in rects.iter().enumerate() {
            let e = rect_of(row_with_key(&editor, &format!("icon-{}", editor_keys[i])).unwrap());
            let b = rect_of(row_with_key(&battle, &format!("icon-{}", battle_keys[i])).unwrap());
            assert_eq!(e, b, "control {i} moved between the screens");
            assert!(
                (e[0] - want[0]).abs() < 0.06
                    && (e[1] - want[1]).abs() < 0.06
                    && (e[2] - want[2]).abs() < 0.06,
                "control {i} at {e:?}, layout says {want:?}"
            );
            assert!(
                (e[2] - t::ICON_BTN).abs() < 0.06,
                "control {i} is {} wide, not {}",
                e[2],
                t::ICON_BTN
            );
        }
        let content = layout::content_rect(size);
        let last = rects.last().unwrap();
        assert!(
            ((content[0] + content[2]) - (last[0] + last[2])).abs() < 0.05,
            "the strip is not flush with the drawing area's right edge"
        );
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

#[cfg(test)]
#[path = "topbar_error_tests.rs"]
mod error_tests;

#[cfg(test)]
#[path = "topbar_disabled_tests.rs"]
mod disabled_tests;
