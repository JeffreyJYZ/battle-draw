//! Battle chrome that is not the counts panel: midline, team labels, the control strip.
//!
//! All of it comes from REPORT.md §1 and the reference's `#midline`, `#team-labels` and
//! `#controls` rules: labels at 50 pt, the paused pill at 52 or 86, and the shared 36 pt strip.

use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, El, el, row, text};

/// The midline's dot and the gap after it: `#midline{border-left:2px dotted rgba(0,0,0,.22)}`
/// (`1ba73cf.js`), a 2 px dot every 4 px.
pub const MIDLINE_DOT: f32 = 2.0;
pub const MIDLINE_PERIOD: f32 = 4.0;
pub const MIDLINE_ALPHA: f32 = 0.22;
/// Team labels sit on the reference's 50 pt line.
pub const TEAM_LABEL_Y: f32 = 50.0;
/// The paused pill's top offset, alone or under the team labels.
pub const PAUSED_Y: f32 = 52.0;
pub const PAUSED_TEAMS_Y: f32 = 86.0;

/// The Start button, extracted from `#start` and `.big-button` (`1ba73cf.js`):
/// `#start{bottom:120px;left:50%;transform:translateX(-50%)}` over
/// `.big-button{background:#f74444;border:2.5px solid #1d1a22;border-radius:999px;
/// box-shadow:0 3.5px 0 #1d1a22;font:24px/1.15 "Luckiest Guy";letter-spacing:.03em;
/// padding:9.5px 29px 1.5px;text-shadow:0 1.7px 0 #1d1a22;text-transform:uppercase}`.
/// The capture measures 133 × 44 (128 pt of red between 2.5 pt ink edges), centred,
/// 120 pt above the window's bottom.
pub const START_W: f32 = 133.0;
pub const START_H: f32 = 44.0;
pub const START_BOTTOM: f32 = 120.0;
const START_FILL: &str = "#f74444";
const START_INK: &str = "#1d1a22";
const START_BORDER: f32 = 2.5;
const START_LIFT: f32 = 3.5;
const START_TEXT_SIZE: f32 = 24.0;
const START_TEXT_SHIFT: f32 = 1.7;

fn ink(hex: &str) -> Color {
    rune::color::hex(hex).unwrap_or(Color::BLACK)
}

/// The big red Start control, shown while the round is held.
///
/// The reference renders it only while `holding` (`v-if="t.holding"`, `1ba73cf.js`),
/// and its `title` is `Start (Enter)`: both the click and Enter call `startRound()`.
/// That is the only thing holding the units back, so no round begins without it.
pub fn start_button(viewport: (f32, f32)) -> El {
    el().key("start")
        .role("button")
        .label("Start (Enter)")
        .size(START_W, START_H)
        .absolute(
            viewport.0 * 0.5 - START_W * 0.5,
            viewport.1 - START_BOTTOM - START_H,
        )
        .center()
        .radius(START_H * 0.5)
        .fill(ink(START_FILL))
        .border(START_BORDER, ink(START_INK))
        .shadow(START_LIFT, 0.0, ink(START_INK))
        .cursor(rune::Cursor::Pointer)
        .on_press(|s: &mut crate::app::AppState| s.start_round())
        .child(
            text("START")
                .key("start-text")
                .font(t::title(START_TEXT_SIZE).tracking(0.7))
                .color(Color::WHITE)
                .text_shadow(0.0, START_TEXT_SHIFT, 0.0, ink(START_INK)),
        )
}

/// The dotted midline the two teams are split on: the reference's 2 px dotted rule, one dot
/// every 4 px, so it reads as a dotted line rather than a solid divider.
pub fn midline(viewport: (f32, f32)) -> El {
    let x = viewport.0 * 0.5 - MIDLINE_DOT * 0.5;
    let mut line = el()
        .key("midline")
        .w(MIDLINE_DOT)
        .h(viewport.1)
        .absolute(x, 0.0);
    let dots = (viewport.1 / MIDLINE_PERIOD).ceil() as usize;
    for i in 0..dots {
        line = line.child(
            el().key(format!("midline-dot-{i}"))
                .size(MIDLINE_DOT, MIDLINE_DOT)
                .absolute(0.0, i as f32 * MIDLINE_PERIOD)
                .radius(MIDLINE_DOT * 0.5)
                .fill(t::color_a((0.0, 0.0, 0.0), MIDLINE_ALPHA)),
        );
    }
    line
}

