//! The input matrix: the reference's key chain gated by the screen in front of the player
//! (docs/reports/2026-12-10-battle-screen-audit.md, F4/F5), this app's own additions, and every
//! pointer gesture, all through the real `run::on_key` and the canvas's own drag/wheel handlers.
//!
//! Each case diffs a full [`Snap`] of the input-visible state around one gesture, so the
//! gesture's own effect must appear and every other field must stay put. A key the reference
//! ignores is asserted with an empty allowance: nothing may move. Every gesture is a queued input
//! event dispatched by a frame, never a call into `AppState`.
//!
//! The suites are split so no file outgrows the house cap; this hub holds the state snapshot, the
//! diff helpers and the builders they share. It hangs off the binary's root, not `run`, because
//! `dev::e2e_support` is a binary-only module.

use crate::app::AppState;
use crate::dev::e2e_support::{DT, app, draw_two_squads, press, run_to_result as finish, text};
use crate::types::Screen;
use rune::{Key, KeyEvent, Mods, Runtime, Tx};

#[path = "run_keys_tests_screens.rs"]
mod screens;

#[path = "run_keys_tests_chain.rs"]
mod chain;

#[path = "run_keys_tests_chain_toolbar.rs"]
mod chain_toolbar;

#[path = "run_keys_tests_additions.rs"]
mod additions;

#[path = "run_keys_tests_pointer.rs"]
mod pointer_editor;

#[path = "run_keys_tests_pointer_battle.rs"]
mod pointer_battle;

#[path = "run_keys_tests_scroll.rs"]
mod scroll;

#[path = "run_keys_tests_gate.rs"]
mod gate;

/// Every field an input can move, so one gesture can be diffed against all of them.
#[derive(Debug)]
struct Snap {
    screen: Screen,
    strokes: usize,
    in_flight: bool,
    brush: f32,
    selected: usize,
    tab: usize,
    erase_mode: bool,
    erasing: bool,
    team: bool,
    paused: bool,
    muted: bool,
    prefs: u64,
    stats: bool,
    ticks: u64,
    time: f32,
    started: bool,
    alive: usize,
    done: bool,
    outcome: bool,
    seed: u64,
}

fn snap(rt: &Runtime<AppState>) -> Snap {
    let s = &rt.state;
    let b = s.battle.as_ref();
    Snap {
        screen: s.screen,
        strokes: s.editor.drawing.strokes.len(),
        in_flight: s.editor.current_stroke.is_some(),
        brush: s.editor.brush_size,
        selected: s.editor.selected_brush,
        tab: s.editor.tab_index,
        erase_mode: s.editor.erase_mode,
        erasing: s.editor.erasing,
        team: s.editor.team_battle,
        paused: s.paused,
        muted: s.muted,
        prefs: s.mute_pref.writes(),
        stats: s.editor.debug_stats.open(),
        ticks: s.ticks,
        time: b.map_or(0.0, |b| b.world.time),
        started: b.is_some_and(|b| b.started),
        alive: b.map_or(0, |b| b.world.units.iter().filter(|u| u.alive).count()),
        done: b.is_some_and(|b| b.done),
        outcome: s.outcome.is_some(),
        seed: s.seed,
    }
}

impl Snap {
    fn same(&self, o: &Snap) -> Vec<(&'static str, bool)> {
        vec![
            ("screen", self.screen == o.screen),
            ("strokes", self.strokes == o.strokes),
            ("in_flight", self.in_flight == o.in_flight),
            ("brush", self.brush == o.brush),
            ("selected", self.selected == o.selected),
            ("tab", self.tab == o.tab),
            ("erase_mode", self.erase_mode == o.erase_mode),
            ("erasing", self.erasing == o.erasing),
            ("team", self.team == o.team),
            ("paused", self.paused == o.paused),
            ("muted", self.muted == o.muted),
            ("prefs", self.prefs == o.prefs),
            ("stats", self.stats == o.stats),
            ("ticks", self.ticks == o.ticks),
            ("time", self.time == o.time),
            ("started", self.started == o.started),
            ("alive", self.alive == o.alive),
            ("done", self.done == o.done),
            ("outcome", self.outcome == o.outcome),
            ("seed", self.seed == o.seed),
        ]
    }
}

/// Nothing moved.
#[track_caller]
fn unchanged(before: &Snap, after: &Snap) {
    changed_only(before, after, &[]);
}

/// Only the named fields may differ; every other field is asserted equal.
#[track_caller]
fn changed_only(before: &Snap, after: &Snap, allowed: &[&str]) {
    for (name, same) in before.same(after) {
        if allowed.contains(&name) {
            continue;
        }
        assert!(
            same,
            "{name} moved with only {allowed:?}: {before:?} -> {after:?}"
        );
    }
}

fn editor() -> Runtime<AppState> {
    let mut rt = app(AppState::headless());
    rt.frame(0.0);
    rt
}

/// A wheel, sent the way the host sends it: `Runtime::wheel` is the scroll-only shortcut and
/// never reaches an `on_wheel` handler without a scroll viewport under the pointer.
fn wheel(rt: &mut Runtime<AppState>, dy: f32) {
    rt.wheel_event(rune::WheelEvent::new(0.0, dy).at(300.0, 300.0));
    rt.frame(DT);
}

fn running_battle() -> Runtime<AppState> {
    let mut rt = editor();
    draw_two_squads(&mut rt);
    press(&mut rt, Key::Enter);
    assert!(
        rt.state.battle.as_ref().unwrap().started,
        "normal mode is never held"
    );
    rt
}

/// A paused running round: the frame loop banks no time, so a gesture is the only thing that can
/// move a field.
fn paused_battle() -> Runtime<AppState> {
    let mut rt = running_battle();
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.paused);
    rt
}

/// Team mode through its own key, the drawing redone, then Enter: a held round.
fn held_battle() -> Runtime<AppState> {
    let mut rt = editor();
    draw_two_squads(&mut rt);
    text(&mut rt, "t");
    rt.frame(DT);
    // Team mode keeps the drawing (`c3e6031.pretty.js:10410-10414` clears the sim, not the
    // strokes), so empty the field with its own key before drawing the team squads.
    text(&mut rt, "c");
    rt.frame(DT);
    draw_two_squads(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.screen, Screen::Battle);
    assert!(
        !rt.state.battle.as_ref().unwrap().started,
        "a team round is held"
    );
    rt
}

/// Through every screen to the result card, with the outcome and the tally built.
fn result() -> Runtime<AppState> {
    let mut rt = running_battle();
    finish(&mut rt);
    rt
}
