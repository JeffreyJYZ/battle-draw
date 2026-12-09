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

fn main() {
    let launch = demo::Launch::parse(std::env::args().skip(1));
    match launch {
        demo::Launch::Demo => std::process::exit(demo::run()),
        demo::Launch::Play => std::process::exit(demo::run_play()),
        _ => {}
    }
    let app = App::new(AppSpec::<app::AppState> {
        poll: Some(run::poll),
        on_key: Some(run::on_key),
        // Luckiest Guy for the wordmark, title and result banner; Roboto for body text
        // (`ui::theme::DISPLAY`).
        fonts: ui::theme::FONTS,
        families: ("Roboto", "ui-monospace"),
        ..AppSpec::new("Battle Draw", (W, H), app::AppState::new, view)
    })
    // The top bar is the app's titlebar: macOS keeps no traffic lights over the wordmark.
    .titlebar(ui::topbar::window_titlebar());
    match launch.window_screen() {
        // The window demo opens on a pre-built state instead of a fresh editor: the same
        // seeded battle `--demo` fights, still on its battle screen, or held on the result.
        Some(screen) => {
            let state = demo::window_state(screen);
            app.init(move || state).run();
        }
        None => app.run(),
    }
}
