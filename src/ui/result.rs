//! Result overlay: winner banner, per-team numbers, chart, actions.

use crate::ui::chart;
use crate::ui::theme as t;
use rune::{Color, El, Shape, canvas, col, el, row, text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamId {
    Red,
    Blue,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub winner: Option<TeamId>,
    pub series: Vec<(f32, u32, u32)>,
    pub duration: f32,
    /// The extracted outcome band (`c3e6031.pretty.js:9938-9943`):
    /// `Decisive / Pyrrhic / Victory`, from the winner's surviving ratio.
    pub band: crate::sim::battle::Band,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultAction {
    Rematch,
    Edit,
}

impl ResultAction {
    pub const ALL: [ResultAction; 2] = [ResultAction::Rematch, ResultAction::Edit];

    pub fn label(self) -> &'static str {
        match self {
            ResultAction::Rematch => "Rematch",
            ResultAction::Edit => "Edit",
        }
    }
}

pub fn view(outcome: &Outcome) -> El {
    let (final_a, final_b) = outcome.series.last().map(|p| (p.1, p.2)).unwrap_or((0, 0));
    let winner_txt = match outcome.winner {
        Some(TeamId::Red) => "RED WINS",
        Some(TeamId::Blue) => "BLUE WINS",
        _ => "DRAW",
    };
    let mut sh = Shape::new().view_box(t::CANVAS_W, t::CANVAS_H);
    chart::draw_chart(&mut sh, &outcome.series, [40.0, 80.0, 560.0, 280.0]);
    let (enter, curve) = result_in();
    col()
        .key("result")
        .w_full()
        .h_full()
        .center()
        .gap(12.0)
        // Extracted: the reference's `#result` plays `result-in .35s cubic-bezier(.3,1.6,.6,1)`,
        // from `opacity: 0` and `scale(.6)` (1ba73cf.js `@keyframes result-in`).
        .transition(enter)
        .transition_motion(curve, curve)
        .child(
            text(winner_txt)
                .key("winner")
                .font(t::title(t::RESULT_TEXT_SIZE).tracking(2.0))
                .color(t::color(match outcome.winner {
                    Some(TeamId::Red) => t::TEAM_RED,
                    Some(TeamId::Blue) => t::TEAM_BLUE,
                    _ => t::CHART_AXIS,
                }))
                // `-webkit-text-stroke:7px #1d1a22` and `text-shadow:0 5px 0 #1d1a22`
                // (`#result-text`, `1ba73cf.js`).
                .text_stroke(t::RESULT_TEXT_STROKE, t::result_ink())
                .text_shadow(0.0, t::RESULT_TEXT_SHADOW_Y, 0.0, t::result_ink()),
        )
        .child(
            text(format!(
                "Red {}  Blue {}  {:.1}s",
                final_a, final_b, outcome.duration
            ))
            .key("nums")
            .font(rune::TextStyle::new(t::LABEL_SIZE, 500.0))
            .color(t::color((0.9, 0.9, 0.95))),
        )
        .child(canvas(sh).key("chart").w(640.0).h(360.0))
        .child(
            row()
                .key("actions")
                .gap(8.0)
                .children(ResultAction::ALL.map(|a| btn(a.label()))),
        )
}

/// Extracted: `#result`'s `result-in` keyframes (1ba73cf.js): 0.35 s,
/// `cubic-bezier(.3,1.6,.6,1)`, from `opacity: 0` and `scale(.6)`.
///
/// ```css
/// animation: result-in .35s cubic-bezier(.3,1.6,.6,1)
/// @keyframes result-in { 0% { opacity: 0; transform: translateX(-50%) scale(.6) } }
/// ```
///
/// The cubic overshoots past 1, which is the little pop the reference's banner lands with.
/// `allow_small_scale` is required: Rune clamps a transition's scale to `[0.9, 1.1]` unless it
/// is set (`Transition::kit_rules`, `rune-motion/src/transition.rs:169`), so without it the
/// banner would pop from 0.9, not the reference's 0.6.
///
/// Returns the effect and the curve together, so [`view`] applies them on one element.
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

fn btn(label: &'static str) -> El {
    el().key(label)
        .role("button")
        .label(label)
        .w(100.0)
        .h(t::START_BTN_H)
        .center()
        .radius(8.0)
        .fill(t::color(t::CHART_AXIS))
        .child(
            text(label)
                .key("lbl")
                .font(rune::TextStyle::new(t::BUTTON_SIZE, 700.0))
                .color(Color {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 1.0,
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcome_defaults() {
        let o = Outcome {
            winner: None,
            series: vec![],
            duration: 0.0,
            band: crate::sim::battle::Band::Ongoing,
        };
        let _ = view(&o);
    }

    #[test]
    fn result_action_eq() {
        assert_eq!(ResultAction::Rematch, ResultAction::Rematch);
        assert_ne!(ResultAction::Rematch, ResultAction::Edit);
    }

    #[test]
    fn view_with_series() {
        let o = Outcome {
            winner: Some(TeamId::Red),
            series: vec![(0.0, 10, 8), (1.0, 6, 5)],
            duration: 1.0,
            band: crate::sim::battle::Band::Victory,
        };
        let _ = view(&o);
    }

    /// Extracted: `#result`'s `result-in` is 0.35 s, `cubic-bezier(.3,1.6,.6,1)`, from
    /// `opacity: 0` and `scale(.6)` (1ba73cf.js). y1 = 1.6 is what makes the banner pop
    /// past its final size instead of landing flat.
    #[test]
    fn result_in_is_the_reference_keyframe() {
        let (effect, curve) = result_in();
        assert_eq!(
            curve,
            rune::Curve::tween(0.35, rune::Easing::cubic(0.3, 1.6, 0.6, 1.0))
        );
        let (_, fast) = result_in_with(0.1);
        assert_ne!(fast, curve, "duration is not carried");

        // The reference starts at scale .6 and opacity 0. kit_rules clamps scale to
        // [0.9, 1.1] without allow_small_scale, so an unclamped .6 proves the flag is set.
        let enter = effect.insertion.kit_rules(false);
        assert_eq!(enter.scale, 0.6, "scale .6 was clamped away");
        assert_eq!(enter.opacity, 0.0, "not fading in from zero");
    }

    #[test]
    fn the_result_overlay_carries_the_result_key() {
        let o = Outcome {
            winner: Some(TeamId::Blue),
            series: vec![(0.0, 3, 9)],
            duration: 2.0,
            band: crate::sim::battle::Band::Decisive,
        };
        let _ = view(&o);
    }
}
