//! The result screen's geometry against the reference: the page behind the card,
//! the banner, the highlight row, one total per team, and the action row's bottom inset.
//!
//! Values are the reference's own CSS (`research/assets/1ba73cf.js`): `.report`
//! pads the page 16, `#result` gaps its children 14, `.report-card` is 580 wide
//! with 22 side padding and `overflow-y:auto`, and `.report-highlights` is a row
//! of equal `1fr` columns gapped 10.

use crate::sim::battle::Band;
use crate::sim::kill_log::{CAUSE_BLOW, Kill, KillRecord, NO_BRUSH, NO_TEAM};
use crate::ui::result_probe::frame;
use crate::ui::result_state::{Outcome, Report, TeamId};
use crate::ui::result_theme as rt;
use rune::ElementInfo;

/// Red wins with three highlight tiles: a 4-kill MVP, friendly fire, and a
/// bloodiest moment, the row the capture overflowed.
fn outcome() -> Outcome {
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
    Outcome {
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
    }
}

/// Two brushes a side, so each team's row set carries the reference's trailing
/// `.report-unit.total` and a duplicate totals line was visible.
fn report() -> Report {
    Report::from_counts(vec![(0, 6, 4), (7, 3, 0)], vec![(0, 4, 0), (2, 3, 0)])
}

fn by_key<'a>(rows: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    rows.iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

fn rect(rows: &[ElementInfo], key: &str) -> [f32; 4] {
    by_key(rows, key).rect
}

/// The page behind the card is the game's light canvas, never the window's black
/// clear: `#battle-draw` draws on the site's white page and `.report` only tints it.
#[test]
fn the_page_behind_the_card_is_the_light_canvas() {
    let rows = frame(outcome(), report());
    let root = by_key(&rows, "result");
    assert_eq!(root.fill.hex(), "#ffffffff");
    assert_eq!(root.fill, crate::ui::theme::palette().canvas);
}

/// The banner keeps its whole 56 pt line (height 70 at the title face's line
/// height) inside the page's 16 pt inset, so no edge cuts `RED TEAM WINS!`.
#[test]
fn the_banner_is_fully_inside_the_content_box() {
    let rows = frame(outcome(), report());
    let [rx, ry, rw, rh] = rect(&rows, "result");
    let [x, y, w, h] = rect(&rows, "result-text");
    let pad = rt::PAGE_PAD;
    assert!(x >= rx + pad - 0.5, "banner left {x} inside {rx}+{pad}");
    assert!(y >= ry + pad - 0.5, "banner top {y} inside {ry}+{pad}");
    assert!(
        x + w <= rx + rw - pad + 0.5,
        "banner right {} past {}",
        x + w,
        rx + rw - pad
    );
    assert!(
        y + h <= ry + rh - pad + 0.5,
        "banner bottom {} past {}",
        y + h,
        ry + rh - pad
    );
}

/// `.report-highlights{grid-auto-columns:1fr}`: each tile is an equal share of the
/// card's inner width, so the last one ends inside the card instead of past it.
#[test]
fn every_highlight_tile_ends_inside_the_card() {
    let rows = frame(outcome(), report());
    let [cx, _, cw, _] = rect(&rows, "report-card");
    let inner_left = cx + rt::CARD_PAD_X;
    let inner_right = cx + cw - rt::CARD_PAD_X;
    let tiles: Vec<&ElementInfo> = rows
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .and_then(|k| k.strip_prefix("report-highlight-"))
                .is_some_and(|rest| rest.parse::<usize>().is_ok())
        })
        .collect();
    assert_eq!(tiles.len(), 3, "the captured battle draws three tiles");
    for tile in tiles {
        let [x, _, w, _] = tile.rect;
        assert!(
            x >= inner_left - 0.5,
            "{:?} starts at {x}, before {inner_left}",
            tile.key
        );
        assert!(
            x + w <= inner_right + 0.5,
            "{:?} ends at {}, past {inner_right}",
            tile.key,
            x + w
        );
    }
}

/// One total line per team: the `.report-unit.total` row. The panel's separate
/// totals line printed the same `from → to` a second time and is gone.
#[test]
fn each_team_draws_exactly_one_total_line() {
    let rows = frame(outcome(), report());
    for team in &report().teams {
        let side = team.team.index();
        let total = crate::ui::result_teams::counts_text(team.fielded, team.survived);
        let unit_prefix = format!("report-unit-counts-{side}-");
        let totals_key = format!("report-team-totals-{side}");
        let drawn: Vec<&str> = rows
            .iter()
            .filter(|e| {
                let k = e.key.as_deref().unwrap_or("");
                (k.starts_with(&unit_prefix) || k == totals_key)
                    && e.text.as_deref() == Some(total.as_str())
            })
            .filter_map(|e| e.key.as_deref())
            .collect();
        assert_eq!(drawn.len(), 1, "team {side}'s {total:?} drawn as {drawn:?}");
    }
}

/// `.report{padding:16px}`: the action row keeps the page inset below it instead
/// of sitting flush on the window's bottom edge.
#[test]
fn the_action_row_clears_the_bottom_edge_by_its_token() {
    let rows = frame(outcome(), report());
    let [_, ry, _, rh] = rect(&rows, "result");
    let [_, y, _, h] = rect(&rows, "result-actions");
    let below = ry + rh - (y + h);
    assert!(
        (below - rt::PAGE_PAD).abs() < 0.5,
        "actions leave {below} below them, want {}",
        rt::PAGE_PAD
    );
}
