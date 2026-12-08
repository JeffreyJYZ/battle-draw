//! Headless startup: the app built exactly as `main` builds it must register
//! its handlers and render one frame, with no window and no event loop.

use rune::{Env, Runtime};

/// The startup runtime: `AppState::new` and `app::view` are the pair
/// `main` hands to `rune::run`, at the same window size.
fn startup() -> Runtime<crate::app::AppState> {
    Runtime::new(
        crate::app::AppState::new(),
        crate::app::view,
        (crate::W, crate::H),
        Env::default(),
    )
}

#[test]
fn startup_registers_handlers_and_renders_one_frame() {
    let mut rt = startup();
    rt.frame(0.0);
    // A window's first frame carries the pointer entering at its last known
    // position; that pointer move is what dispatched the editor handler and
    // panicked at the tip.
    rt.pointer_move(crate::W * 0.5, crate::H * 0.5);
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state.editor.cursor.visible,
        "the startup pointer move never reached the editor canvas"
    );
    let keys: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    assert!(
        keys.iter().any(|k| k == "canvas"),
        "the startup frame did not register the editor canvas: {keys:?}"
    );
    assert!(
        keys.iter().any(|k| k == "chrome"),
        "the startup frame did not register the editor chrome: {keys:?}"
    );
}

#[test]
fn startup_survives_a_press_on_the_editor_canvas() {
    let mut rt = startup();
    rt.frame(0.0);
    rt.pointer_move(crate::W * 0.5, crate::H * 0.5);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(crate::W * 0.5, crate::H * 0.5);
    rt.frame(2.0 / 60.0);
    rt.pointer_up(crate::W * 0.5, crate::H * 0.5);
    rt.frame(3.0 / 60.0);
    assert!(!rt.elements().is_empty());
}

#[test]
fn startup_chrome_handlers_reach_the_app_state() {
    let mut rt = startup();
    rt.frame(0.0);
    rt.click("team-toggle");
    assert!(
        rt.state.editor.team_battle,
        "the team toggle did not reach the editor state"
    );
}
