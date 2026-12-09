//! Battle Draw.

use rune::{App, AppSpec, Cx, El};

mod app;
mod app_geometry;
mod audio;
mod battle;
mod data;
mod demo;
mod demo_rows;
mod dev;
mod editor;
mod prefs;
mod run;
mod sim;
mod types;
mod ui;
mod visuals;

#[cfg(test)]
#[path = "test_alloc.rs"]
mod test_alloc;

const W: f32 = 1280.0;
const H: f32 = 720.0;

fn view(s: &app::AppState, cx: &mut Cx<app::AppState>) -> El {
    app::view(s, cx)
}

/// The one app spec every launch runs: the same window title and size for a normal
/// launch, `--demo`, `--demo-play` and both `--demo-window` screens.
fn app_spec() -> AppSpec<app::AppState> {
    AppSpec::<app::AppState> {
        poll: Some(run::poll),
        on_key: Some(run::on_key),
        // Luckiest Guy for the wordmark, title and result banner; Roboto for body text
        // (`ui::theme::DISPLAY`).
        fonts: ui::theme::FONTS,
        families: ("Roboto", "ui-monospace"),
        ..AppSpec::new(
            demo::WINDOW_TITLE,
            demo::WINDOW_SIZE,
            app::AppState::new,
            view,
        )
    }
}

fn main() {
    let launch = demo::Launch::parse(std::env::args().skip(1));
    match launch {
        demo::Launch::Demo => std::process::exit(demo::run()),
        demo::Launch::Play => std::process::exit(demo::run_play()),
        _ => {}
    }
    let app = App::new(app_spec())
        // The top bar is the app's titlebar: macOS keeps no traffic lights over the wordmark.
        .titlebar(ui::topbar::window_titlebar());
    match launch.window_screen() {
        // The window demo opens on a pre-built state instead of a fresh editor: the same
        // seeded battle `--demo` fights, still on its battle screen, or held on the result.
        Some(screen) => {
            let state = demo::window_state(screen);
            // This window is a capture path (README): an inactive launch never reveals
            // its GPU surface to the window server, so a capture of it reads an empty
            // layer. The CPU painter draws where a capture can read, and only an
            // inactive launch takes this branch.
            let app = if std::env::var_os("RUNE_OPEN_INACTIVE").is_some() {
                app.cpu_first(rune::CpuFirst::Only)
            } else {
                app
            };
            app.init(move || state).run();
        }
        None => app.run(),
    }
}

#[cfg(test)]
#[path = "dev/launch_tests.rs"]
mod launch_tests;

/// The input matrix lives here, not under `run`, because it drives the app through
/// `dev::e2e_support`, and `dev` is a binary-only module: declaring it from `run` breaks
/// `cargo test --lib`, where that path does not exist.
#[cfg(test)]
#[path = "run_keys_tests.rs"]
mod input_tests;
