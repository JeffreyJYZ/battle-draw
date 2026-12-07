//! App state machine: Editor -> Battle -> Result, and the view for each screen.

use crate::audio::{Engine, Sfx};
use crate::battle::view as battle_view;
use crate::editor;
use crate::sim::battle::Battle;
use crate::sim::clock::Clock;
use crate::types::{Drawing, Screen, Stroke, Vec2};
use crate::ui::result::{self, Outcome, TeamId};
use rune::{Cx, El, text};

/// The dotted midline the two teams are split on.
pub const MIDLINE_X: f32 = crate::ui::theme::CANVAS_W * 0.5;

pub struct AppState {
    pub screen: Screen,
    pub editor: editor::EditorState,
    pub battle: Option<Battle>,
    pub outcome: Option<Outcome>,
    pub clock: Clock,
    pub last_time: Option<f64>,
    pub paused: bool,
    pub muted: bool,
    pub seed: u64,
    pub ticks: u64,
    pub audio: crate::audio::Engine,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self::with_audio(Engine::from_args())
    }

    /// The demo and any headless path build with the device off: `--no-audio` behaviour
    /// without reading argv, so a test binary or CI never opens an output device.
    pub fn headless() -> Self {
        Self::with_audio(Engine::new(false))
    }

    fn with_audio(audio: Engine) -> Self {
        Self {
            screen: Screen::Editor,
            editor: editor::EditorState::new(),
            battle: None,
            outcome: None,
            clock: Clock::new(),
            last_time: None,
            paused: false,
            muted: false,
            seed: 1,
            ticks: 0,
            audio,
        }
    }

    /// Splits the drawing at the midline, then builds the battle the toggle selects.
    pub fn start_battle(&mut self) {
        let (left, right) = split_at_midline(&self.editor.drawing);
        self.battle = Some(if self.editor.team_battle {
            Battle::new_team(&left, &right, self.seed)
        } else {
            Battle::new_normal(&left, &right, self.seed)
        });
        if let Some(b) = self.battle.as_mut() {
            b.world.sounds.clear();
        }
        // A new fight starts with no flash, pop or debris carried over from the last.
        crate::battle::effects::reset();
        self.outcome = None;
        self.paused = false;
        self.clock = Clock::new();
        self.last_time = None;
        self.ticks = 0;
        self.screen = Screen::Battle;
        self.seed = self.seed.wrapping_add(1);
    }

    /// Routes to the result screen once the sim reports a winner, keeping its alive series.
    pub fn finish_if_done(&mut self) {
        let Some(b) = &self.battle else { return };
        if !b.done || self.outcome.is_some() {
            return;
        }
        let winner = match b.winner {
            Some(0) => Some(TeamId::Red),
            Some(1) => Some(TeamId::Blue),
            _ => None,
        };
        self.outcome = Some(Outcome {
            winner,
            series: b.world.samples.clone(),
            duration: b.duration,
        });
        self.audio.play(Sfx::Victory);
        self.screen = Screen::Result;
    }

    /// The mute toggle: `m` flips the flag and hands it to the engine.
    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        self.audio.set_muted(self.muted);
    }

    pub fn rematch(&mut self) {
        self.start_battle();
    }

    pub fn back_to_editor(&mut self) {
        self.battle = None;
        self.outcome = None;
        self.screen = Screen::Editor;
    }
}

/// Splits strokes by their centroid against the midline: left is Red, right is Blue.
pub fn split_at_midline(d: &Drawing) -> (Drawing, Drawing) {
    let mut left = Drawing {
        strokes: Vec::new(),
    };
    let mut right = Drawing {
        strokes: Vec::new(),
    };
    for st in &d.strokes {
        let cx = st.points.iter().map(|p| p.x).sum::<f32>() / st.points.len().max(1) as f32;
        let side = if cx < MIDLINE_X {
            &mut left
        } else {
            &mut right
        };
        side.strokes.push(st.clone());
    }
    (left, right)
}

/// A horizontal stroke on `y`, for tests and the demo.
pub fn stroke(brush: u32, x0: f32, x1: f32, y: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
        width: 12.0,
        brush,
    }
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let viewport = cx.window_size();
    match s.screen {
        Screen::Editor => {
            let mut ecx = cx.retype::<editor::EditorState>();
            let e = editor::view(&s.editor, &mut ecx);
            cx.absorb(ecx);
            e
        }
        Screen::Battle => match &s.battle {
            Some(b) => battle_view::render(b, s.paused, s.muted, viewport),
            None => text("no battle").key("none"),
        },
        Screen::Result => match &s.outcome {
            Some(o) => result::view(o),
            None => text("no result").key("none"),
        },
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "app_tests_audio.rs"]
mod audio_tests;
