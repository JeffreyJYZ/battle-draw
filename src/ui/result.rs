//! Result screen: the banner, the report card and its chart.
//!
//! The reference shows a centred `#result-text` banner over the field, and a `Stats` button
//! that opens the report card (`1ba73cf.js` module 2201). Both are drawn at once here, the
//! banner above the card, because the card is where every number and the outcome band live.
//!
//! Copy is never written in this file. Every string comes from [`crate::ui::result_copy`],
//! which quotes the bundle line for each; `result_screen_tests` asserts the closed set.

use crate::ui::result_copy as copy;
use crate::ui::result_theme as rt;
use crate::ui::theme as t;
use rune::{Color, El, TextCase, col, el, row, text};

pub use crate::ui::result_state::{
    Outcome, Report, TeamId, TeamReport, UnitRow, band_text, banner_text, brush_name, report_for,
    sub_text, title_text,
};

/// A button on the banner: what a press means, never navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultAction {
    Rematch,
    Edit,
}

impl ResultAction {
    pub const ALL: [ResultAction; 2] = [ResultAction::Rematch, ResultAction::Edit];

    /// `#again`'s `New battle`, and the card's own `Close` control.
    pub fn label(self) -> &'static str {
        match self {
            ResultAction::Rematch => copy::NEW_BATTLE,
            ResultAction::Edit => copy::CLOSE,
        }
    }

    /// The reference's `title` attribute for the same button.
    pub fn title(self) -> &'static str {
        match self {
            ResultAction::Rematch => copy::NEW_BATTLE_TITLE,
            ResultAction::Edit => copy::CLOSE_TITLE,
        }
    }

    /// What a press means, as the transitions `run::on_key` binds to the same keys.
    pub fn apply(self, s: &mut crate::app::AppState) {
        match self {
            ResultAction::Rematch => s.rematch(),
            ResultAction::Edit => s.back_to_editor(),
        }
    }
}

/// The screen for an outcome with no tally, which is what `app::view` can hand over.
/// [`view_with`] takes the rows [`Report::from_battle`] builds.
pub fn view(outcome: &Outcome) -> El {
    view_with(outcome, &Report::empty())
}

/// The screen for an outcome and both teams' tallies.
pub fn view_with(outcome: &Outcome, report: &Report) -> El {
    view_with_at(outcome, report, (t::CANVAS_W, t::CANVAS_H))
}

/// The same screen, measured against an explicit viewport so the card's chart
/// can give up height before its tiles leave the card.
pub fn view_with_at(outcome: &Outcome, report: &Report, viewport: (f32, f32)) -> El {
    view_at(outcome, report, viewport, rt::page())
}

/// The same screen laid over the battle's frozen last frame. Its page is transparent so
/// the scrim and the field below stay visible; the banner, card and actions are unchanged.
pub fn view_overlay_at(outcome: &Outcome, report: &Report, viewport: (f32, f32)) -> El {
    view_at(outcome, report, viewport, Color::TRANSPARENT)
}

fn view_at(outcome: &Outcome, report: &Report, viewport: (f32, f32), page: Color) -> El {
    let (enter, curve) = result_in();
    col()
        .key("result")
        .w_full()
        .h_full()
        .center()
        .gap(rt::RESULT_GAP)
        .padding(rt::PAGE_PAD)
        .fill(page)
        .transition(enter)
        .transition_motion(curve, curve)
        .child(banner(outcome))
        .child(super::result_card::card_at(outcome, report, viewport))
        .child(actions())
}

/// `#result-text`: 56 pt Luckiest Guy, 7 px stroke, `0 5px 0` shadow, tinted by side.
fn banner(outcome: &Outcome) -> El {
    col()
        .key("result-banner")
        .center()
        .gap(rt::TEAMS_GAP)
        .child(
            text(banner_text(outcome.winner))
                .key("result-text")
                .role("status")
                .font(rt::title(t::RESULT_TEXT_SIZE).tracking(0.02))
                .text_case(TextCase::Uppercase)
                .color(match outcome.winner {
                    Some(team) => rt::team(team.index()),
                    None => rt::banner_text(),
                })
                .text_stroke(t::RESULT_TEXT_STROKE, rt::banner_ink())
                .text_shadow(0.0, t::RESULT_TEXT_SHADOW_Y, 0.0, rt::banner_ink()),
        )
}

/// The two `.big-button`s: red `New battle`, white `Close`.
fn actions() -> El {
    row()
        .key("result-actions")
        .w(rt::CARD_W)
        .gap(rt::HEAD_GAP)
        .center()
        .children(ResultAction::ALL.map(button))
}

fn button(action: ResultAction) -> El {
    let label = action.label();
    let primary = action == ResultAction::Rematch;
    el().key(format!("result-action-{label}"))
        .role("button")
        .label(label)
        .help(action.title())
        .h(t::START_BTN_H)
        .px(29.0)
        .center()
        .radius(999.0)
        .fill(if primary { rt::red() } else { rt::card() })
        .border(2.5, rt::banner_ink())
        // The card owns the look; the app owns what a press means, the same split as
        // `battle::chrome::start_button` pressing into `AppState::start_round`.
        .on_press(move |s: &mut crate::app::AppState| action.apply(s))
        .child(
            text(label)
                .key(format!("result-action-label-{label}"))
                .font(rt::title(20.0).tracking(0.03))
                .text_case(TextCase::Uppercase)
                .color(if primary {
                    Color::WHITE
                } else {
                    rt::banner_ink()
                }),
        )
}

/// Extracted: `#result`'s `result-in` keyframes (`1ba73cf.js`): 0.35 s,
/// `cubic-bezier(.3,1.6,.6,1)`, from `opacity: 0` and `scale(.6)`.
///
/// `allow_small_scale` is required: Rune clamps a transition's scale to `[0.9, 1.1]` unless it
/// is set (`Transition::kit_rules`), so without it the screen would pop from 0.9.
pub fn result_in() -> (rune::Transition, rune::Curve) {
    result_in_with(0.35)
}

/// The same curve at another duration, so a test can run it faster.
pub fn result_in_with(seconds: f32) -> (rune::Transition, rune::Curve) {
    use rune::{Curve, Easing, Transition};
    let easing = Easing::cubic(0.3, 1.6, 0.6, 1.0);
    let effect = Transition::scale(0.6)
        .combined(Transition::opacity())
        .allow_small_scale();
    (effect, Curve::tween(seconds, easing))
}

#[cfg(test)]
#[path = "result_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "result_anim_tests.rs"]
mod anim_tests;

#[cfg(test)]
#[path = "result_screen_tests.rs"]
mod screen_tests;

#[cfg(test)]
#[path = "result_layout_tests.rs"]
mod layout_tests;

#[cfg(test)]
#[path = "result_scroll_tests.rs"]
mod scroll_tests;
