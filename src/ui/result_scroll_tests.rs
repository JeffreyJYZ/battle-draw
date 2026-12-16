//! The result card's contents after 2026-12-16: the card is a vertical
//! scrollport at every size, so the last highlight tile and the tile text are
//! reached by scrolling rather than by shrinking the plot or the gaps.
//!
//! Test data and the page budget live in [`super::layout_tests`]; the scroll is
//! driven through Rune's public `Tx::scroll_to_instant` in
//! [`crate::ui::result_probe::frame_at_scrolled`].

use crate::ui::result_probe::{frame_at, frame_at_scrolled};
use crate::ui::result_theme as rt;
use rune::ElementInfo;

use super::layout_tests::{by_key, card_content_height, outcome, rect, report};

/// Every tile, in key order, by its row key `report-highlight-<i>`.
fn tiles<'a>(rows: &'a [ElementInfo]) -> Vec<&'a ElementInfo> {
    rows.iter()
        .filter(|e| {
            e.key
                .as_deref()
                .and_then(|k| k.strip_prefix("report-highlight-"))
                .is_some_and(|rest| rest.parse::<usize>().is_ok())
        })
        .collect()
}

/// `.report-highlights{grid-auto-columns:1fr}`: each tile is an equal share of
/// the card's inner width, so the last one ends inside it horizontally. The
/// vertical overflow is the scrollport's job, covered below.
#[test]
fn every_highlight_tile_ends_inside_the_card() {
    let rows = frame_at(outcome(), report(), (1280.0, 720.0));
    let [cx, _, cw, _] = rect(&rows, "report-card");
    let inner_left = cx + rt::CARD_PAD_X;
    let inner_right = cx + cw - rt::CARD_PAD_X;
    let all = tiles(&rows);
    assert_eq!(all.len(), 3, "the captured battle draws three tiles");
    for tile in all {
        let [x, _, w, _] = tile.rect;
        assert!(x >= inner_left - 0.5, "{:?} starts at {x}", tile.key);
        assert!(
            x + w <= inner_right + 0.5,
            "{:?} ends at {}",
            tile.key,
            x + w
        );
    }
}

/// One total line per team: the `.report-unit.total` row. The panel's separate
/// totals line printed the same `from → to` a second time and is gone.
#[test]
fn each_team_draws_exactly_one_total_line() {
    let rows = frame_at(outcome(), report(), (1280.0, 720.0));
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

/// The reference scrolls to the bottom of `.report-card`, so the last tile is
/// clipped before the scroll and fully visible after it. Drives the real Rune
/// scroll request; a 160 plot cap or gaps trimmed to fit would make the tile
/// visible at rest and fail the first assertion. Banner and actions never move.
#[test]
fn the_scroll_reaches_the_last_tile_at_both_sizes() {
    for size in [(1280.0, 720.0), (1024.0, 640.0)] {
        let rows = frame_at(outcome(), report(), size);
        let card = by_key(&rows, "report-card");
        let content = card_content_height(&rows);
        assert!(content > card.rect[3] + 0.5, "{size:?}: nothing to scroll");
        let last = tiles(&rows).last().copied().expect("no highlight tile");
        assert!(
            last.visible[3] < last.rect[3] - 0.5,
            "{size:?}: last tile is not clipped at rest ({:.0} of {:.0})",
            last.visible[3],
            last.rect[3]
        );

        let moved = frame_at_scrolled(outcome(), report(), size, 100_000.0);
        let card2 = by_key(&moved, "report-card");
        let last2 = tiles(&moved)
            .last()
            .copied()
            .expect("no highlight tile after scrolling");
        assert!(
            last2.rect[1] < last.rect[1] - 1.0,
            "{size:?}: content did not move up: {} -> {}",
            last.rect[1],
            last2.rect[1]
        );
        assert!(
            (last2.visible[3] - last2.rect[3]).abs() < 0.5,
            "{size:?}: last tile still clipped after scrolling ({:.0} of {:.0})",
            last2.visible[3],
            last2.rect[3]
        );
        assert!(
            last2.visible[1] + last2.visible[3] <= card2.visible[1] + card2.visible[3] + 0.5,
            "{size:?}: last tile past the card viewport after scrolling"
        );
        for key in ["result-text", "result-actions"] {
            let before = by_key(&rows, key);
            let after = by_key(&moved, key);
            assert_eq!(before.rect, after.rect, "{key} moved with the scroll");
            assert!(
                (after.visible[3] - after.rect[3]).abs() < 0.5,
                "{key} no longer fully visible"
            );
        }
    }
}

/// No tile text is line-clamped; each prints its lines. At rest the last tile's
/// text is clipped by the scrollport, and scrolling brings all three texts back
/// to their full laid-out height and position.
#[test]
fn every_tile_text_is_fully_rendered_after_scrolling() {
    let rows = frame_at(outcome(), report(), (1280.0, 720.0));
    let texts: Vec<&ElementInfo> = rows
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("report-highlight-text-"))
        })
        .collect();
    assert_eq!(texts.len(), 3, "the captured battle draws three tile texts");
    for e in &texts {
        let key = e.key.as_deref().unwrap_or("");
        assert!(!e.text_cut, "{key} is line-clamped");
        assert!(
            e.text_size.map(|t| t[1]).unwrap_or(0.0) > 0.0,
            "{key} laid out no text"
        );
    }

    let moved = frame_at_scrolled(outcome(), report(), (1280.0, 720.0), 100_000.0);
    let after: Vec<&ElementInfo> = moved
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("report-highlight-text-"))
        })
        .collect();
    assert_eq!(after.len(), 3);
    for e in after {
        let key = e.key.as_deref().unwrap_or("");
        let [_, y, _, h] = e.rect;
        let [_, vy, _, vh] = e.visible;
        assert!(
            (vh - h).abs() < 0.5,
            "{key}: only {vh} of {h} visible after scrolling"
        );
        assert!(
            (vy - y).abs() < 0.5,
            "{key}: visible from {vy}, drawn at {y}"
        );
    }
}
