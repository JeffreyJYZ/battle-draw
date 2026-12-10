//! The report chart's hover: a pointer over the plot snaps a crosshair to the nearest sample,
//! shows that sample's clock and both counts, and clears when the pointer leaves.
//!
//! Driven through the real headless runtime, so the handlers are the ones a player's pointer
//! reaches (the reference's `<rect on:{pointermove:onHover,pointerleave:…}>`, `1ba73cf.js`
//! module 2201).

use crate::sim::battle::Band;
use crate::ui::chart;
use crate::ui::result::{Outcome, Report, TeamId, view_with_at};
use crate::ui::result_card;
use rune::{Cx, El, ElementInfo, Env, Pick, Runtime};

const SIZE: (f32, f32) = (crate::ui::theme::CANVAS_W, crate::ui::theme::CANVAS_H);

fn series() -> Vec<(f32, u32, u32)> {
    vec![(0.0, 9, 7), (1.0, 6, 4), (2.0, 4, 0)]
}

#[derive(Clone)]
struct ScreenState {
    outcome: Outcome,
    report: Report,
}

fn render(s: &ScreenState, _cx: &mut Cx<ScreenState>) -> El {
    view_with_at(&s.outcome, &s.report, SIZE)
}

fn runtime() -> Runtime<ScreenState> {
    let state = ScreenState {
        outcome: Outcome {
            winner: Some(TeamId::Red),
            series: series(),
            duration: 2.0,
            band: Band::Decisive,
            kills: vec![],
        },
        report: Report::from_counts(vec![(0, 9, 4)], vec![(0, 7, 0)]),
    };
    let mut rt = Runtime::new(state, render, SIZE, Env::default());
    rt.frame(0.0);
    rt
}

fn info<'a>(els: &'a [ElementInfo], key: &str) -> Option<&'a ElementInfo> {
    els.iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn shown(rt: &Runtime<ScreenState>, key: &str) -> bool {
    info(&rt.elements(), key).is_some()
}

fn text(rt: &Runtime<ScreenState>, key: &str) -> Option<String> {
    info(&rt.elements(), key).and_then(|e| e.text.clone())
}

#[test]
fn a_pointer_over_the_plot_shows_the_nearest_samples_readout() {
    result_card::clear_hover();
    let mut rt = runtime();
    let zone = info(&rt.elements(), "report-hover-zone")
        .expect("the plot's hover surface")
        .clone();
    let layout = chart::layout(&series(), zone.rect[2], zone.rect[3]).expect("layout");
    // The middle sample: time 1, red 6, blue 4.
    let x = zone.rect[0] + layout.x_at(1.0);
    let y = zone.rect[1] + layout.height * 0.5;

    assert_eq!(
        rt.element_at_with(x, y, Pick::new().interactive(true))
            .and_then(|p| p.key().map(str::to_string))
            .as_deref(),
        Some("report-hover-zone"),
        "a pointer on the plot must reach the hover surface"
    );

    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);

    assert!(shown(&rt, "report-hover"), "no crosshair");
    assert_eq!(text(&rt, "report-tip-time").as_deref(), Some("1s"));
    assert_eq!(text(&rt, "report-tip-count-0").as_deref(), Some("6"));
    assert_eq!(text(&rt, "report-tip-count-1").as_deref(), Some("4"));
    assert_eq!(
        text(&rt, "report-tip-name-0").as_deref(),
        Some(crate::ui::result_copy::TEAM_NAMES[0])
    );

    // The tip follows the snapped sample, 12 pt to its right while there is room.
    let tip = info(&rt.elements(), "report-tip")
        .expect("the readout")
        .clone();
    let want_left = zone.rect[0] + layout.x_at(1.0) + 12.0;
    assert!(
        (tip.rect[0] - want_left).abs() < 0.5,
        "tip at {} want {want_left}",
        tip.rect[0]
    );

    rt.pointer_move(2.0, 2.0);
    rt.frame(1.0 / 60.0);
    assert!(!shown(&rt, "report-hover"), "crosshair stayed");
    assert!(!shown(&rt, "report-tip"), "readout stayed");
    result_card::clear_hover();
}

#[test]
fn moving_between_samples_moves_the_readout() {
    result_card::clear_hover();
    let mut rt = runtime();
    let zone = info(&rt.elements(), "report-hover-zone")
        .expect("hover surface")
        .clone();
    let layout = chart::layout(&series(), zone.rect[2], zone.rect[3]).expect("layout");
    let y = zone.rect[1] + layout.height * 0.5;

    // Between 0 and 1, `sampleAt` keeps 0, the sample the crosshair then sits on.
    rt.pointer_move(zone.rect[0] + layout.x_at(0.4), y);
    rt.frame(1.0 / 60.0);
    assert_eq!(text(&rt, "report-tip-time").as_deref(), Some("0s"));
    assert_eq!(text(&rt, "report-tip-count-0").as_deref(), Some("9"));
    assert_eq!(text(&rt, "report-tip-count-1").as_deref(), Some("7"));

    // The right end of the plot is the last sample; the axis padding keeps it inside the zone.
    rt.pointer_move(zone.rect[0] + layout.x_at(layout.t_end), y);
    rt.frame(1.0 / 60.0);
    assert_eq!(text(&rt, "report-tip-time").as_deref(), Some("2s"));
    assert_eq!(text(&rt, "report-tip-count-0").as_deref(), Some("4"));
    result_card::clear_hover();
}

#[test]
fn a_stale_hover_does_not_survive_a_new_series() {
    result_card::clear_hover();
    let mut rt = runtime();
    let zone = info(&rt.elements(), "report-hover-zone")
        .expect("hover surface")
        .clone();
    let layout = chart::layout(&series(), zone.rect[2], zone.rect[3]).expect("layout");
    rt.pointer_move(zone.rect[0] + layout.x_at(1.0), zone.rect[1] + 20.0);
    rt.frame(1.0 / 60.0);
    assert!(text(&rt, "report-tip-time").is_some());

    // A different round's series: the stored x belongs to the old chart and must not draw.
    rt.update(|s, _tx| s.outcome.series = vec![(0.0, 2, 2), (5.0, 1, 0)]);
    rt.frame(1.0 / 60.0);
    assert!(
        !shown(&rt, "report-tip"),
        "a previous round's hover leaked into a new chart"
    );
    result_card::clear_hover();
}
