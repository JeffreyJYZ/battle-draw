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
            ("risen-beasts", demo::scene_risen_beasts),
            ("skeleton-boar", demo::scene_skeleton_boar),
            ("giant-swing-overhead", |s: &mut app::AppState| {
                demo::scene_giant_swing(s, demo::GiantSwingPose::Overhead)
            }),
            ("giant-swing-smash", |s: &mut app::AppState| {
                demo::scene_giant_swing(s, demo::GiantSwingPose::Smash)
            }),
            ("giant-swing-rest", |s: &mut app::AppState| {
                demo::scene_giant_swing(s, demo::GiantSwingPose::Rest)
            }),
            ("dragon-kick", |s: &mut app::AppState| {
                demo::scene_dragon_pose(s, demo::DragonPoseKind::Kick)
            }),
            ("dragon-bite", |s: &mut app::AppState| {
                demo::scene_dragon_pose(s, demo::DragonPoseKind::Bite)
            }),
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

/// Normalise the command line before Rune sees it. Two rules:
///   * a flag where a value is expected is refused (never silently taken as a path);
///   * the two-token `--snap-state NAME` form is folded into `--snap-state=NAME`,
///     which is the only form the rest of this binary recognises.
///
/// Returns `Err(message)` on a refusal; the caller prints it and exits non-zero.
pub fn normalize_args(args: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::with_capacity(args.len());
    let mut i = 0;
    while i < args.len() {
        let a = args[i].clone();
        if a == "--snap" {
            let tok = args
                .get(i + 1)
                .ok_or_else(|| "battle-draw: --snap requires an output path".to_string())?;
            if tok.starts_with('-') {
                return Err(format!(
                    "battle-draw: --snap expected an output path, got flag `{}`",
                    tok
                ));
            }
            out.push(a);
            out.push(tok.clone());
            i += 2;
        } else if a == "--snap-state" {
            let tok = args
                .get(i + 1)
                .ok_or_else(|| "battle-draw: --snap-state requires a state name".to_string())?;
            if tok.starts_with('-') {
                return Err(format!(
                    "battle-draw: --snap-state expected a state name, got flag `{}`",
                    tok
                ));
            }
            out.push(format!("--snap-state={}", tok));
            i += 2;
        } else if let Some(rest) = a.strip_prefix("--snap-state=") {
            if rest.is_empty() {
                return Err("battle-draw: --snap-state requires a state name".to_string());
            }
            out.push(a);
            i += 1;
        } else {
            out.push(a);
            i += 1;
        }
    }
    Ok(out)
}

fn main() {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let args = match normalize_args(&raw_args) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };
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
mod cli_args_tests {
    use super::normalize_args;

    #[test]
    fn snap_refuses_a_flag_valued_path() {
        let err = normalize_args(&["--snap".into(), "--size".into()]).unwrap_err();
        assert!(err.contains("--snap"), "{err}");
        assert!(err.contains("--size"), "{err}");
    }

    #[test]
    fn snap_refuses_a_missing_path() {
        assert!(normalize_args(&["--snap".into()]).is_err());
    }

    #[test]
    fn snap_state_two_token_form_folds() {
        let out = normalize_args(&["--snap-state".into(), "kit-field".into()]).unwrap();
        assert_eq!(out, vec!["--snap-state=kit-field".to_string()]);
    }

    #[test]
    fn every_snap_state_name_is_registered_as_a_rune_scene() {
        // `--snap-state` is translated to Rune's `--scene`, which reads this second table. A new
        // SNAP_STATE_TABLE entry without a line here parses but cannot be captured.
        let scenes = super::app_spec().scenes;
        for (name, _) in battle_draw::demo::SnapState::valid_names() {
            assert!(
                scenes.iter().any(|(scene, _)| *scene == *name),
                "{name} is in SNAP_STATE_TABLE but not in AppSpec.scenes"
            );
        }
    }

    #[test]
    fn snap_state_refuses_a_missing_value() {
        assert!(normalize_args(&["--snap-state".into()]).is_err());
    }

    #[test]
    fn snap_state_refuses_a_flag_valued_name() {
        let err = normalize_args(&["--snap-state".into(), "--size".into()]).unwrap_err();
        assert!(err.contains("--snap-state"), "{err}");
        assert!(err.contains("--size"), "{err}");
    }

    #[test]
    fn snap_state_empty_value_refused() {
        assert!(normalize_args(&["--snap-state=".into()]).is_err());
    }

    #[test]
    fn dragon_scenes_publish_the_kick_and_bite_channels() {
        // The stills are only evidence if the sim, not the draw pose, reaches these extremes.
        let kick = battle_draw::demo::snap_state_from_str("dragon-kick").unwrap();
        let p = battle_draw::sim::dragon::pose(&kick.battle.unwrap().world, 0);
        assert!(
            (p.tail - 0.5).abs() < 0.01,
            "kick tail channel is {}",
            p.tail
        );
        assert_eq!(p.jaws, 0.0, "a kick has no bite");

        let bite = battle_draw::demo::snap_state_from_str("dragon-bite").unwrap();
        let p = battle_draw::sim::dragon::pose(&bite.battle.unwrap().world, 0);
        assert_eq!(p.jaws, 0.8, "bite jaws channel is {}", p.jaws);
        assert!(p.head.abs() > 0.79, "bite head turn is {}", p.head);
    }

    #[test]
    fn valid_args_pass_through() {
        let out = normalize_args(&[
            "--snap".into(),
            "out.png".into(),
            "--size".into(),
            "1024x640".into(),
            "--snap-state=kit-field".into(),
        ])
        .unwrap();
        assert_eq!(
            out,
            vec![
                "--snap".to_string(),
                "out.png".to_string(),
                "--size".to_string(),
                "1024x640".to_string(),
                "--snap-state=kit-field".to_string(),
            ]
        );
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
