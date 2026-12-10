//! The kill-derived tiles re-derived from the battle's log, and the mutual wipe.

use super::*;
use crate::sim::battle::Battle;
use crate::sim::damage;
use crate::ui::result_highlight_copy as hc;
use crate::ui::result_highlights::MAX_TILES;

/// Per team, `(brush, fielded)` from the battle's own units, first-seen order.
fn fielded_from(b: &Battle) -> [Vec<(u32, u32)>; 2] {
    let mut out: [Vec<(u32, u32)>; 2] = [Vec::new(), Vec::new()];
    for u in &b.world.units {
        let side = (u.team as usize) % 2;
        let brush = u.def as u32;
        match out[side].iter_mut().find(|(b, _)| *b == brush) {
            Some((_, n)) => *n += 1,
            None => out[side].push((brush, 1)),
        }
    }
    out
}

/// The four checks' labels, in the order the candidates below are built.
const KINDS: [&str; 4] = [
    hc::FIRST_BLOOD,
    hc::DEADLIEST,
    hc::MVP,
    hc::BLOODIEST_MOMENT,
];

fn candidates(b: &Battle, o: &crate::ui::result::Outcome) -> [Option<derive::Tile>; 4] {
    let fielded = fielded_from(b);
    [
        derive::first(&o.kills),
        derive::deadliest(&o.kills, &fielded),
        derive::mvp(&o.kills),
        derive::moment(&o.series, b.world.units.len() as u32),
    ]
}

/// Whether an absent candidate is explained by the cap or the MVP/Deadliest pair rule:
/// the card keeps one of the pair when both name the same unit.
fn explained_absent(slot: usize, drawn: &[(String, String)]) -> bool {
    if drawn.len() == MAX_TILES {
        return true;
    }
    let pair = |label: &str| drawn.iter().any(|(l, _)| l == label);
    match slot {
        1 => pair(hc::MVP),
        2 => pair(hc::DEADLIEST),
        _ => false,
    }
}

/// A packed scrum with a barrel between the sides: its blast is one bloody tick.
fn blast_scrum() -> Vec<(u32, f32, f32, f32)> {
    let mut out = Vec::new();
    for k in 0..3 {
        let y = 240.0 + k as f32 * 80.0;
        out.push((soldier(), 520.0, 640.0, y));
        out.push((soldier(), 642.0, 762.0, y));
    }
    out.push((27, 630.0, 650.0, 360.0));
    out
}

/// A real battle whose kill log gets a guaranteed pair of records: the archers take nine
/// between them (the Deadliest brush) and one soldier takes eight (the busiest unit). The
/// two must name different brushes, or the card keeps only one of the pair. Every death
/// goes through the sim's own damage path, so the log is the sim's, not a fixture.
fn credited_kills(seed: u64) -> AppState {
    let archer = crate::sim::defs::index_of("Archer") as u32;
    let strokes = vec![
        (archer, 300.0, 330.0, 320.0),
        (archer, 300.0, 330.0, 400.0),
        (soldier(), 200.0, 320.0, 260.0),
        (soldier(), 200.0, 320.0, 460.0),
        (soldier(), 900.0, 1120.0, 260.0),
        (soldier(), 900.0, 1120.0, 340.0),
        (soldier(), 900.0, 1120.0, 420.0),
        (soldier(), 900.0, 1120.0, 500.0),
    ];
    let mut s = app(&strokes, seed);
    let b = s.battle.as_mut().expect("no battle");
    b.started = true;
    for _ in 0..30 {
        b.tick(1.0 / 60.0);
    }
    let archers: Vec<usize> = (0..b.world.units.len())
        .filter(|&i| {
            b.world.units[i].alive
                && b.world.units[i].team == 0
                && b.world.units[i].def as u32 == archer
        })
        .collect();
    assert!(
        archers.len() >= 2,
        "the archer stroke spawned {}",
        archers.len()
    );
    let mut foes: Vec<usize> = (0..b.world.units.len())
        .filter(|&i| b.world.units[i].alive && b.world.units[i].team == 1)
        .collect();
    let soldier = (0..b.world.units.len())
        .find(|&i| {
            b.world.units[i].alive
                && b.world.units[i].team == 0
                && b.world.units[i].def as u32 == soldier()
        })
        .expect("no red soldier");
    // Nine credited archer kills over six archers, and eight for one soldier. The brush
    // total is what Deadliest names (archer, 9 over soldier's 8), and the per-unit count is
    // what MVP names (soldier 8 over an archer's 1.5), so the two tiles stay distinct
    // instead of collapsing through the pair rule. Placement changed where these units
    // stand, so any total that ties the two brushes hides one of them.
    for n in 0..9 {
        let victim = foes.pop().expect("not enough foes");
        let shooter = archers[n % archers.len()];
        damage::apply(&mut b.world, victim, 1.0e9, shooter as i32);
    }
    for _ in 0..8 {
        let victim = foes.pop().expect("not enough foes");
        damage::apply(&mut b.world, victim, 1.0e9, soldier as i32);
    }
    run_to_result(&mut s, MAX_FRAMES, true);
    assert!(
        s.screen == crate::types::Screen::Result,
        "the credited fixture produced no result"
    );
    s
}

