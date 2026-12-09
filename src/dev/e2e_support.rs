//! The driving half of the end-to-end journey: the app under test and the real
//! pointer/key helpers, each one queuing an input event and letting a frame dispatch it.

use crate::app::{self, AppState};
use crate::run;
use crate::types::Screen;
use crate::ui::theme;
use rune::{App, AppSpec, Env, Key, KeyEvent, Mods, Runtime};

pub const DT: f64 = 1.0 / 60.0;

/// The app `main` builds at `state`, headless: the same spec, handlers and view, no window.
pub fn app(state: AppState) -> Runtime<AppState> {
    let spec = AppSpec::<AppState> {
        poll: Some(run::poll),
        on_key: Some(run::on_key),
        fonts: theme::FONTS,
        families: ("Roboto", "ui-monospace"),
        ..AppSpec::new(
            "Battle Draw",
            (crate::W, crate::H),
            AppState::headless,
            app::view,
        )
    };
    App::new(spec)
        .titlebar(crate::ui::topbar::window_titlebar())
        .init(move || state)
        .headless_runtime((crate::W, crate::H), Env::default())
}

/// Keys of the elements that are really on screen: an element playing its exit
/// transition stays listed, so it must not read as present.
pub fn keys(rt: &Runtime<AppState>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .collect()
}

pub fn has(rt: &Runtime<AppState>, key: &str) -> bool {
    keys(rt).iter().any(|k| k == key)
}

/// The screen is the one expected, its root element is drawn, and nothing panicked.
#[track_caller]
pub fn step(rt: &Runtime<AppState>, screen: Screen, root: &str) {
    assert_eq!(rt.state.screen, screen, "wrong screen");
    let keys = keys(rt);
    assert!(
        keys.iter().any(|k| k == root),
        "expected {root} on {screen:?}, got {keys:?}"
    );
    assert!(
        rt.panic_report().is_none(),
        "the app panicked: {:?}",
        rt.panic_report()
    );
}

/// Queues one key press and dispatches it; returns the frames driven.
pub fn press(rt: &mut Runtime<AppState>, key: Key) -> u64 {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(DT);
    1
}

/// Types one text key; returns the frames driven.
#[cfg_attr(not(test), allow(dead_code))]
pub fn text(rt: &mut Runtime<AppState>, s: &str) -> u64 {
    press(rt, Key::Text(s.into()))
}

/// Pointer down, one move, pointer up: one stroke through the canvas drag handler.
/// Returns the frames driven.
pub fn drag(rt: &mut Runtime<AppState>, from: (f32, f32), to: (f32, f32)) -> u64 {
    rt.pointer_move(from.0, from.1);
    rt.frame(DT);
    rt.pointer_down(from.0, from.1);
    rt.frame(DT);
    rt.pointer_move(to.0, to.1);
    rt.frame(DT);
    rt.pointer_up(to.0, to.1);
    rt.frame(DT);
    4
}

/// One squad each side of the midline, drawn where a player would; returns the frames driven.
pub fn draw_two_squads(rt: &mut Runtime<AppState>) -> u64 {
    let mut frames = drag(rt, (200.0, 320.0), (420.0, 320.0));
    frames += drag(rt, (860.0, 320.0), (1080.0, 320.0));
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "both drags must land as strokes"
    );
    assert!(
        rt.state
            .editor
            .drawing
            .strokes
            .iter()
            .all(|s| s.points.len() >= 2),
        "a drag must land both its points, not a click"
    );
    frames
}

/// Move, press and release at one point: a real click through the hit test.
/// Returns the frames driven.
pub fn click_at(rt: &mut Runtime<AppState>, x: f32, y: f32) -> u64 {
    rt.pointer_move(x, y);
    rt.frame(DT);
    rt.pointer_down(x, y);
    rt.frame(DT);
    rt.pointer_up(x, y);
    rt.frame(DT);
    3
}

/// Clicks the drawn centre of the element keyed `key`, as a person would.
/// Returns the frames driven.
#[track_caller]
pub fn click(rt: &mut Runtime<AppState>, key: &str) -> u64 {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no drawn element {key:?}"));
    click_at(rt, x, y)
}

/// Runs the battle out through the window's own poll; returns the frames driven.
pub fn run_to_result(rt: &mut Runtime<AppState>) -> u32 {
    let mut frames = 0;
    while rt.state.screen == Screen::Battle {
        rt.frame(DT);
        frames += 1;
        assert!(
            frames < 60 * 60 * 5,
            "the round never reached a result: {}",
            rt.state
                .battle
                .as_ref()
                .map(|b| format!(
                    "time={:.1} done={} winner={:?} left={} right={} units={}",
                    b.world.time,
                    b.done,
                    b.winner,
                    b.world.alive_of(0),
                    b.world.alive_of(1),
                    b.world.units.len()
                ))
                .unwrap_or_else(|| "no battle".into())
        );
    }
    step(rt, Screen::Result, "result");
    assert!(
        rt.state.outcome.is_some(),
        "the result screen has no outcome"
    );
    frames
}
