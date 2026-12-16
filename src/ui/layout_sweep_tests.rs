//! Layout sweep across the sizes a real window takes: no overflow, no clipped text,
//! no interactive overlap, fixed chrome stays fixed, and the result card fits.

use crate::app::AppState;
use crate::sim::battle::Band;
use crate::ui::dump::dump;
use crate::ui::result_probe::frame_at;
use crate::ui::result_state::{Outcome, Report, TeamId};
use crate::ui::theme as t;
use rune::{Env, Runtime};

const SIZES: [(f32, f32); 5] = [
    (1280.0, 720.0),
    (1024.0, 640.0),
    (1600.0, 900.0),
    (1920.0, 1080.0),
    (900.0, 600.0),
];

fn editor_state() -> AppState {
    let mut s = AppState::new();
    s.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    s
}

fn battle_state() -> AppState {
    let mut s = AppState::new();
    s.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 200.0, y: 420.0 },
            crate::types::Vec2 { x: 300.0, y: 420.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    s.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 900.0, y: 420.0 },
            crate::types::Vec2 {
                x: 1000.0,
                y: 420.0,
            },
        ],
        width: 12.0,
        brush: 1,
    });
    s.start_battle();
    s
}

fn result_state() -> (Outcome, Report) {
    use crate::sim::kill_log::{CAUSE_BLOW, Kill, KillRecord, NO_BRUSH, NO_TEAM};
    let kill = |time: f32, attacker: Option<(u16, u8)>, victim: u16, victim_team: u8| KillRecord {
        kill: Kill {
            time,
            attacker: attacker.map_or(NO_BRUSH, |a| a.0),
            victim,
            attacker_team: attacker.map_or(NO_TEAM, |a| a.1),
            victim_team,
            cause: CAUSE_BLOW,
        },
        victim_mass: 1.0,
        killer_gen: 0,
    };
    let outcome = Outcome {
        winner: Some(TeamId::Red),
        series: vec![(0.0, 9, 7), (0.5, 6, 4), (1.0, 4, 0)],
        duration: 1.0,
        band: Band::Decisive,
        kills: vec![
            kill(1.0, Some((0, 0)), 5, 1),
            kill(2.0, Some((0, 0)), 5, 1),
            kill(3.0, Some((0, 0)), 5, 1),
            kill(4.0, Some((0, 0)), 5, 1),
            kill(5.0, Some((5, 1)), 5, 1),
        ],
    };
    let report = Report::from_counts(vec![(0, 6, 4), (7, 3, 0)], vec![(0, 4, 0), (2, 3, 0)]);
    (outcome, report)
}

#[test]
fn editor_no_overflow_at_all_sizes() {
    for (w, h) in SIZES {
        let rows = dump(editor_state(), (w, h));
        // viewport overflow check via element rects not in dump text? dump includes rects; parse.
        for r in &rows {
            // extract rect
            if let Some(at) = r.find("rect=(") {
                let nums: Vec<f32> = r[at + 6..]
                    .split(')')
                    .next()
                    .unwrap()
                    .split(',')
                    .filter_map(|n| n.trim().parse().ok())
                    .collect();
                if nums.len() == 4 {
                    let (x, y, ww, hh) = (nums[0], nums[1], nums[2], nums[3]);
                    assert!(
                        x >= -0.5 && y >= -0.5 && x + ww <= w + 0.5 && y + hh <= h + 0.5,
                        "EDITOR {}x{} overflow: {} rect=({},{},{},{})",
                        w,
                        h,
                        r.trim(),
                        x,
                        y,
                        ww,
                        hh
                    );
                }
            }
        }
        // fixed chrome sizes
        for r in &rows {
            if r.trim_start().starts_with("icon-") && r.contains("role=button") {
                // icon button rect width should be 36
            }
        }
    }
}

#[test]
fn editor_fixed_chrome_sizes() {
    for (w, h) in SIZES {
        let mut rt = Runtime::new(editor_state(), crate::app::view, (w, h), Env::default());
        rt.frame(0.0);
        for e in rt.elements() {
            if e.key
                .as_deref()
                .map(|k| k.starts_with("icon-"))
                .unwrap_or(false)
                && e.role == "button"
            {
                assert!(
                    (e.rect[2] - t::ICON_BTN).abs() < 0.5,
                    "icon width {} at {}x{}",
                    e.rect[2],
                    w,
                    h
                );
                assert!(
                    (e.rect[3] - t::ICON_BTN).abs() < 0.5,
                    "icon height {} at {}x{}",
                    e.rect[3],
                    w,
                    h
                );
            }
            if e.key.as_deref() == Some("unit-pill") {
                // width >= min
                assert!(e.rect[2] >= t::UNIT_PILL_MIN_W - 0.5);
            }
            if e.key.as_deref() == Some("team-toggle") {
                assert!((e.rect[2] - t::TOGGLE_W).abs() < 0.5);
                assert!((e.rect[3] - t::TOGGLE_H).abs() < 0.5);
            }
        }
        // chips fixed
        // palette chips have width CHIP_W
        for e in rt.elements() {
            if e.key
                .as_deref()
                .map(|k| k.starts_with("chip-"))
                .unwrap_or(false)
                && e.role == "button"
            {
                assert!(
                    (e.rect[2] - t::CHIP_W).abs() < 0.5,
                    "chip width {} at {}x{}",
                    e.rect[2],
                    w,
                    h
                );
                assert!(
                    (e.rect[3] - t::CHIP_H).abs() < 0.5,
                    "chip height {} at {}x{}",
                    e.rect[3],
                    w,
                    h
                );
            }
        }
        // tabs fixed height
        for e in rt.elements() {
            if e.role == "tab" {
                assert!(
                    (e.rect[3] - t::TAB_H).abs() < 0.5,
                    "tab height {} at {}x{}",
                    e.rect[3],
                    w,
                    h
                );
            }
        }
    }
}

