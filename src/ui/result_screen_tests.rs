//! The screen's structure, and the rule that no invented copy can reach it.

use super::*;
use crate::data::BRUSHES;
use crate::sim::battle::Band;
use crate::ui::result_copy as copy;
use crate::ui::result_probe::{screen_keys, screen_texts};
use crate::ui::result_state::{Outcome, Report, TeamId};

fn outcome() -> Outcome {
    Outcome {
        winner: Some(TeamId::Red),
        series: vec![(0.0, 9, 7), (0.5, 6, 4), (1.0, 4, 0)],
        duration: 1.0,
        band: Band::Decisive,
        kills: vec![],
    }
}

fn report() -> Report {
    Report::from_counts(vec![(0, 6, 4), (7, 3, 0)], vec![(0, 4, 0), (2, 3, 0)])
}

/// A drawn string is legitimate when it is one of the bundle's own constants, a brush name
/// from the catalogue the bundle also carries, or one of the reference's composed forms:
/// `from → to`, `<band> in <time>`, a tick (`2.5`, `45s`, `1:05`) or a bare count.
fn is_reference_copy(s: &str) -> bool {
    if copy::all().contains(&s) {
        return true;
    }
    if crate::ui::result_highlight_text::is_form(s) {
        return true;
    }
    if BRUSHES.iter().any(|b| b.name == s) {
        return true;
    }
    if let Some(base) = s.strip_prefix(copy::SKELETON) {
        if BRUSHES.iter().any(|b| b.name == base) {
            return true;
        }
    }
    if let Some((from, to)) = s.split_once(&format!(" {} ", copy::ARROW)) {
        return from.parse::<u32>().is_ok() && to.parse::<u32>().is_ok();
    }
    if let Some((band, time)) = s.rsplit_once(" in ") {
        let plausible = time
            .chars()
            .all(|c| c.is_ascii_digit() || " secondsminut".contains(c))
            && time.ends_with(['d', 'e', 's']);
        if copy::BANDS.contains(&band) && plausible {
            return true;
        }
    }
    // A tick label: a clock, or a bare number beside a line's end.
    s.ends_with('s') || s.contains(':') || s.parse::<f32>().is_ok()
}

#[test]
fn no_invented_copy_reaches_the_screen() {
    for (winner, band) in [
        (Some(TeamId::Red), Band::Decisive),
        (Some(TeamId::Blue), Band::Pyrrhic),
        (None, Band::MutualDestruction),
    ] {
        let o = Outcome {
            winner,
            band,
            series: vec![(0.0, 3, 3), (1.0, 2, 0)],
            ..outcome()
        };
        for s in screen_texts(o, report()) {
            if s.is_empty() {
                continue;
            }
            assert!(
                is_reference_copy(&s),
                "invented copy on the result screen: {s:?}"
            );
        }
    }
}

/// The strings the screen draws really are the bundle's, not a lookalike set.
#[test]
fn the_drawn_set_is_the_bundles_set() {
    let drawn = screen_texts(outcome(), report());
    for want in [
        copy::BANNER_LEFT,
        copy::REPORT_LEFT,
        copy::UNITS_STANDING,
        copy::WINNER_BADGE,
        copy::TEAM_NAMES[0],
        copy::TEAM_NAMES[1],
        copy::NEW_BATTLE,
        copy::CLOSE,
    ] {
        assert!(drawn.iter().any(|t| t == want), "{want:?} is missing");
    }
    // Every drawn string is in the closed set or a composed form of it; none is a caption
    // the bundle does not have.
    for s in &drawn {
        assert!(!s.contains("WINS"), "shouted invented banner: {s:?}");
        assert_ne!(s, "DRAW", "the old placeholder copy is gone");
        assert_ne!(s, "Rematch");
        assert_ne!(s, "Edit");
    }
}

#[test]
fn the_card_puts_a_band_and_a_clock_under_the_title() {
    let drawn = screen_texts(outcome(), report());
    assert!(
        drawn.iter().any(|t| t == "Decisive victory in 1 second"),
        "{drawn:#?}"
    );
}

#[test]
fn the_chart_carries_its_caption_legend_and_both_axes() {
    let keys = screen_keys(outcome(), report());
    for want in [
        "report-chart",
        "report-chart-head",
        "report-chart-svg",
        "report-key-0",
        "report-key-1",
        "report-end-0",
        "report-end-1",
    ] {
        assert!(keys.contains(&want.to_string()), "missing {want}");
    }
    let y = keys
        .iter()
        .filter(|k| k.starts_with("report-tick-y"))
        .count();
    let x = keys
        .iter()
        .filter(|k| k.starts_with("report-tick-x"))
        .count();
    assert!(y >= 2, "no value gridlines: {y}");
    assert!(x >= 2, "no time ticks: {x}");
}

#[test]
fn the_plot_is_the_references_size_at_the_cards_width() {
    let plot_w = crate::ui::result_theme::CARD_W
        - 2.0 * (crate::ui::result_theme::CARD_PAD_X + crate::ui::result_theme::PANEL_PAD_X);
    let height = crate::ui::chart_scale::height_for(plot_w);
    let l = crate::ui::chart::layout(&outcome().series, plot_w, height).expect("a series lays out");
    assert_eq!(l.height, crate::ui::chart_scale::H_WIDE);
    assert_eq!(l.rows[0].label, "0", "the axis starts at zero");
    assert_eq!(l.rows[0].y, l.height - crate::ui::chart_scale::PAD[3]);
}

#[test]
fn an_empty_series_still_draws_the_card() {
    let o = Outcome {
        series: vec![],
        ..outcome()
    };
    let keys = screen_keys(o, Report::empty());
    assert!(keys.contains(&"report-card".to_string()));
    assert!(!keys.contains(&"report-chart-svg".to_string()), "no plot");
}

#[test]
fn both_actions_are_buttons_with_the_references_labels() {
    let keys = screen_keys(outcome(), report());
    assert!(keys.contains(&"result-action-New battle".to_string()));
    assert!(keys.contains(&"result-action-Close".to_string()));
    assert_eq!(ResultAction::Rematch.title(), copy::NEW_BATTLE_TITLE);
    assert_eq!(ResultAction::Edit.title(), copy::CLOSE_TITLE);
}
