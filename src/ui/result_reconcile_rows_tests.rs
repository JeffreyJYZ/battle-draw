//! The per-unit rows and the result clock: the two numbers a player reads directly.

use super::*;
use crate::ui::result_copy as copy;
use crate::ui::result_state::sub_text;

#[test]
fn unit_rows_add_up_to_their_team_totals() {
    for strokes in [hold_the_line(), two_brushes()] {
        let s = finished(&strokes, 7);
        let b = s.battle.as_ref().unwrap();
        let report = s.report.as_ref().unwrap();
        let card = frame(&s);
        for (side, team) in report.teams.iter().enumerate() {
            let fielded: u32 = team.units().iter().map(|u| u.fielded).sum();
            let survived: u32 = team.units().iter().map(|u| u.survived).sum();
            assert_eq!(fielded, team.fielded, "side {side}: rows do not add up");
            assert_eq!(
                survived, team.survived,
                "side {side}: survivors do not add up"
            );
            assert_eq!(
                team.fielded, b.start_counts[side],
                "side {side}: the initial count is not what was drawn"
            );
            for (i, row) in team.rows.iter().enumerate() {
                let spawned = b
                    .world
                    .units
                    .iter()
                    .filter(|u| (u.team as usize) % 2 == side && u.def as u32 == row.brush)
                    .count() as u32;
                let living = b
                    .world
                    .units
                    .iter()
                    .filter(|u| {
                        u.alive && (u.team as usize) % 2 == side && u.def as u32 == row.brush
                    })
                    .count() as u32;
                if !row.total {
                    assert_eq!(
                        (row.fielded, row.survived),
                        (spawned, living),
                        "side {side} row {i} is not the world's own count"
                    );
                }
                let want = format!("{} {} {}", row.fielded, copy::ARROW, row.survived);
                assert_eq!(
                    drawn(&card, &format!("report-unit-counts-{side}-{i}")),
                    want,
                    "side {side} row {i}"
                );
            }
            let totals: Vec<_> = team.rows.iter().filter(|r| r.total).collect();
            assert_eq!(totals.len(), usize::from(team.units().len() > 1));
            if let Some(total) = totals.first() {
                assert_eq!((total.fielded, total.survived), (fielded, survived));
            }
        }
        assert!(
            report.teams[0].fielded > 0 && report.teams[1].fielded > 0,
            "the fixture fielded nothing"
        );
    }
}

#[test]
fn the_clock_is_the_result_tick_and_the_drawn_words() {
    for strokes in [hold_the_line(), two_brushes()] {
        let s = finished(&strokes, 11);
        let b = s.battle.as_ref().unwrap();
        let outcome = s.outcome.as_ref().unwrap();
        let ticks = b.world.tick;
        assert!(
            (outcome.duration * 60.0 - ticks as f32).abs() < 1.0,
            "duration {} is not tick {ticks} / 60",
            outcome.duration
        );
        assert_eq!(
            copy::in_words(outcome.duration),
            copy::in_words(ticks as f32 / 60.0),
            "the displayed clock rounds differently from the tick"
        );
        let want = sub_text(outcome.band, outcome.duration);
        assert_eq!(drawn(&frame(&s), "report-sub"), want);
        let secs = (ticks as f32 / 60.0).round() as u32;
        if secs < 60 {
            assert!(
                want.ends_with(&copy::in_words(secs as f32)),
                "the drawn clock {want:?} is not the result tick"
            );
        }
    }
}
