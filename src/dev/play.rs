//! `--demo-play`: the whole UI journey driven by the same pointer and key events a
//! person produces, through the real app runtime.
//!
//! Nothing here sets application state directly: every step queues input on the
//! runtime and lets a frame dispatch it to the normal handlers, so the palette hit
//! tests, the team switch and the result card's buttons all run for real.

use super::e2e_support::{self, DT};
use crate::app::AppState;
use crate::types::Screen;
use rune::{Key, Runtime};

/// One named step of the journey and the frames it drove.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub name: &'static str,
    pub frames: u64,
}

/// What the journey reached: every stage, the screens it passed and the click proofs.
#[derive(Debug, Default)]
pub struct Playback {
    pub stages: Vec<Stage>,
    pub screens: Vec<Screen>,
    /// The chip the pointer clicked, and the brush the app actually selected.
    pub chip_clicked: u32,
    pub selected_after_chip: usize,
    /// The toggle's value after its click: whether it switched mode, whether it kept the
    /// drawing, and whether the clear button then emptied the field.
    pub team_after_toggle: bool,
    pub kept_by_team: bool,
    pub cleared_by_clear: bool,
    /// Frames the two battles took, and whether each screen drew.
    pub battle_frames: u32,
    pub rematch_frames: u32,
    pub battle_drew: bool,
    pub result_drew: bool,
    pub closed_to_editor: bool,
}

impl Playback {
    /// Total frames the whole journey drove.
    pub fn frames(&self) -> u64 {
        self.stages.iter().map(|s| s.frames).sum()
    }
}

/// Drives the full journey on `rt` and returns its trace.
///
/// Each assertion is a gate: a click that misses its element, a screen that does not
/// draw or a panic fails the step instead of being recorded as success.
#[track_caller]
pub fn play(rt: &mut Runtime<AppState>) -> Playback {
    let mut out = Playback::default();
    let stage = |out: &mut Playback, name: &'static str, frames: u64| {
        out.stages.push(Stage { name, frames });
    };

    rt.frame(0.0);
    stage(&mut out, "editor", 1);
    e2e_support::step(rt, Screen::Editor, "canvas");
    out.screens.push(rt.state.screen);

    // A drag on the canvas: the same pointer sequence a hand makes.
    let frames = e2e_support::drag(rt, (200.0, 320.0), (420.0, 320.0));
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        1,
        "the drag landed no stroke"
    );
    stage(&mut out, "drag-squad", frames);
    e2e_support::step(rt, Screen::Editor, "canvas");

    // A different palette chip: the selected brush must become the one clicked.
    let chip = crate::ui::palette::brushes_for_tab(rt.state.editor.tab_index)[1]
        .id
        .0;
    assert_ne!(
        rt.state.editor.selected_brush as u32, chip,
        "chip {chip} is already selected"
    );
    let frames = e2e_support::click(rt, &format!("chip-{chip}"));
    assert_eq!(
        rt.state.editor.selected_brush, chip as usize,
        "the click missed chip-{chip}"
    );
    out.chip_clicked = chip;
    out.selected_after_chip = rt.state.editor.selected_brush;
    stage(&mut out, "click-chip", frames);
    e2e_support::step(rt, Screen::Editor, "canvas");

    // And back to the first chip: another real press on the palette, and it keeps
    // the round a quick, balanced one instead of a flamethrower mirror.
    let frames = e2e_support::click(rt, "chip-0");
    assert_eq!(
        rt.state.editor.selected_brush, 0,
        "the second chip click missed chip-0"
    );
    stage(&mut out, "click-chip-again", frames);

    // The team toggle: a real press on the pill switches mode and keeps the drawing, since
    // the reference clears its sim, not the player's strokes (`c3e6031.pretty.js:10410-10414`).
    let frames = e2e_support::click(rt, "team-toggle");
    out.team_after_toggle = rt.state.editor.team_battle;
    out.kept_by_team = !rt.state.editor.drawing.strokes.is_empty();
    assert!(
        out.team_after_toggle,
        "the toggle click did not switch team mode"
    );
    assert!(out.kept_by_team, "team mode must keep the player's drawing");
    stage(&mut out, "click-team-toggle", frames);

    // Empty the field through the toolbar's brush button, as a player would, so the two
    // squads drawn next are the only ink the team round fights on.
    let frames = e2e_support::click(rt, "icon-clear");
    out.cleared_by_clear = rt.state.editor.drawing.strokes.is_empty();
    assert!(
        out.cleared_by_clear,
        "the clear button must empty the field"
    );
    stage(&mut out, "click-clear", frames);

    // Both squads again after the switch, then Enter builds a held team round.
    let frames = e2e_support::draw_two_squads(rt);
    stage(&mut out, "draw-two-squads", frames);
    let frames = e2e_support::press(rt, Key::Enter);
    e2e_support::step(rt, Screen::Battle, "battle");
    out.screens.push(rt.state.screen);
    assert!(
        rt.state
            .battle
            .as_ref()
            .map(|b| !b.started)
            .unwrap_or(false),
        "a team round comes up held"
    );
    assert!(
        e2e_support::has(rt, "start"),
        "a held round must show Start"
    );
    out.battle_drew = e2e_support::has(rt, "battle");
    stage(&mut out, "enter-battle", frames);

    // Enter again is Start; then the window's own poll runs the fight out.
    let frames = e2e_support::press(rt, Key::Enter);
    assert!(
        rt.state.battle.as_ref().map(|b| b.started).unwrap_or(false),
        "Enter must release the hold"
    );
    out.battle_frames = e2e_support::run_to_result(rt);
    out.screens.push(rt.state.screen);
    let frames = frames + u64::from(out.battle_frames);
    stage(&mut out, "battle", frames);

    // The result card draws, then its own buttons are pressed by pointer.
    for _ in 0..3 {
        rt.frame(DT);
    }
    out.result_drew = e2e_support::has(rt, "result") && e2e_support::has(rt, "report-chart");
    assert!(out.result_drew, "the result card did not draw");
    e2e_support::step(rt, Screen::Result, "result");

    let frames = 3 + e2e_support::click(rt, "result-action-New battle");
    e2e_support::step(rt, Screen::Battle, "battle");
    out.screens.push(rt.state.screen);
    assert!(
        rt.state
            .battle
            .as_ref()
            .map(|b| !b.started)
            .unwrap_or(false),
        "the rematch is a held team round"
    );
    stage(&mut out, "result-new-battle", frames);

    let frames = e2e_support::press(rt, Key::Enter);
    assert!(
        rt.state.battle.as_ref().map(|b| b.started).unwrap_or(false),
        "Enter must start the rematch"
    );
    out.rematch_frames = e2e_support::run_to_result(rt);
    out.screens.push(rt.state.screen);
    let frames = frames + u64::from(out.rematch_frames);
    stage(&mut out, "rematch", frames);

    for _ in 0..3 {
        rt.frame(DT);
    }
    let frames = 3 + e2e_support::click(rt, "result-action-Close");
    e2e_support::step(rt, Screen::Editor, "canvas");
    out.screens.push(rt.state.screen);
    out.closed_to_editor = rt.state.screen == Screen::Editor;
    stage(&mut out, "result-close", frames);
    out
}
