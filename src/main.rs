//! Battle Draw.

use rune::{AppSpec, Cx, El};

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
    if std::env::args().any(|a| a == "--demo") {
        std::process::exit(demo::run());
    }
    rune::run(AppSpec::<app::AppState> {
        poll: Some(run::poll),
        on_key: Some(run::on_key),
        // Luckiest Guy for the wordmark, title and result banner; body text stays on the
        // built-in sans (`ui::theme::DISPLAY`).
        fonts: &[ui::theme::TITLE_FONT],
        families: ("Inter", "ui-monospace"),
        ..AppSpec::new("Battle Draw", (W, H), app::AppState::new, view)
    });
}
