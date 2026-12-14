//! The result screen is an overlay: the last field frame, a full-viewport scrim, then
//! the card. Proof is on the element tree the app view actually builds.

use crate::app::{AppState, stroke};
use crate::sim::battle::Band;
use crate::types::Screen;
use crate::ui::result::{Outcome, Report, TeamId};
use rune::{ElementInfo, Env, Runtime};

const SIZE: (f32, f32) = (crate::W, crate::H);

/// A finished round held on the result screen with two blocks fielded on each side.
/// The result is built directly from the ticked battle, so no full run is needed.
fn result_state() -> AppState {
    let mut s = AppState::headless();
    for (brush, x0, x1, y) in [
        (0u32, 200.0f32, 420.0f32, 320.0f32),
        (0, 860.0, 1080.0, 320.0),
        (2, 240.0, 380.0, 430.0),
        (2, 900.0, 1040.0, 430.0),
    ] {
        s.editor.drawing.strokes.push(stroke(brush, x0, x1, y));
    }
    s.start_battle();
    if let Some(b) = s.battle.as_mut() {
        for _ in 0..60 {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
        }
    }
    s.outcome = Some(Outcome {
        winner: Some(TeamId::Red),
        series: vec![(0.0, 6, 4), (1.0, 4, 0)],
        duration: 1.0,
        band: Band::Decisive,
        kills: vec![],
    });
    s.report = Some(Report::empty());
    s.screen = Screen::Result;
    s
}

fn runtime(s: AppState) -> Runtime<AppState> {
    let mut rt = Runtime::new(s, crate::app::view, SIZE, Env::default());
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
    rt
}

fn keyed<'a>(rows: &'a [ElementInfo], key: &str) -> Option<&'a ElementInfo> {
    rows.iter().find(|e| e.key.as_deref() == Some(key))
}

#[test]
fn result_composes_field_scrim_and_card_without_battle_chrome() {
    let rows = runtime(result_state()).elements();
    let canvas = keyed(&rows, "canvas").expect("no battlefield canvas");
    assert_eq!(
        canvas.rect,
        [0.0, 0.0, SIZE.0, SIZE.1],
        "the last field frame must fill the viewport"
    );
    let scrim = keyed(&rows, "result-scrim").expect("no scrim");
    assert_eq!(
        scrim.rect,
        [0.0, 0.0, SIZE.0, SIZE.1],
        "scrim not edge to edge"
    );
    assert_eq!(
        scrim.fill.hex(),
        "#14121873",
        "scrim must be the bundle's rgba(20,18,24,.45)"
    );
    assert!(
        (scrim.fill.a - 0.45).abs() < 1e-6,
        "scrim alpha {:.3}",
        scrim.fill.a
    );
    assert!(
        keyed(&rows, "report-card").is_some(),
        "no card above the scrim"
    );
    let at = |name: &str| {
        rows.iter()
            .position(|e| e.key.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no {name}"))
    };
    assert!(
        at("canvas") < at("result-scrim") && at("result-scrim") < at("report-card"),
        "paint order must be field, scrim, card"
    );
    for chrome in [
        "pause",
        "step",
        "back",
        "icon-pause",
        "icon-sound",
        "icon-erase",
        "icon-clear",
        "paused",
        "midline",
        "team-red",
        "team-blue",
        "counts",
    ] {
        assert!(
            keyed(&rows, chrome).is_none(),
            "battle chrome {chrome} survived behind the card"
        );
    }
}

/// Same outcome and card, different last field frame: the composed view must follow
/// the battle's own drawing, not a placeholder backdrop.
#[test]
fn changing_the_last_field_frame_changes_the_composed_view() {
    let a = result_state();
    let mut b = result_state();
    let units = b.battle.as_mut().map(|b| b.world.units.len()).unwrap_or(0);
    assert!(units > 0, "the fixture fields no units");
    if let Some(b) = b.battle.as_mut() {
        for u in &mut b.world.units {
            u.pos.x += 120.0;
        }
    }
    let sig = |s: AppState| {
        let rt = runtime(s);
        rt.instances.iter().map(|i| i.rect).collect::<Vec<_>>()
    };
    let (sa, sb) = (sig(a), sig(b));
    assert!(!sa.is_empty(), "the composed view drew no instances");
    assert_ne!(
        sa, sb,
        "moving the last field frame did not change the view"
    );
}
