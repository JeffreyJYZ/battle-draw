//! The app's view: one screen at a time, Editor -> Battle -> Result.

use super::AppState;
use crate::battle::view as battle_view;
use crate::types::Screen;
use crate::ui::result;
use crate::ui::result_theme as rt;
use rune::{Cx, El, col, el, text};

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let viewport = cx.window_size();
    match s.screen {
        Screen::Editor => crate::editor::view(s, cx),
        Screen::Battle => match &s.battle {
            Some(b) => crate::ui::battle_debug::decorate(
                battle_view::render(b, s.paused, s.muted, s.audio_error.as_deref(), viewport),
                b,
                s,
                viewport,
            ),
            None => text("no battle").key("none"),
        },
        Screen::Result => match (&s.outcome, &s.report) {
            (Some(o), Some(r)) => {
                // The result is an overlay: the bundle keeps the fight's last canvas frame,
                // tints the whole viewport and puts the card on top. Our sim is already
                // stopped on this screen, so that frame is frozen, not ticked behind the card.
                let mut root = col().key("result-overlay").w_full().h_full();
                if let Some(b) = &s.battle {
                    root = root.child(battle_view::field_only(b));
                }
                root.child(
                    el().key("result-scrim")
                        .w_full()
                        .h_full()
                        .absolute(0.0, 0.0)
                        .fill(rt::scrim()),
                )
                .child(result::view_overlay_at(o, r, viewport).absolute(0.0, 0.0))
            }
            (Some(o), None) => result::view(o),
            (None, _) => text("no result").key("none"),
        },
    }
}

#[cfg(test)]
#[path = "app_view_tests.rs"]
mod tests;
