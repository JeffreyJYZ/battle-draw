//! Battle Draw.

use battle_draw::{app, demo, run, ui};
#[cfg(test)]
use battle_draw::{dev, types};
use rune::{App, AppSpec, Cx, El};

fn view(s: &app::AppState, cx: &mut Cx<app::AppState>) -> El {
    app::view(s, cx)
}

/// The one app spec every launch runs: the same window title and size for a normal
/// launch, `--demo`, `--demo-play` and both `--demo-window` screens.
fn app_spec() -> AppSpec<app::AppState> {
    AppSpec::<app::AppState> {
        poll: Some(run::poll),
        on_key: Some(run::on_key),
        scenes: &[
            ("paused", demo::scene_paused),
            ("stats", demo::scene_stats),
            ("team", demo::scene_team),
            ("team-paused", demo::scene_team_paused),
            ("drawn", demo::scene_drawn),
            ("terrain-editor", demo::scene_terrain_editor),
            ("terrain-field", demo::scene_terrain_field),
            ("paused-editor", demo::scene_paused_editor),
            ("moved-palette", demo::scene_moved_palette),
            ("cursor", demo::scene_cursor),
            ("cursor-max", demo::scene_cursor_max),
            ("cursor-wall", demo::scene_cursor_wall),
            ("result", demo::scene_result),
            ("result-hover", demo::scene_result_hover),
            ("counts-eight", demo::scene_counts_eight),
            ("counts-eight-expanded", demo::scene_counts_eight_expanded),
            ("team-many", demo::scene_team_many),
            ("team-many-expanded", demo::scene_team_many_expanded),
            ("running-battle", demo::scene_running_battle),
            ("bestiary", demo::scene_bestiary),
            ("kit-field", demo::scene_kit_field),
            ("audio-error", demo::scene_audio_error),
            ("palette-army", demo::scene_palette_army),
            ("palette-animals", demo::scene_palette_animals),
            ("palette-mythical", demo::scene_palette_mythical),
            ("palette-terrain", demo::scene_palette_terrain),
        ],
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let launch = demo::Launch::parse(args.clone());
    match launch {
        demo::Launch::Demo => std::process::exit(demo::run()),
        demo::Launch::Play => std::process::exit(demo::run_play()),
        _ => {}
    }
    // Translate `--snap-state=NAME` into Rune's `--scene NAME` so the headless
    // capture renders the requested state. An unrecognised name (empty, wrong case
    // or wrong punctuation included) is refused here, before any window opens.
    let snap_state = args.iter().find_map(|a| {
        a.strip_prefix("--snap-state=")
            .or_else(|| a.strip_prefix("--snap-state "))
    });
    if let Some(name) = snap_state {
        match demo::SnapState::parse_result(name) {
            Ok(_) => {
                let mut new_args: Vec<String> = args
                    .iter()
                    .filter(|a| !a.starts_with("--snap-state"))
                    .cloned()
                    .collect();
                new_args.push("--scene".to_string());
                new_args.push(name.to_string());
                let status = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(&new_args)
                    .status()
                    .expect("failed to relaunch for snap state");
                std::process::exit(status.code().unwrap_or(1));
            }
            Err(msg) => {
                eprintln!("{msg}");
                std::process::exit(1);
            }
        }
    }
    let app = App::new(app_spec())
        // Record Rune's drawn-instance count for the `#stats` block's `draw` line
        // (`crates/rune/src/app/observability.rs:76`, `Runtime::instances`).
        .on_frame_drawn(|rt| {
            rt.state.editor.debug_stats.record_drawn(rt.instances.len());
        })
        // The top bar is the app's titlebar, and macOS keeps its traffic lights over it: the
        // words `BATTLE DRAW` are centred, so the leading edge is clear for them.
        .titlebar(ui::topbar::window_titlebar());
    match launch.window_screen() {
        Some(screen) => {
            let state = demo::window_state(screen);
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
/// `dev::e2e_support` and reads the launch spec's window through the binary root.
#[cfg(test)]
#[path = "run_keys_tests.rs"]
mod input_tests;
