//! App state machine: Editor -> Battle -> Result. The view lives in `app_view.rs`.

use crate::audio::Sfx;
use crate::editor;
use crate::prefs::MutePref;
use crate::sim::battle::Battle;
use crate::sim::clock::Clock;
use crate::types::Screen;
use crate::ui::result::{Outcome, Report, TeamId};

/// The dotted midline the two teams are split on.
pub const MIDLINE_X: f32 = crate::ui::theme::CANVAS_W * 0.5;

pub struct AppState {
    pub screen: Screen,
    pub editor: editor::EditorFields,
    pub battle: Option<Battle>,
    pub outcome: Option<Outcome>,
    /// Both teams' per-unit tallies, built once from the finished battle beside
    /// [`Self::outcome`] and never rebuilt, so the card's rows cannot drift mid-screen.
    pub report: Option<Report>,
    pub clock: Clock,
    pub last_time: Option<f64>,
    pub paused: bool,
    pub muted: bool,
    /// Why the audio device could not be built, read once at launch and held here so the
    /// UI does not query the engine every frame. `None` when audio works or is disabled.
    pub audio_error: Option<String>,
    pub seed: u64,
    pub ticks: u64,
    pub audio: crate::audio::Engine,
    /// The persisted mute flag: read once here, written only on a toggle.
    pub mute_pref: MutePref,
    /// The team-mode value the field was last built for. The switch lives in the
    /// editor, so the app watches the edge here and applies the bundle's rule once.
    pub team_applied: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// The editor screen's widgets were written against `EditorState`; reaching
/// its fields from the app state keeps that code unchanged while every handler
/// still downcasts to the one state the window registers.
impl std::ops::Deref for AppState {
    type Target = editor::EditorFields;

    fn deref(&self) -> &Self::Target {
        &self.editor
    }
}

impl std::ops::DerefMut for AppState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.editor
    }
}

impl AppState {
    /// Extracted `startRound()` (`c3e6031.pretty.js:10427-10432`): release the
    /// hold, clear pause and click. Both the Start button and Enter call this.
    pub fn start_round(&mut self) {
        let Some(b) = self.battle.as_mut() else {
            return;
        };
        if b.started {
            return;
        }
        b.started = true;
        self.paused = false;
        self.audio.play(Sfx::UiClick);
    }

    /// The extracted `setTeams(t)` (`c3e6031.pretty.js:10410-10414`) clears
    /// the sim and re-holds, never the player's drawing: the battle is rebuilt
    /// from those strokes on every Start.
    pub fn sync_team_mode(&mut self) {
        if self.screen != Screen::Editor || self.editor.team_battle == self.team_applied {
            return;
        }
        self.team_applied = self.editor.team_battle;
        // Mirror the rest of the bundle's `setTeams(t)` batch
        // (`c3e6031.pretty.js:10410-10414`) where this app has state: the kill
        // ring follows the mode and a switch back into teams re-holds. On the
        // editor screen there is normally no spawned sim to clear, so the
        // clear step is inert here, as it is for every toggle before Start.
        if let Some(b) = self.battle.as_mut() {
            b.world.records.kills.enabled = self.editor.team_battle;
            if self.editor.team_battle {
                b.started = false;
            }
        }
    }

    /// Splits each stroke by its start x and builds the selected battle. The
    /// hold is team-mode only: the reference's `holding` starts false (`:6803`)
    /// and only `setTeams`/`clear` set it, so a normal round runs at once.
    pub fn start_battle(&mut self) {
        let teams = self.editor.team_battle;
        let (left, right) = split_at_midline(&self.editor.drawing);
        self.battle = Some(if teams {
            Battle::new_team(&left, &right, self.seed)
        } else {
            Battle::new_normal(&left, &right, self.seed)
        });
        if let Some(b) = self.battle.as_mut() {
            b.world.sounds.clear();
            // Bundle `setTeams(t)` sets `kills.enabled = t`
            // (`c3e6031.pretty.js:10413`): only a team round records kills.
            b.world.records.kills.enabled = teams;
            // Drawing is the trigger in normal mode: nothing holds the units back.
            b.started = !teams;
        }
        // A new fight starts with no flash, pop or debris carried over from the last.
        crate::battle::effects::reset();
        // The editor's ring was aimed at the drawing surface; the battle's field draws its own
        // ring once the pointer moves, so the last canvas position must not show here.
        self.editor.cursor = editor::BrushCursor::hidden();
        self.outcome = None;
        self.report = None;
        self.paused = false;
        self.clock = Clock::new();
        self.last_time = None;
        self.ticks = 0;
        self.screen = Screen::Battle;
        self.seed = self.seed.wrapping_add(1);
        // The built mode is the applied one, so returning does not re-clear.
        self.team_applied = self.editor.team_battle;
    }

    /// Routes to the result screen on a winner and builds the report once, in
    /// the same guarded block that first sets [`Self::outcome`].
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
        self.report = Some(Report::from_battle(b));
        self.outcome = Some(Outcome {
            winner,
            series: b.world.samples.clone(),
            duration: b.duration,
            band: b.band(),
            kills: b.world.records.kills.iter_records().copied().collect(),
        });
        self.audio.play(Sfx::Victory);
        // A paused step can finish a round; pause cannot outlive it.
        self.paused = false;
        self.screen = Screen::Result;
    }

    /// The mute toggle (`c3e6031.pretty.js:7982-7997`): flip, hand to the
    /// engine and persist once, as the reference's `setItem` does.
    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        self.audio.set_muted(self.muted);
        self.mute_pref.store(self.muted);
    }

    pub fn rematch(&mut self) {
        self.start_battle();
    }

    pub fn back_to_editor(&mut self) {
        self.battle = None;
        self.outcome = None;
        self.report = None;
        // Pause belongs to the round, so leaving the field clears it too.
        self.paused = false;
        self.screen = Screen::Editor;
    }
}

/// Splits each stroke by its first point's x against the midline, as the
/// bundle's `teamAt(startX)` does (`c3e6031.pretty.js:9581`).
pub use crate::app_geometry::{split_at_midline, stroke};

#[path = "app_view.rs"]
mod app_view;
pub use app_view::view;

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "app_tests_report.rs"]
mod report_tests;

#[cfg(test)]
#[path = "app_tests_audio.rs"]
mod audio_tests;
