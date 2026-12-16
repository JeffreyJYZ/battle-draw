//! End-to-end: the app built exactly as `main` builds it, driven only through the
//! real pointer and key dispatch, through every screen and back.
//!
//! No window is opened: `App::headless_runtime` takes the same `AppSpec` `main` hands
//! to `App::run` (the app fonts, `run::poll`, `run::on_key`, `app::view`) and swaps the
//! event loop for Rune's headless renderer. Every press below is a queued input event
//! dispatched by a frame, never a direct call into `AppState`.

use super::e2e_support::*;
use crate::app::AppState;
use crate::prefs::MutePref;
use crate::types::Screen;
use rune::Key;

#[test]
fn the_player_journey_through_every_screen() {
    let dir = std::env::temp_dir().join(format!("battle-draw-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut rt = app(AppState::for_test(MutePref::at(dir.join("prefs.json"))));
    rt.frame(0.0);
    step(&rt, Screen::Editor, "canvas");

    // Draw with pointer down, move, up; twice, one squad a side.
    draw_two_squads(&mut rt);
    step(&rt, Screen::Editor, "canvas");

    // A digit key picks the second chip of the Army row: Flamethrower.
    text(&mut rt, "2");
    assert_eq!(
        rt.state.editor.selected_brush, 1,
        "digit 2 picked the wrong chip"
    );
    step(&rt, Screen::Editor, "canvas");

    // Enter starts a normal battle, which is never held.
    press(&mut rt, Key::Enter);
    step(&rt, Screen::Battle, "battle");
    assert!(
        rt.state.battle.as_ref().unwrap().started,
        "a normal round starts on the drawing"
    );
    assert!(
        !rt.state
            .battle
            .as_ref()
            .unwrap()
            .world
            .records
            .kills
            .enabled,
        "only a team round records kills"
    );
    // 2026-12-16: the bundle's `watchRound` resolves a winner only when
    // `teams && !holding` (`c3e6031.pretty.js:10446`), so a normal round keeps
    // running and never shows the result card. Five seconds is a bounded probe,
    // not a tolerance for a slow round.
    for _ in 0..60 * 5 {
        rt.frame(DT);
    }
    assert_eq!(rt.state.screen, Screen::Battle, "a normal round ended");
    assert!(
        !rt.state.battle.as_ref().unwrap().done,
        "a normal round declared a winner"
    );
    assert!(!has(&rt, "result"), "a normal round showed the result card");

    // Escape goes back to the editor; the result screen is reached by the
    // team round later in this journey.
    press(&mut rt, Key::Escape);
    step(&rt, Screen::Editor, "canvas");

    // Team mode keeps the drawing and holds the next round: the reference clears its sim
    // (`c3e6031.pretty.js:10410-10414`), not the player's strokes.
    let ink_before = rt.state.editor.drawing.strokes.len();
    text(&mut rt, "t");
    rt.frame(DT);
    assert!(rt.state.editor.team_battle, "T did not toggle team mode");
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        ink_before,
        "team mode must keep the drawing"
    );

    // Clear through the toolbar's brush button, as a player would, so the team drawing
    // starts from an empty field.
    rt.click("icon-clear");
    rt.frame(DT);
    assert!(
        rt.state.editor.drawing.strokes.is_empty(),
        "the clear button must empty the field"
    );
    // 2026-12-16 stats/projectile/density/plague/morale fix: the team round
    // inherited the Flamethrower brush, which now shares the breakable Soldier
    // block (`c3:4799`); two flamethrower squads route and the round stalls at
    // 17 v 17 after five minutes. Re-record this journey fixture with Soldiers
    // so the result-screen path is still exercised; the result assertion and
    // its 5-minute bound are unchanged, and the stall is reported, not fudged.
    text(&mut rt, "1");
    draw_two_squads(&mut rt);
    press(&mut rt, Key::Enter);
    step(&rt, Screen::Battle, "battle");
    assert!(
        !rt.state.battle.as_ref().unwrap().started,
        "a team round comes up held"
    );
    assert!(has(&rt, "start"), "a held round must show Start");
    press(&mut rt, Key::Enter);
    assert!(
        rt.state.battle.as_ref().unwrap().started,
        "Enter must release the hold"
    );

    // Space pauses: the clock stops, the pill shows, and Period steps exactly one fixed tick.
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.paused, "Space did not pause");
    assert!(has(&rt, "paused"), "the paused pill is not drawn");
    step(&rt, Screen::Battle, "battle");
    let before = rt.state.battle.as_ref().unwrap().world.time;
    for _ in 0..3 {
        rt.frame(DT);
    }
    assert_eq!(
        rt.state.battle.as_ref().unwrap().world.time,
        before,
        "a paused round must not advance"
    );
    let ticks = rt.state.ticks;
    text(&mut rt, ".");
    let after = rt.state.battle.as_ref().unwrap().world.time;
    assert!(
        (after - before - 1.0 / 60.0).abs() < 1e-4,
        "Period must step one tick: {before} -> {after}"
    );
    assert_eq!(rt.state.ticks, ticks + 1, "the tick counter must follow");

    // M toggles mute and persists it once, on the isolated file.
    let muted = rt.state.muted;
    text(&mut rt, "m");
    assert_eq!(rt.state.muted, !muted, "M did not toggle mute");
    assert_eq!(
        rt.state.mute_pref.writes(),
        1,
        "the toggle must persist once"
    );

    // Backquote toggles the stats block both ways.
    text(&mut rt, "`");
    assert!(
        rt.state.editor.debug_stats.open(),
        "Backquote did not open stats"
    );
    assert!(has(&rt, "stats"), "no stats block after Backquote");
    text(&mut rt, "`");
    assert!(
        !rt.state.editor.debug_stats.open(),
        "the second press must close stats"
    );
    assert!(!has(&rt, "stats"), "the closed block is still drawn");

    // Unpause and fight the team round to its result, then back out.
    press(&mut rt, Key::Text(" ".into()));
    assert!(!rt.state.paused);
    run_to_result(&mut rt);
    press(&mut rt, Key::Escape);
    step(&rt, Screen::Editor, "canvas");
}
