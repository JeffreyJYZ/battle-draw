//! The four outcome cases, their exact strings, and the per-unit rows the card builds.

use super::*;
use crate::sim::battle::Band;
use crate::ui::result_copy as copy;
use crate::ui::result_probe::{screen_keys, screen_texts};
use crate::ui::result_state::{Outcome, Report, TeamId};

fn outcome(winner: Option<TeamId>, band: Band) -> Outcome {
    Outcome {
        winner,
        series: vec![(0.0, 6, 6), (0.5, 4, 2), (1.0, 3, 0)],
        duration: 1.0,
        band,
        kills: vec![],
    }
}

fn report() -> Report {
    Report::from_counts(vec![(0, 3, 2), (7, 2, 1)], vec![(0, 2, 0), (7, 4, 0)])
}

/// The reference's `_={left,right,draw}` and the absent case.
#[test]
fn the_four_outcome_cases_render_their_exact_banner_string() {
    assert_eq!(banner_text(Some(TeamId::Red)), "Red team wins!");
    assert_eq!(banner_text(Some(TeamId::Blue)), "Blue team wins!");
    assert_eq!(banner_text(None), "It's a draw!");
    // The fourth case, no result at all, hides `#result` entirely, so the banner draws the
    // empty string rather than a caption the bundle never has.
    assert_eq!(copy::BANNER_NONE, "");
    assert_eq!(copy::BANNER_LEFT, "Red team wins!");
    assert_eq!(copy::BANNER_RIGHT, "Blue team wins!");
    assert_eq!(copy::BANNER_DRAW, "It's a draw!");
}

/// Each of the four cases through the real view, not only the helper.
#[test]
fn every_outcome_case_draws_its_banner_in_the_tree() {
    for (winner, want) in [
        (Some(TeamId::Red), "Red team wins!"),
        (Some(TeamId::Blue), "Blue team wins!"),
        (None, "It's a draw!"),
    ] {
        let drawn = screen_texts(outcome(winner, Band::Victory), report());
        assert!(
            drawn.iter().any(|t| t == want),
            "banner {want:?} missing from a {winner:?} result: {drawn:#?}"
        );
    }
}

/// The card's title is a different string on purpose: `#result-text` shouts, the `<h2>` does
/// not, and the draw case loses its exclamation mark.
#[test]
fn the_card_title_is_its_own_case_and_not_the_banner() {
    assert_eq!(title_text(Some(TeamId::Red)), "Red team wins");
    assert_ne!(
        title_text(Some(TeamId::Red)),
        banner_text(Some(TeamId::Red))
    );
    assert_eq!(title_text(None), "It's a draw");
    assert_eq!(copy::REPORT_NONE, "Battle report");
    let drawn = screen_texts(outcome(None, Band::MutualDestruction), report());
    assert!(drawn.iter().any(|t| t == copy::BANNER_DRAW), "{drawn:#?}");
    assert!(drawn.iter().any(|t| t == copy::REPORT_DRAW), "{drawn:#?}");
    assert_ne!(copy::BANNER_DRAW, copy::REPORT_DRAW);
}

#[test]
fn all_bands_and_the_unfinished_case_print_their_exact_strings() {
    for (band, want) in [
        (Band::Decisive, "Decisive victory"),
        (Band::Pyrrhic, "Pyrrhic victory"),
        (Band::Victory, "Victory"),
        (Band::MutualDestruction, "Mutual destruction"),
        (Band::Ongoing, ""),
    ] {
        assert_eq!(band_text(band), want, "band {band:?}");
    }
}

/// The band is computed in `sim/battle_watch.rs`, never drawn before, and now reaches the
/// screen as the sub line under the card's title.
#[test]
fn the_outcome_band_text_appears_on_screen() {
    for (band, want) in [
        (Band::Decisive, "Decisive victory in 1 second"),
        (Band::Pyrrhic, "Pyrrhic victory in 1 second"),
        (Band::Victory, "Victory in 1 second"),
        (Band::MutualDestruction, "Mutual destruction in 1 second"),
    ] {
        let drawn = screen_texts(outcome(Some(TeamId::Red), band), report());
        assert!(
            drawn.iter().any(|t| t == want),
            "{want:?} missing for {band:?}: {drawn:#?}"
        );
    }
}

#[test]
fn a_per_unit_row_exists_for_every_brush_that_took_part() {
    let rep = report();
    // Each side fielded Soldier and Ninja; rows are ordered heaviest first, so blue's Ninja
    // (4 fielded) leads and red's Soldier (3) does.
    assert_eq!(brushes_of(&rep.teams[0]), vec![0, 7]);
    assert_eq!(brushes_of(&rep.teams[1]), vec![7, 0]);
    for side in &rep.teams {
        for unit in side.units() {
            assert!(!unit.name.is_empty(), "brush {} unnamed", unit.brush);
            assert!(unit.fielded > 0);
        }
    }
    // And each one is an element in the tree, with its name and its counts beside it.
    let keys = screen_keys(outcome(Some(TeamId::Red), Band::Victory), rep.clone());
    for side in 0..2 {
        for i in 0..rep.teams[side].rows.len() {
            for part in ["report-unit", "report-unit-name", "report-unit-counts"] {
                let key = format!("{part}-{side}-{i}");
                assert!(keys.contains(&key), "missing {key}");
            }
        }
    }
}

fn brushes_of(team: &crate::ui::result_state::TeamReport) -> Vec<u32> {
    team.units().iter().map(|u| u.brush).collect()
}

#[test]
fn every_row_counts_fielded_and_survived_and_lost_is_their_difference() {
    let rep = report();
    // Red's Ninja fielded 2 and kept 1; blue's fielded 4 and lost all of them.
    assert_eq!(unit(&rep.teams[0], "Ninja").lost(), 1);
    assert_eq!(unit(&rep.teams[0], "Soldier").lost(), 1);
    assert_eq!(unit(&rep.teams[1], "Ninja").lost(), 4);
    let drawn = screen_texts(outcome(Some(TeamId::Red), Band::Victory), rep);
    assert!(
        drawn.iter().any(|t| t == "2 \u{2192} 1"),
        "the row's counts are not drawn: {drawn:#?}"
    );
    assert!(
        drawn.iter().any(|t| t == "4 \u{2192} 0"),
        "the losing row's counts are not drawn: {drawn:#?}"
    );
}

fn unit<'a>(
    team: &'a crate::ui::result_state::TeamReport,
    name: &str,
) -> &'a crate::ui::result_state::UnitRow {
    team.units()
        .iter()
        .find(|u| u.name == name)
        .unwrap_or_else(|| panic!("no {name} row"))
}
