//! The app's view: one screen at a time, Editor -> Battle -> Result.

use super::AppState;
use crate::battle::view as battle_view;
use crate::types::Screen;
use crate::ui::result;
use rune::{Cx, El, text};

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
            (Some(o), Some(r)) => result::view_with_at(o, r, viewport),
            (Some(o), None) => result::view(o),
            (None, _) => text("no result").key("none"),
        },
    }
}
