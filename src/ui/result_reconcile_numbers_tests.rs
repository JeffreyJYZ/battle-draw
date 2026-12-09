//! The card's own tallies: the chart and the winner's copy.

use super::*;
use crate::sim::battle::Band;
use crate::ui::chart;
use crate::ui::result_copy as copy;
use crate::ui::result_text::{band_text, banner_text, title_text};

#[test]
fn the_chart_ends_on_the_battle_survivors() {
    for (name, strokes) in [
        ("one brush", hold_the_line()),
        ("two brushes", two_brushes()),
        ("one each", one_each()),
    ] {
        let s = finished(&strokes, 3);
        let (outcome, report) = (s.outcome.as_ref().unwrap(), s.report.as_ref().unwrap());
        let last = *outcome.series.last().expect("no samples");
        for side in 0..2 {
            let survived = report.teams[side].survived;
            let alive = s
                .battle
                .as_ref()
                .unwrap()
                .world
                .units
                .iter()
                .filter(|u| u.alive && (u.team as usize) % 2 == side)
                .count() as u32;
            assert_eq!(
                survived, alive,
                "{name}: side {side} survivors are not alive"
            );
            let pointed = if side == 0 { last.1 } else { last.2 };
            assert_eq!(pointed, survived, "{name}: chart side {side} ends off");
            assert_eq!(
                drawn_u32(&frame(&s), &format!("report-end-{side}")),
                survived,
                "{name}: the drawn end label for side {side} is not the survivor count"
            );
        }
        let layout = chart::layout(&outcome.series, 400.0, 160.0).expect("no plot");
        assert_eq!(layout.t_end, last.0, "{name}: the plot's end time");
        for side in 0..2 {
            assert_eq!(
                layout.ends[side].count, report.teams[side].survived,
                "{name}: the plotted end dot for side {side}"
            );
        }
    }
}

#[test]
fn the_chart_peaks_at_what_was_drawn() {
    for (name, strokes) in [
        ("one brush", hold_the_line()),
        ("two brushes", two_brushes()),
    ] {
        let s = finished(&strokes, 5);
        let b = s.battle.as_ref().unwrap();
        let (outcome, report) = (s.outcome.as_ref().unwrap(), s.report.as_ref().unwrap());
        for side in 0..2 {
            let peak = outcome
                .series
                .iter()
                .map(|x| if side == 0 { x.1 } else { x.2 })
                .max()
                .expect("no samples");
            let start = b.start_counts[side];
            let drawn = b
                .world
                .units
                .iter()
                .filter(|u| (u.team as usize) % 2 == side)
                .count() as u32;
            assert_eq!(peak, start, "{name}: side {side} peaks above its start");
            assert_eq!(
                drawn, start,
                "{name}: side {side} spawned a different number"
            );
            assert_eq!(
                report.teams[side].fielded, start,
                "{name}: side {side} fielded a different number than it started with"
            );
        }
    }
}

#[test]
fn winner_banner_title_badge_and_band_agree() {
    for strokes in [hold_the_line(), two_brushes()] {
        let s = finished(&strokes, 13);
        let b = s.battle.as_ref().unwrap();
        let outcome = s.outcome.as_ref().unwrap();
        let report = s.report.as_ref().unwrap();
        let card = frame(&s);
        let side = outcome.winner.map(|t| t.index());
        assert_eq!(b.winner, side.map(|s| s as u8), "the sim's winner");
        assert_eq!(drawn(&card, "result-text"), banner_text(outcome.winner));
        assert_eq!(drawn(&card, "report-title"), title_text(outcome.winner));
        for s in 0..2 {
            let badge = card
                .iter()
                .find(|e| e.key.as_deref() == Some(&format!("report-badge-text-{s}")));
            assert_eq!(
                badge.is_some(),
                side == Some(s),
                "side {s}: the Winner chip is on the wrong panel"
            );
            if let Some(b) = badge {
                assert_eq!(b.text.as_deref(), Some(copy::WINNER_BADGE));
            }
        }
        let side = side.expect("this fixture has a winner");
        let ratio = report.teams[side].survived as f32 / b.start_counts[side] as f32;
        assert_eq!(
            outcome.band,
            Band::of(Some(side as u8), ratio),
            "the band does not follow from the survivors"
        );
        assert_eq!(outcome.band, b.band(), "the sim's own band");
        let sub = drawn(&card, "report-sub");
        assert!(
            sub.starts_with(band_text(outcome.band)),
            "the band line {sub:?} does not name the band"
        );
    }
}