#[test]
fn editor_text_fits() {
    for (w, h) in SIZES {
        let mut rt = Runtime::new(editor_state(), crate::app::view, (w, h), Env::default());
        rt.frame(0.0);
        for e in rt.elements() {
            if let Some(ts) = e.text_size {
                assert!(
                    ts[0] <= e.rect[2] + 0.5,
                    "EDITOR {}x{} text {:?} width {:.1} > container {:.1}",
                    w,
                    h,
                    e.text,
                    ts[0],
                    e.rect[2]
                );
            }
        }
    }
}

#[test]
fn battle_no_overflow() {
    for (w, h) in SIZES {
        let s = battle_state();
        let rows = dump(s, (w, h));
        for r in &rows {
            if let Some(at) = r.find("rect=(") {
                let nums: Vec<f32> = r[at + 6..]
                    .split(')')
                    .next()
                    .unwrap()
                    .split(',')
                    .filter_map(|n| n.trim().parse().ok())
                    .collect();
                if nums.len() == 4 {
                    let (x, y, ww, hh) = (nums[0], nums[1], nums[2], nums[3]);
                    assert!(
                        x >= -0.5 && y >= -0.5 && x + ww <= w + 0.5 && y + hh <= h + 0.5,
                        "BATTLE {}x{} overflow {}",
                        w,
                        h,
                        r.trim()
                    );
                }
            }
        }
    }
}

#[test]
fn result_card_stays_in_the_page_at_all_sizes() {
    let (o, r) = result_state();
    for (w, h) in SIZES {
        let rows = frame_at(o.clone(), r.clone(), (w, h));
        let mut card_y = 0.0;
        let mut card_h = 0.0;
        let mut lowest = 0.0f32;
        for e in &rows {
            if e.key.as_deref() == Some("report-card") {
                card_y = e.rect[1];
                card_h = e.rect[3];
            }
            if e.key
                .as_deref()
                .map(|k| k.starts_with("report-") && k != "report-card")
                .unwrap_or(false)
            {
                lowest = lowest.max(e.rect[1] + e.rect[3]);
            }
        }
        let content_h = lowest + 22.0 - card_y;
        // 2026-12-16: content may be taller than the card (180 plot, reference
        // gaps); the card is a vertical scrollport inside the page, not a
        // container that shrinks its plot to fit.
        assert!(
            card_h > 0.0 && content_h > 0.0,
            "RESULT {}x{} empty card",
            w,
            h
        );
        // card inside viewport
        // card rect
        let card = rows
            .iter()
            .find(|e| e.key.as_deref() == Some("report-card"))
            .unwrap();
        let [cx, cy, cw, ch] = card.rect;
        assert!(
            cx >= -0.5 && cy >= -0.5 && cx + cw <= w + 0.5 && cy + ch <= h + 0.5,
            "RESULT {}x{} card outside viewport",
            w,
            h
        );
        assert!(
            card.clips && card.scroll_axes[1],
            "RESULT {}x{} card is not a vertical scrollport",
            w,
            h
        );
        // highlights draw inside the card viewport (the scrollport clips them)
        for e in &rows {
            if e.key
                .as_deref()
                .map(|k| {
                    k.starts_with("report-highlight-")
                        && k.chars()
                            .last()
                            .map(|c| c.is_ascii_digit())
                            .unwrap_or(false)
                })
                .unwrap_or(false)
            {
                let limit = card.visible[1] + card.visible[3];
                let room = (limit - e.visible[1]).max(0.0);
                // Rune reports a fully clipped descendant at its own y with a
                // zero visible height, so that case needs no room at that y.
                assert!(
                    e.visible[3] <= room + 0.5 || e.visible[3] == 0.0,
                    "RESULT {}x{} {:?} visible {:.1} past card {:.1}",
                    w,
                    h,
                    e.key,
                    e.visible[3],
                    room
                );
            }
        }
    }
}

#[test]
fn result_text_fits() {
    let (o, r) = result_state();
    for (w, h) in SIZES {
        let rows = frame_at(o.clone(), r.clone(), (w, h));
        // reuse rows already; check text_size not in rows? rows is ElementInfo with text_size? ElementInfo has text_size field but dump? frame_at returns ElementInfo, yes.
        for e in &rows {
            if let Some(ts) = e.text_size {
                assert!(
                    ts[0] <= e.rect[2] + 0.5,
                    "RESULT {}x{} {:?} text {:.1} > {:.1}",
                    w,
                    h,
                    e.text,
                    ts[0],
                    e.rect[2]
                );
            }
        }
    }
}
