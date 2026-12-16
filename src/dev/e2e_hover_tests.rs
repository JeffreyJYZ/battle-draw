//! End-to-end: the result chart's readout tracks a real pointer, clears on leave, and
//! does not carry a stale hover into a new round.

use super::e2e_support::*;
use crate::app::AppState;
use crate::prefs::MutePref;
use crate::types::Screen;
use crate::ui::chart;
use crate::ui::chart_scale;
use crate::ui::result_card;
use crate::ui::result_state::Outcome;
use rune::Key;

fn info<'a>(els: &'a [rune::ElementInfo], key: &str) -> Option<&'a rune::ElementInfo> {
    els.iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn shown(rt: &rune::Runtime<AppState>, key: &str) -> bool {
    info(&rt.elements(), key).is_some()
}

fn text(rt: &rune::Runtime<AppState>, key: &str) -> Option<String> {
    info(&rt.elements(), key).and_then(|e| e.text.clone())
}

#[test]
fn the_hover_readout_tracks_a_real_pointer() {
    result_card::clear_hover();
    let dir = std::env::temp_dir().join(format!("battle-draw-hover-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut rt = app(AppState::for_test(MutePref::at(dir.join("prefs.json"))));
    rt.frame(0.0);
    step(&rt, Screen::Editor, "canvas");
    draw_two_squads(&mut rt);
    // 2026-12-16: teams, because a normal round no longer reaches a result.
    rt.state.editor.team_battle = true;
    press(&mut rt, Key::Enter);
    step(&mut rt, Screen::Battle, "battle");
    // The team round comes up held; release it as the Start button would.
    press(&mut rt, Key::Enter);
    run_to_result(&mut rt);

    let series = rt.state.outcome.as_ref().unwrap().series.clone();
    assert!(series.len() >= 2, "need at least two samples");
    let sample = series[1];
    let zone = info(&rt.elements(), "report-hover-zone")
        .expect("plot hover surface")
        .clone();
    let layout = chart::layout(&series, zone.rect[2], zone.rect[3]).expect("layout");
    // Re-recorded 2026-12-16 for the AI fix: the round now samples every 0.25 s
    // and `hover_at` snaps to the last sample at or before the pointer's time,
    // so an exact-sample pointer can land a fraction early and select the
    // previous sample. Aim a hair past it; the readout still pins this sample.
    let x = zone.rect[0] + layout.x_at(sample.0 + 0.01);
    let y = zone.rect[1] + layout.height * 0.5;

    // Step 2: pointer on a known sample -> readout equals that sample.
    rt.pointer_move(x, y);
    rt.frame(DT);
    assert!(shown(&rt, "report-hover"), "no crosshair after move");
    assert!(shown(&rt, "report-tip"), "no readout after move");
    assert_eq!(
        text(&rt, "report-tip-time").as_deref(),
        Some(chart_scale::clock_label(sample.0).as_str()),
        "readout time did not track"
    );
    assert_eq!(
        text(&rt, "report-tip-count-0").as_deref(),
        Some(sample.1.to_string().as_str()),
        "red count did not track"
    );
    assert_eq!(
        text(&rt, "report-tip-count-1").as_deref(),
        Some(sample.2.to_string().as_str()),
        "blue count did not track"
    );

    // Step 3: a different x moves the readout to the new nearest sample.
    let other = series[0];
    let x2 = zone.rect[0] + layout.x_at(other.0);
    rt.pointer_move(x2, y);
    rt.frame(DT);
    assert_eq!(
        text(&rt, "report-tip-time").as_deref(),
        Some(chart_scale::clock_label(other.0).as_str()),
        "readout did not move"
    );

    // Step 4: moving off the plot clears the readout.
    rt.pointer_move(2.0, 2.0);
    rt.frame(DT);
    assert!(!shown(&rt, "report-hover"), "crosshair stayed after leave");
    assert!(!shown(&rt, "report-tip"), "readout stayed after leave");

    // Step 5: hover again, then a new round must not keep the stale hover.
    rt.pointer_move(x, y);
    rt.frame(DT);
    assert!(shown(&rt, "report-tip"), "hover did not re-arm");
    rt.click("result-action-New battle");
    step(&mut rt, Screen::Battle, "battle");
    // 2026-12-16: the rematch is a team round and comes up held; release it.
    press(&mut rt, Key::Enter);
    run_to_result(&mut rt);
    assert!(
        !shown(&rt, "report-tip"),
        "stale hover survived a new round"
    );
    result_card::clear_hover();
}
