//! The driving half of the end-to-end journey: the app under test and the real
//! pointer/key helpers, each one queuing an input event and letting a frame dispatch it.

use crate::app::{self, AppState};
use crate::prefs::MutePref;
use crate::run;
use crate::types::Screen;
use crate::ui::theme;
use rune::{App, AppSpec, Env, Key, KeyEvent, Mods, Runtime};

pub const DT: f64 = 1.0 / 60.0;

/// The app `main` builds, with the mute preference kept off the user's own file.
pub fn app(prefs: std::path::PathBuf) -> Runtime<AppState> {
    let state = AppState::for_test(MutePref::at(prefs));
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

pub fn press(rt: &mut Runtime<AppState>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(DT);
}

pub fn text(rt: &mut Runtime<AppState>, s: &str) {
    press(rt, Key::Text(s.into()));
}

/// Pointer down, one move, pointer up: one stroke through the canvas drag handler.
fn drag(rt: &mut Runtime<AppState>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.frame(DT);
    rt.pointer_down(from.0, from.1);
    rt.frame(DT);
    rt.pointer_move(to.0, to.1);
    rt.frame(DT);
    rt.pointer_up(to.0, to.1);
    rt.frame(DT);
}

/// One squad each side of the midline, drawn where a player would.
pub fn draw_two_squads(rt: &mut Runtime<AppState>) {
    drag(rt, (200.0, 320.0), (420.0, 320.0));
    drag(rt, (860.0, 320.0), (1080.0, 320.0));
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
}

pub fn run_to_result(rt: &mut Runtime<AppState>) {
    let mut frames = 0;
    while rt.state.screen == Screen::Battle {
        rt.frame(DT);
        frames += 1;
        assert!(frames < 60 * 60 * 5, "the round never reached a result");
    }
    step(rt, Screen::Result, "result");
    assert!(
        rt.state.outcome.is_some(),
        "the result screen has no outcome"
    );
}
