//! The degenerate ends: a held round with no deaths, a side that fielded nothing, a battle
//! too long to end inside the test budget, and a mutual wipe.

use super::*;
use crate::sim::battle::{Band, Battle};
use crate::sim::damage;
use crate::types::Drawing;
use crate::ui::result_report::Report;

#[test]
fn a_held_battle_that_lost_nothing_reports_what_was_drawn() {
    let mut s = app(&one_each(), 17);
    s.editor.team_battle = true;
    s.start_battle();
    let b = s.battle.as_ref().unwrap();
    assert!(!b.started, "a team round starts held");
    let report = Report::from_battle(b);
    for side in 0..2 {
        let team = &report.teams[side];
        assert_eq!(team.fielded, team.survived, "side {side} lost nothing");
        assert_eq!(team.fielded, b.start_counts[side]);
        assert_eq!(team.lost(), 0);
    }
}

#[test]
fn a_side_that_fielded_nothing_has_no_rows_and_cannot_lose() {
    let empty = Drawing::default();
    let one = Drawing {
        strokes: hold_the_line()
            .iter()
            .map(|(b, x0, x1, y)| stroke(*b, *x0, *x1, *y))
            .collect(),
    };
    // 2026-12-16: team mode, so the fielded guard is actually exercised by the watch.
    let mut b = Battle::new_team(&empty, &one, 19);
    b.started = true;
    for _ in 0..600 {
        b.tick(1.0 / 60.0);
    }
    assert!(!b.done, "a side that never fielded must not lose");
    let report = Report::from_battle(&b);
    assert!(report.teams[0].rows.is_empty());
    assert_eq!((report.teams[0].fielded, report.teams[0].survived), (0, 0));
    assert!(report.teams[1].fielded > 0);
}

/// A round long enough to matter, and finite. It used to be a lone Giant
/// against two Soldiers, which passed only because the Giant could never land
/// a blow: that fixture was testing the stall this repo no longer has.
///
/// Seven ranks of Giants a side, drawn apart so the armies have to close, is
/// 168 high-HP units grinding for minutes and then resolving. The reference
/// allows any length here: its watch ends a round only when a side reaches zero
/// (`c3e6031.pretty.js:10443-10457`).
///
/// How long it actually takes is a property of the trajectory, not of this
/// test, and it differs enough between machines to have failed CI: 9442 ticks
/// (157 s) here, and a result before 130 s on Linux for the same drawing. So the
/// length claimed below is a floor both platforms clear by an order of
/// magnitude, never an observation from one of them.
#[test]
fn a_very_long_battle_keeps_its_tally() {
    let giant = crate::sim::defs::index_of("Giant") as u32;
    let mut strokes = Vec::new();
    for k in 0..7 {
        let y = 60.0 + k as f32 * 46.0;
        strokes.push((giant, 60.0, 560.0, y));
        strokes.push((giant, 720.0, 1220.0, y));
    }
    let mut s = app(&strokes, 23);
    // The floor is ten seconds: far under the shortest run either platform has
    // produced (minutes), so it only catches a fixture that stopped grinding at
    // all, and never fails because one machine fights faster.
    assert!(
        run_to_result(&mut s, MAX_FRAMES, true),
        "the long fixture never ended inside the budget"
    );
    let b = s.battle.as_ref().unwrap();
    println!(
        "long fixture: {} units, {} ticks ({:.1}s) · {} {}",
        b.world.units.len(),
        b.world.tick,
        b.duration,
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    assert!(
        b.world.tick >= 60 * 10,
        "the long fixture resolved in {} ticks, too short to stand in for a long round",
        b.world.tick
    );
    assert!(
        b.done && b.winner.is_some(),
        "the long fixture has no result"
    );
    assert!(
        (b.world.tick as f32 / 60.0 - b.duration).abs() < 1.0,
        "the clock drifted off the tick count"
    );
    let report = Report::from_battle(b);
    assert_eq!(report.teams[0].fielded, b.start_counts[0]);
    assert_eq!(report.teams[1].fielded, b.start_counts[1]);
    // And the card prints that real multi-minute clock, so the formatter's long
    // branch is exercised end to end rather than only by a unit test.
    let card = frame(&s);
    assert_eq!(
        drawn(&card, "report-sub"),
        crate::ui::result_text::sub_text(b.band(), b.duration)
    );
}

#[test]
fn a_mutual_wipe_draws_the_draw_copy() {
    let side = Drawing {
        strokes: vec![
            stroke(soldier(), 300.0, 320.0, 360.0),
            stroke(soldier(), 940.0, 980.0, 360.0),
        ],
    };
    // 2026-12-16: team mode, the only mode whose watch resolves a result.
    let mut b = Battle::new_team(&side, &side, 5);
    b.started = true;
    for _ in 0..90 {
        b.tick(1.0 / 60.0);
    }
    assert!(
        !b.done,
        "the fixture ended before the wipe could be induced"
    );
    // The sim's own death path and win watch: every remaining unit dies, and the watch
    // sees both sides at zero for its grace, so the result is a draw rather than a win.
    for i in 0..b.world.units.len() {
        damage::apply(&mut b.world, i, 1.0e9, -1);
    }
    for _ in 0..200 {
        if b.done {
            break;
        }
        b.tick(1.0 / 60.0);
    }
    assert!(b.done && b.winner.is_none(), "no mutual wipe");
    assert_eq!(b.band(), Band::MutualDestruction);

    let mut s = AppState::headless();
    s.screen = crate::types::Screen::Battle;
    s.battle = Some(b);
    s.finish_if_done();
    let (o, report) = (s.outcome.as_ref().unwrap(), s.report.as_ref().unwrap());
    for team in &report.teams {
        assert_eq!(team.survived, 0, "{:?} survived a wipe", team.team);
    }
    assert_eq!(o.winner, None);
    let card = frame(&s);
    assert_eq!(drawn(&card, "result-text"), "It's a draw!");
    assert_eq!(drawn(&card, "report-title"), "It's a draw");
    assert!(
        !card.iter().any(|e| e
            .key
            .as_deref()
            .is_some_and(|k| k.starts_with("report-badge-text-"))),
        "a draw drew a Winner chip"
    );
    assert!(
        drawn(&card, "report-sub").starts_with("Mutual destruction in "),
        "a draw does not name its band"
    );
    // The grace window keeps sampling, so the plotted end is the wipe itself.
    let last = *o.series.last().expect("no samples");
    assert_eq!((last.1, last.2), (0, 0));
    for side in 0..2 {
        assert_eq!(drawn_u32(&card, &format!("report-end-{side}")), 0);
    }
}
