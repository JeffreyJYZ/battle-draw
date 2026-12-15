//! The report's numbers: the bands' copy, the rows, and the tallies a battle gives.

use std::borrow::Cow;

use super::*;
use crate::sim::battle::Band;

#[test]
fn the_banner_is_the_bundles_wording() {
    assert_eq!(banner_text(Some(TeamId::Red)), "Red team wins!");
    assert_eq!(banner_text(Some(TeamId::Blue)), "Blue team wins!");
    assert_eq!(banner_text(None), "It's a draw!");
}

#[test]
fn the_report_title_is_the_cards_own_case() {
    assert_eq!(title_text(Some(TeamId::Red)), "Red team wins");
    assert_eq!(title_text(Some(TeamId::Blue)), "Blue team wins");
    assert_eq!(title_text(None), "It's a draw");
}

#[test]
fn every_band_prints_the_bundles_string() {
    assert_eq!(band_text(Band::Decisive), "Decisive victory");
    assert_eq!(band_text(Band::Pyrrhic), "Pyrrhic victory");
    assert_eq!(band_text(Band::Victory), "Victory");
    assert_eq!(band_text(Band::MutualDestruction), "Mutual destruction");
    assert_eq!(
        band_text(Band::Ongoing),
        "",
        "an unfinished round names none"
    );
}

#[test]
fn the_sub_line_joins_the_band_and_the_clock() {
    assert_eq!(
        sub_text(Band::Decisive, 125.0),
        "Decisive victory in 2 minutes 5 seconds"
    );
    assert_eq!(sub_text(Band::Pyrrhic, 1.0), "Pyrrhic victory in 1 second");
}

#[test]
fn rows_are_heaviest_first_and_end_in_a_total() {
    let r = report_for(
        TeamId::Red,
        vec![(RowKey::Live(0), 12, 4), (RowKey::Live(7), 30, 9)],
    );
    assert_eq!(r.rows.len(), 3);
    assert_eq!(r.rows[0].name, "Ninja", "30 fielded first");
    assert_eq!(r.rows[1].name, "Soldier");
    let total = r.rows.last().unwrap();
    assert!(total.total);
    assert_eq!(total.name, "Total");
    assert_eq!(total.fielded, 42);
    assert_eq!(total.survived, 13);
}

#[test]
fn a_single_brush_team_gets_no_total_row() {
    let r = report_for(TeamId::Blue, vec![(RowKey::Live(0), 5, 2)]);
    assert_eq!(r.rows.len(), 1);
    assert!(!r.rows[0].total);
    assert_eq!(r.units().len(), 1);
}

#[test]
fn lost_is_fielded_minus_survived_and_never_negative() {
    let row = UnitRow {
        brush: 0,
        name: Cow::Borrowed("Soldier"),
        fielded: 3,
        survived: 1,
        total: false,
    };
    assert_eq!(row.lost(), 2);
    let odd = UnitRow { survived: 9, ..row };
    assert_eq!(odd.lost(), 0);
}

#[test]
fn an_empty_team_reports_zeros() {
    let r = report_for(TeamId::Red, vec![]);
    assert!(r.rows.is_empty());
    assert_eq!((r.fielded, r.survived, r.lost()), (0, 0, 0));
    assert_eq!(Report::empty().teams[0], r);
}

#[test]
fn a_battle_tallies_one_row_per_brush_per_team() {
    use crate::app::{AppState, stroke};
    use crate::types::Drawing;

    let mut left = Drawing::default();
    left.strokes.push(stroke(0, 200.0, 320.0, 320.0));
    left.strokes.push(stroke(7, 200.0, 320.0, 260.0));
    let mut right = Drawing::default();
    right.strokes.push(stroke(0, 960.0, 1080.0, 320.0));
    let mut s = AppState::new();
    s.editor.drawing.strokes = left.strokes.clone();
    s.editor.drawing.strokes.extend(right.strokes.clone());
    s.start_battle();
    let b = s.battle.as_ref().expect("battle built");
    let report = Report::from_battle(b);

    let red = &report.teams[0];
    assert_eq!(red.team, TeamId::Red);
    assert_eq!(red.units().len(), 2, "two brushes were drawn on the left");
    assert!(red.fielded > 0);
    assert_eq!(
        red.fielded, red.survived,
        "a held round has lost nothing yet"
    );
    let brushes: Vec<u32> = red.units().iter().map(|u| u.brush).collect();
    assert!(brushes.contains(&0) && brushes.contains(&7), "{brushes:?}");
    for unit in red.units() {
        assert!(!unit.name.is_empty(), "brush {} unnamed", unit.brush);
    }
    assert_eq!(report.teams[1].units().len(), 1, "one brush on the right");
    // Totals agree with the rows they summarise.
    assert_eq!(
        red.fielded,
        red.units().iter().map(|u| u.fielded).sum::<u32>()
    );
    assert_eq!(
        red.survived,
        red.units().iter().map(|u| u.survived).sum::<u32>()
    );
}

#[test]
fn an_empty_battle_reports_no_rows() {
    let b = crate::sim::battle::Battle::new_normal(
        &crate::types::Drawing::default(),
        &crate::types::Drawing::default(),
        1,
    );
    let report = Report::from_battle(&b);
    assert!(report.teams[0].rows.is_empty());
    assert!(report.teams[1].rows.is_empty());
    assert_eq!(report.teams[0].fielded, 0);
}
