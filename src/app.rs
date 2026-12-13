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
    /// The extracted `startRound()` (`c3e6031.pretty.js:10427-10432`): release the
    /// holding gate so the sim begins ticking, clearing pause and playing the click.
    /// The Start button, and `Enter` on the battle screen, both call this.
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

    /// The extracted `setTeams(t)` (`c3e6031.pretty.js:10410-10414`): the reference clears its
    /// **sim** (`t && this.sim.clear()`), which empties the field of spawned units while the
    /// drawing stays on the canvas, and re-holds the round (`setHolding(t)`) so the next Start
    /// spawns from that same drawing.
    ///
    /// The drawing must survive here for the same reason: it is the player's work, and the
    /// battle built from it on Start is already re-spawned each time (`start_battle`), so
    /// nothing needs clearing. Wiping the strokes would throw away the drawing the reference
    /// keeps, which is what a player lost before this.
    pub fn sync_team_mode(&mut self) {
        if self.screen != Screen::Editor || self.editor.team_battle == self.team_applied {
            return;
        }
        self.team_applied = self.editor.team_battle;
    }

    /// Splits the drawing at the midline, then builds the battle the toggle selects.
    ///
    /// The hold is **team-mode only**. In the reference `sim.holding` starts `false`
    /// (`:6803`) and only `setTeams` (`:10414`) and `clear` (`:10435`) ever set it, so a
    /// normal round is already running when its units appear and needs no Start, while a
    /// team round is spawned and drawn but frozen until Start (`:6169`, `:6690`).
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
            // The report card's highlight tiles read the kill list, so a real battle keeps it.
            b.world.records.kills.enabled = true;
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
        // Whatever mode this round was built for is now the applied one, so returning
        // to the editor does not re-clear a drawing that was never switched.
        self.team_applied = self.editor.team_battle;
    }

    /// Routes to the result screen once the sim reports a winner, keeping its alive series.
    ///
    /// The report is built **here and only here**, from the finished battle, in the same
    /// guarded block that first sets [`Self::outcome`]: one battle gets one outcome and one
    /// tally, and a later frame returns on the guard without rebuilding either.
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
        // The round is over, and a paused step can be the tick that finished it; pause cannot
        // outlive the round it froze.
        self.paused = false;
        self.screen = Screen::Result;
    }

    /// The mute toggle: `m` flips the flag, hands it to the engine, and writes it once
    /// — the reference's `toggleMute` (`c3e6031.pretty.js:7982-7997`), whose
    /// `localStorage.setItem` runs on every toggle and only then.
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
        // Pause belongs to the round, not the app: leaving the field clears it with the rest of
        // the round state, so the editor never draws a PAUSED pill over a surface that still
        // draws and erases (docs/reports/2026-12-10-battle-screen-audit.md, F2).
        self.paused = false;
        self.screen = Screen::Editor;
    }
}

/// Splits strokes by their centroid against the midline: left is Red, right is Blue.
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