/// One team label pill, centred at `frac` of the window width.
pub fn team_label(
    key: &'static str,
    label: &'static str,
    frac: f32,
    rgb: (f32, f32, f32),
    viewport: (f32, f32),
) -> El {
    let p = t::palette();
    row()
        .key(key)
        .role("status")
        .label(label)
        .center_y()
        .gap(6.0)
        .px(10.0)
        .h(26.0)
        .absolute(viewport.0 * frac - 46.0, TEAM_LABEL_Y)
        .radius(13.0)
        .fill(p.panel)
        .border(1.0, p.hairline)
        .child(el().size(10.0, 10.0).radius(5.0).fill(t::color(rgb)))
        .child(
            text(label)
                .key("team-label-text")
                .font(t::display(t::LABEL_SIZE, 600.0))
                .color(p.ink),
        )
}

/// The paused pill, centred, below the team labels when they are showing.
pub fn paused_pill(teams: bool, viewport: (f32, f32)) -> El {
    let y = if teams { PAUSED_TEAMS_Y } else { PAUSED_Y };
    text("PAUSED")
        .key("paused")
        .role("status")
        .label("Paused")
        .absolute(viewport.0 * 0.5 - 34.0, y)
        .px(10.0)
        .py(3.0)
        // `#paused{border-radius:999px}` (`1ba73cf.js`): a pill, not a rounded box.
        .radius(999.0)
        .fill(Color {
            r: 0.12,
            g: 0.12,
            b: 0.12,
            a: 1.0,
        })
        .font(t::display(11.0, 700.0).tracking(0.6))
        .color(Color::WHITE)
}

/// A quiet "back to the editor" affordance, left of the four strip icons so their count and
/// flush-right geometry stay untouched. It calls the same path Escape does.
pub fn back_button(viewport: (f32, f32)) -> El {
    let p = t::palette();
    let rects = layout::icon_rects(viewport);
    let first = rects[0];
    let ink = p.icon;
    let shape = rune::Shape::new()
        .view_box(t::ICON_SIZE, t::ICON_SIZE)
        .stroke_svg(
            "M10.5 4.5 L5.5 8 L10.5 11.5",
            1.6,
            rune::LineCap::Round,
            ink,
        )
        .stroke_svg("M5.5 8 L13 8", 1.6, rune::LineCap::Round, ink);
    el().key("back")
        .role("button")
        .label("Back (Esc)")
        .size(t::ICON_BTN, t::ICON_BTN)
        .absolute(first[0] - t::ICON_BTN - t::ICON_BTN_GAP, t::ICON_BTN_Y)
        .center()
        .radius(t::ICON_BTN * 0.5)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .cursor(rune::Cursor::Pointer)
        .on_press(|s: &mut crate::app::AppState| s.back_to_editor())
        .child(
            rune::canvas(shape)
                .key("back-glyph")
                .size(t::ICON_SIZE, t::ICON_SIZE),
        )
}

/// One tick while paused, sitting beside the paused pill. Only drawn when the round is paused.
pub fn step_button(teams: bool, viewport: (f32, f32)) -> El {
    let p = t::palette();
    let y = if teams { PAUSED_TEAMS_Y } else { PAUSED_Y };
    let pill_x = viewport.0 * 0.5 - 34.0;
    let ink = p.icon;
    let shape = rune::Shape::new()
        .view_box(t::ICON_SIZE, t::ICON_SIZE)
        .fill_svg("M5 4.5 L9.5 8 L5 11.5 Z", ink)
        .fill_svg("M11.5 4.5 L13 4.5 L13 11.5 L11.5 11.5 Z", ink);
    let size = 28.0;
    el().key("step")
        .role("button")
        .label("Step (.)")
        .size(size, size)
        .absolute(pill_x + 78.0, y + (26.0 - size) * 0.5)
        .center()
        .radius(size * 0.5)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .cursor(rune::Cursor::Pointer)
        .on_press(|s: &mut crate::app::AppState| {
            crate::run::step_once(s);
        })
        .child(
            rune::canvas(shape)
                .key("step-glyph")
                .size(t::ICON_SIZE, t::ICON_SIZE),
        )
}

/// The top-right button strip over a battle.
///
/// It is the editor's own strip, drawn at the same place and size, so entering a battle never
/// moves or shrinks the controls. Erase and clear are inert here because the field is no longer
/// editable; pause and sound are live. The speaker is the drawn vector, never a font glyph.
pub fn buttons(
    paused: bool,
    muted: bool,
    viewport: (f32, f32),
    audio_error: Option<&str>,
) -> Vec<El> {
    crate::ui::topbar::controls(
        viewport,
        crate::ui::topbar::BarMode::Battle,
        muted,
        false,
        paused,
        audio_error,
    )
}

#[cfg(test)]
#[path = "chrome_controls_tests.rs"]
mod tests;