/// Every fixture, each a real battle that reached its own result.
fn cases() -> Vec<AppState> {
    let mut out: Vec<AppState> = (1..=6).map(|seed| finished(&blast_scrum(), seed)).collect();
    out.push(credited_kills(3));
    out.push(finished(&one_each(), 1));
    out.push(finished(&hold_the_line(), 3));
    out
}

#[test]
fn kill_tiles_are_the_logs_own() {
    let mut seen = [false; 4];
    for s in cases() {
        let seed = s.seed;
        let b = s.battle.as_ref().unwrap();
        let o = s.outcome.as_ref().unwrap();
        let drawn_tiles = card::tiles(&frame(&s));
        let all = crate::ui::result_highlights::highlights_capped(
            s.outcome.as_ref().unwrap(),
            s.report.as_ref().unwrap(),
            10,
        );
        let bt = crate::ui::result_highlights::Battle::new(
            s.outcome.as_ref().unwrap(),
            s.report.as_ref().unwrap(),
        );
        println!(
            "PROBE seed {seed} drawn {:?} scores {:?} cand {:?} strength {:?} entries {:?}",
            drawn_tiles.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(),
            all.iter().map(|h| (h.label, h.score)).collect::<Vec<_>>(),
            candidates(b, o)
                .iter()
                .map(|c| c.as_ref().map(|t| t.label))
                .collect::<Vec<_>>(),
            bt.strength,
            bt.entries
                .iter()
                .map(|e| (e.killer, e.killer_team, e.cause))
                .collect::<Vec<_>>()
        );
        for (slot, cand) in candidates(b, o).into_iter().enumerate() {
            match cand {
                Some(cand) => {
                    let shown = drawn_tiles.iter().find(|(l, _)| l.as_str() == cand.label);
                    match shown {
                        Some((_, text)) => {
                            seen[slot] = true;
                            assert_eq!(
                                text, &cand.text,
                                "seed {seed}: the {} tile disagrees with the kill log",
                                cand.label
                            );
                        }
                        None => assert!(
                            explained_absent(slot, &drawn_tiles),
                            "seed {seed}: {} has a candidate but was not drawn: {drawn_tiles:?}",
                            cand.label
                        ),
                    }
                }
                None => {
                    let label = KINDS[slot];
                    assert!(
                        !drawn_tiles.iter().any(|(l, _)| l.as_str() == label),
                        "seed {seed}: the card drew a {label} tile the log does not support"
                    );
                }
            }
        }
        assert!(
            o.kills.windows(2).all(|w| w[0].kill.time <= w[1].kill.time),
            "the kill ring is not in time order"
        );
    }
    assert!(
        seen.iter().all(|s| *s),
        "a fixture never drew one of {KINDS:?}: {seen:?}"
    );
}
