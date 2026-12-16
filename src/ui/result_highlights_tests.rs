//! The highlight rules: tile choice and order, the empty cases, the card wiring, and the
//! kill log's on/off switch.

use super::*;
use crate::sim::battle::{Band, Battle as SimBattle};
use crate::sim::kill_log::{CAUSE_BLOW, Kill, KillLog, KillRecord, NO_BRUSH, NO_TEAM};
use crate::types::Drawing;
use crate::ui::result_highlight_copy as hc;
use crate::ui::result_probe::{screen_keys, screen_texts};

fn kill(time: f32, attacker: Option<(u16, u8)>, victim: u16, victim_team: u8) -> KillRecord {
    KillRecord {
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
    }
}

fn outcome(kills: Vec<KillRecord>) -> Outcome {
    Outcome {
        winner: Some(TeamId::Red),
        series: vec![
            (0.0, 3, 2),
            (1.0, 2, 2),
            (2.0, 2, 1),
            (3.0, 2, 1),
            (4.0, 1, 1),
            (5.0, 1, 0),
        ],
        duration: 5.0,
        band: Band::Victory,
        kills,
    }
}

fn report() -> Report {
    Report::from_counts(vec![(0, 2, 1)], vec![(5, 1, 0)])
}

/// Four Soldier kills on an Archer, then an Archer killing its own.
#[test]
fn several_kills_make_the_references_tiles_in_order() {
    let kills = vec![
        kill(1.0, Some((0, 0)), 5, 1),
        kill(2.0, Some((0, 0)), 5, 1),
        kill(3.0, Some((0, 0)), 5, 1),
        kill(4.0, Some((0, 0)), 5, 1),
        kill(5.0, Some((5, 1)), 5, 1),
    ];
    let got = highlights(&outcome(kills), &report());
    let want = [
        (HighlightKind::Mvp, "A red soldier took down 4"),
        (
            HighlightKind::Friendly,
            "A blue archer took out one of its own",
        ),
        (
            HighlightKind::First,
            "A red soldier took down a blue archer 1s in",
        ),
    ];
    assert_eq!(got.len(), want.len(), "{got:#?}");
    for (tile, (kind, text)) in got.iter().zip(want) {
        assert_eq!(tile.kind, kind);
        assert_eq!(tile.text, text);
    }
}

/// A short, peaceful battle: no kills, too few units for the winner block, no 3-second rout.
#[test]
fn a_clean_battle_shows_no_tiles() {
    let o = Outcome {
        winner: Some(TeamId::Red),
        series: vec![(0.0, 2, 2), (1.0, 2, 1), (2.0, 2, 0)],
        duration: 2.0,
        band: Band::Victory,
        kills: vec![],
    };
    let r = Report::from_counts(vec![(0, 2, 2)], vec![(0, 2, 0)]);
    assert!(highlights(&o, &r).is_empty(), "{:#?}", highlights(&o, &r));
}

/// A draw has no winner block, only the wipeout tile.
#[test]
fn a_draw_shows_the_wipeout_tile() {
    let o = Outcome {
        winner: None,
        series: vec![(0.0, 1, 1), (1.0, 0, 0)],
        duration: 1.0,
        band: Band::MutualDestruction,
        kills: vec![],
    };
    let r = Report::from_counts(vec![(0, 1, 0)], vec![(0, 1, 0)]);
    let got = highlights(&o, &r);
    assert_eq!(got.len(), 1, "{got:#?}");
    assert_eq!(got[0].kind, HighlightKind::Wipeout);
    assert_eq!(got[0].text, hc::WIPEOUT_TEXT);
}

/// The card draws exactly what the state layer computed: a key, a label and the text each.
#[test]
fn the_card_draws_the_computed_tiles() {
    let kills = vec![
        kill(1.0, Some((0, 0)), 5, 1),
        kill(2.0, Some((0, 0)), 5, 1),
        kill(3.0, Some((0, 0)), 5, 1),
        kill(4.0, Some((0, 0)), 5, 1),
        kill(5.0, Some((5, 1)), 5, 1),
    ];
    let (o, r) = (outcome(kills), report());
    let texts = screen_texts(o.clone(), r.clone());
    let keys = screen_keys(o.clone(), r.clone());
    assert!(keys.contains(&"report-highlights".to_string()));
    for (i, h) in highlights(&o, &r).iter().enumerate() {
        assert!(keys.contains(&format!("report-highlight-{i}")), "tile {i}");
        assert!(keys.contains(&format!("report-highlight-label-{i}")));
        assert!(texts.contains(&h.text), "{:?} not drawn", h.text);
        assert!(
            texts.iter().any(|t| t == h.label),
            "{:?} not drawn",
            h.label
        );
    }
}

/// Nothing is recorded while the log is off; enabling it keeps the next kill.
#[test]
fn the_kill_log_stays_off_until_enabled() {
    let mut log = KillLog::new();
    assert!(!log.enabled);
    log.record(1.0, Some((0, 0)), 5, 1, CAUSE_BLOW);
    assert!(log.is_empty(), "recorded while disabled");
    log.enabled = true;
    log.record(2.0, Some((0, 0)), 5, 1, CAUSE_BLOW);
    assert_eq!(log.len(), 1);
    assert_eq!(log.iter().next().unwrap().time, 2.0);
}

/// A battle the app starts carries the list; one built bare in a test does not.
#[test]
fn a_real_battle_enables_the_log_and_a_bare_one_does_not() {
    let bare = SimBattle::new_normal(&Drawing::default(), &Drawing::default(), 1);
    assert!(!bare.world.records.kills.enabled);
    // 2026-12-16: teams, because `setTeams(t)` is what enables the log
    // (`c3e6031.pretty.js:10413`); a normal round now leaves it off.
    let mut app = crate::app::AppState::new();
    app.editor.team_battle = true;
    app.start_battle();
    let started = app.battle.as_ref().expect("a battle");
    assert!(started.world.records.kills.enabled);
}
