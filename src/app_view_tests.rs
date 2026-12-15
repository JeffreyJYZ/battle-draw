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
    runtime_at(s, SIZE)
}

fn runtime_at(s: AppState, size: (f32, f32)) -> Runtime<AppState> {
    let mut rt = Runtime::new(s, crate::app::view, size, Env::default());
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

/// The 1440 left-edge mark is frozen field content, not a UI element. In the scene
/// that produced the capture, no result element's box enters the strip just left of
/// the card: only the full-viewport field canvas and scrim paint there. The card's
/// own text starts 22 px inside its edge, so no heading glyph can reach the strip.
#[test]
fn the_1440_left_edge_mark_is_field_content_not_a_ui_element() {
    let s = crate::demo::snap_state(crate::demo::SnapState::Result);
    let rows = runtime_at(s, (1440.0, 900.0)).elements();
    let card = keyed(&rows, "report-card").expect("no card").rect;
    assert!((card[0] - 430.0).abs() < 0.5, "card left {}", card[0]);
    let strip = [card[0] - 10.0, card[1] + 50.0, 10.0, 22.0];
    let backdrop = ["result-overlay", "canvas", "result-scrim", "result"];
    for e in &rows {
        let key = e.key.as_deref().unwrap_or("");
        if backdrop.contains(&key) {
            continue;
        }
        let r = e.rect;
        let overlaps = r[0] < strip[0] + strip[2]
            && r[0] + r[2] > strip[0]
            && r[1] < strip[1] + strip[3]
            && r[1] + r[3] > strip[1];
        assert!(!overlaps, "UI element {key} {:?} enters the strip", e.rect);
    }
    for key in ["report-title", "report-sub"] {
        let r = keyed(&rows, key).expect(key).rect;
        assert!(
            r[0] >= card[0] + crate::ui::result_theme::CARD_PAD_X - 0.5,
            "{key} starts at {}, left of the card's inner edge",
            r[0]
        );
    }
    assert_eq!(
        keyed(&rows, "canvas").expect("no field canvas").rect,
        [0.0, 0.0, 1440.0, 900.0],
        "the frozen field must fill the viewport behind the scrim"
    );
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
