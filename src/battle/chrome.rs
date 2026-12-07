//! Battle chrome that is not the counts panel: midline, team labels, pause/sound buttons.
//!
//! All of it comes from REPORT.md §1 and the reference's `#midline`, `#team-labels` and
//! `#controls` rules: labels at 50 pt, the paused pill at 52 or 86, 34 pt round buttons.

use crate::ui::theme as t;
use rune::{Color, El, el, row, text};

/// Round button diameter and gap (reference `.round-button`: 34 px, 8 px apart).
const ROUND_BTN: f32 = 34.0;
const ROUND_GAP: f32 = 8.0;
/// The buttons' 10 pt inset from the top-right corner.
const ROUND_INSET: f32 = 10.0;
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

/// The dotted midline the two teams are split on.
pub fn midline(viewport: (f32, f32)) -> El {
    el().key("midline")
        .w(2.0)
        .h(viewport.1)
        .absolute(viewport.0 * 0.5 - 1.0, 0.0)
        .fill(t::color_a((0.0, 0.0, 0.0), 0.22))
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
        .radius(10.0)
        .fill(Color {
            r: 0.12,
            g: 0.12,
            b: 0.12,
            a: 1.0,
        })
        .font(t::display(11.0, 700.0).tracking(0.6))
        .color(Color::WHITE)
}

/// The top-right pause and sound buttons the reference keeps while fighting.
pub fn buttons(paused: bool, muted: bool, viewport: (f32, f32)) -> El {
    let p = t::palette();
    let x = viewport.0 - ROUND_INSET - ROUND_BTN * 2.0 - ROUND_GAP;
    let icons = [
        (
            "pause",
            if paused { "\u{25B6}" } else { "\u{23F8}" },
            "Pause (Space)",
        ),
        (
            "sound",
            if muted { "\u{1F507}" } else { "\u{1F50A}" },
            "Sound (M)",
        ),
    ];
    let mut r = row()
        .key("controls")
        .absolute(x, ROUND_INSET)
        .gap(ROUND_GAP);
    for (key, glyph, role) in icons {
        r = r.child(
            el().key(key)
                .role("button")
                .label(role)
                .size(ROUND_BTN, ROUND_BTN)
                .center()
                .radius(ROUND_BTN * 0.5)
                .fill(Color::WHITE)
                .border(1.0, p.hairline)
                .on_press(move |s: &mut crate::app::AppState| {
                    if key == "pause" {
                        s.paused = !s.paused;
                    } else {
                        s.muted = !s.muted;
                    }
                })
                .child(
                    text(glyph)
                        .key("glyph")
                        .font(t::display(t::ICON_SIZE, 500.0))
                        .color(p.icon),
                ),
        );
    }
    r
}
