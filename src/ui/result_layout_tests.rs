//! The result screen's page geometry against the reference (`1ba73cf.js`): the
//! light page, the banner, the 180 pt plot, the card's visible budget and its
//! scroll viewport, and the action row's bottom inset.
//!
//! Dated 2026-12-16 (`docs/reports/2026-12-16-result-180.md`): the reference takes
//! `o = n < 420 ? 160 : 180` for `n = max(260, plot.clientWidth)` (`c3:9970-9972`),
//! so our 504 pt plot is 180 at every size. Its card scrolls
//! (`.report-card{max-height:100%;overflow-y:auto}`), which is why the card keeps
//! a page-sized viewport instead of shrinking the plot or trimming the gaps.

use crate::sim::battle::Band;
use crate::sim::kill_log::{CAUSE_BLOW, Kill, KillRecord, NO_BRUSH, NO_TEAM};
use crate::ui::chart_scale;
use crate::ui::result_probe::frame_at;
use crate::ui::result_state::{Outcome, Report, TeamId};
use crate::ui::result_theme as rt;
use rune::ElementInfo;

/// Red wins with three highlight tiles: a 4-kill MVP, friendly fire, and a
/// bloodiest moment, the row the capture overflowed.
pub(super) fn outcome() -> Outcome {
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

/// Two brushes a side, so each team's rows carry a trailing `.report-unit.total`.
pub(super) fn report() -> Report {
    Report::from_counts(vec![(0, 6, 4), (7, 3, 0)], vec![(0, 4, 0), (2, 3, 0)])
}

pub(super) fn by_key<'a>(rows: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    rows.iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

pub(super) fn rect(rows: &[ElementInfo], key: &str) -> [f32; 4] {
    by_key(rows, key).rect
}

/// The page behind the card is the game's light canvas, never the window's black
/// clear: `#battle-draw` draws on the site's white page and `.report` only tints it.
#[test]
fn the_page_behind_the_card_is_the_light_canvas() {
    let rows = frame_at(outcome(), report(), (1280.0, 720.0));
    let root = by_key(&rows, "result");
    assert_eq!(root.fill.hex(), "#ffffffff");
    assert_eq!(root.fill, crate::ui::theme::palette().canvas);
}

/// The banner keeps its whole 56 pt line (height 70 at the title face's line
/// height) inside the page's 16 pt inset, so no edge cuts `RED TEAM WINS!`.
#[test]
fn the_banner_is_fully_inside_the_content_box() {
    let rows = frame_at(outcome(), report(), (1280.0, 720.0));
    let [rx, ry, rw, rh] = rect(&rows, "result");
    let [x, y, w, h] = rect(&rows, "result-text");
    let pad = rt::PAGE_PAD;
    assert!(
        x >= rx + pad - 0.5 && y >= ry + pad - 0.5,
        "banner starts outside the inset"
    );
    assert!(x + w <= rx + rw - pad + 0.5, "banner right past the inset");
    assert!(y + h <= ry + rh - pad + 0.5, "banner bottom past the inset");
}

/// `c3:9970-9972`: `n = max(260, plot.clientWidth)`, `o = n < 420 ? 160 : 180`.
/// Our plot width is `CARD_W - 2*(CARD_PAD_X + PANEL_PAD_X) = 504`, so the
/// reference height is 180 at both 1280x720 and 1024x640, with no per-size cap.
#[test]
fn the_plot_is_180_at_1280x720_and_1024x640() {
    for size in [(1280.0, 720.0), (1024.0, 640.0)] {
        let rows = frame_at(outcome(), report(), size);
        let [_, _, _, h] = rect(&rows, "report-plot");
        assert_eq!(h, chart_scale::H_WIDE, "plot at {size:?} is {h}, want 180");
    }
}

/// `.report-card{max-height:100%;overflow-y:auto}` (`1ba73cf.js`): the card's
/// visible height is the page's budget (viewport minus its padding, both gaps,
/// the banner and the actions), it is a vertical scrollport, and its content is
/// taller than that viewport at both sizes. A 160 cap or trimmed gaps would
/// make content fit and this assertion fail.
#[test]
fn the_card_keeps_its_page_budget_and_scrolls() {
    for (w, h) in [(1280.0, 720.0), (1024.0, 640.0)] {
        let rows = frame_at(outcome(), report(), (w, h));
        let banner_h = rect(&rows, "result-banner")[3];
        let actions_h = rect(&rows, "result-actions")[3];
        let budget = h - 2.0 * rt::PAGE_PAD - banner_h - actions_h - 2.0 * rt::RESULT_GAP;
        let card = by_key(&rows, "report-card");
        assert!(
            (card.rect[3] - budget).abs() < 1.0,
            "{w}x{h}: card visible {}, page budget {budget}",
            card.rect[3]
        );
        assert!(
            card.clips && card.scroll_axes[1] && !card.scroll_axes[0],
            "card is not a vertical scrollport"
        );
        let content = card_content_height(&rows);
        assert!(
            content > card.rect[3] + 0.5,
            "{w}x{h}: content {content} fits the {:.0} viewport, nothing to scroll",
            card.rect[3]
        );
    }
}

/// The content height the card needs: its lowest `report-` descendant plus its
/// own bottom padding, measured from the card's top. `rect` is the unscrolled
/// layout, so this stays the same after the viewport moves.
pub(super) fn card_content_height(rows: &[ElementInfo]) -> f32 {
    let [_, cy, _, _] = rect(rows, "report-card");
    let lowest = rows
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("report-") && k != "report-card")
        })
        .map(|e| e.rect[1] + e.rect[3])
        .fold(cy, f32::max);
    lowest + rt::CARD_PAD_B - cy
}

/// `.report{padding:16px}`: the action row keeps the page inset below it instead
/// of sitting flush on the window's bottom edge.
#[test]
fn the_action_row_clears_the_bottom_edge_by_its_token() {
    let rows = frame_at(outcome(), report(), (1280.0, 720.0));
    let [_, ry, _, rh] = rect(&rows, "result");
    let [_, y, _, h] = rect(&rows, "result-actions");
    let below = ry + rh - (y + h);
    assert!(
        below >= rt::PAGE_PAD - 0.5,
        "actions leave {below} below them, want at least {}",
        rt::PAGE_PAD
    );
}
