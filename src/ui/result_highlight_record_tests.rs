//! The tiles from records the sim actually wrote: mass, spawn id, and real causes.
//!
//! Each fixture builds a [`World`], turns the ring on, and lets the sim's own death
//! path record the entries; nothing here hand-writes a [`KillRecord`].

use super::*;
use crate::sim::battle::Band;
use crate::sim::kill_log::{CAUSE_BLAST, CAUSE_EATEN, CAUSE_FIRE, CAUSE_PLAGUE};
use crate::sim::world::{World, mk_unit};
use crate::sim::{damage, defs, records};
use crate::types::Vec2;

/// An outcome carrying whatever the world's ring wrote.
fn outcome_from(w: &World, winner: Option<TeamId>) -> Outcome {
    Outcome {
        winner,
        series: Vec::new(),
        duration: w.time,
        band: if winner.is_some() {
            Band::Victory
        } else {
            Band::MutualDestruction
        },
        kills: w.records.kills.iter_records().copied().collect(),
    }
}

fn at(x: f32) -> Vec2 {
    Vec2 { x, y: 10.0 }
}

/// A real archer blow on a giant: mass 12 against 1 clears the ratio of 6.
#[test]
fn a_recorded_archer_kill_builds_giant_slayer() {
    let mut w = World::new(100.0, 100.0, 1);
    let (archer, giant) = (defs::index_of("Archer"), defs::index_of("Giant"));
    w.units.push(mk_unit(0, 0, archer, at(10.0)));
    w.units.push(mk_unit(1, 1, giant, at(20.0)));
    w.records.kills.enabled = true;
    w.time = 2.0;
    damage::apply(&mut w, 1, 1e6, 0);
    let report = Report::from_counts(vec![(archer as u32, 1, 1)], vec![(giant as u32, 1, 0)]);
    let got = highlights(&outcome_from(&w, Some(TeamId::Red)), &report);
    let tile = got
        .iter()
        .find(|h| h.kind == HighlightKind::Giant)
        .unwrap_or_else(|| panic!("no giant slayer: {got:#?}"));
    assert_eq!(tile.text, "A red archer brought down a blue giant");
    assert_eq!(tile.icon, Some(archer as u32));
}

/// Three blast deaths by one shooter inside 0.2 s: the multi-kill tile.
#[test]
fn a_blast_multi_kill_fixture_produces_its_tile() {
    let mut w = World::new(200.0, 200.0, 1);
    let (soldier, archer) = (defs::index_of("Soldier"), defs::index_of("Archer"));
    w.units.push(mk_unit(0, 0, soldier, at(10.0)));
    for i in 0..3 {
        w.units.push(mk_unit(1 + i, 1, archer, at(20.0 + i as f32)));
    }
    w.records.kills.enabled = true;
    for i in 0..3 {
        w.time = 1.0 + i as f32 * 0.05;
        damage::apply_cause(&mut w, 1 + i as usize, 1e6, 0, CAUSE_BLAST);
    }
    let report = Report::from_counts(vec![(soldier as u32, 1, 1)], vec![(archer as u32, 3, 0)]);
    let got = highlights(&outcome_from(&w, Some(TeamId::Red)), &report);
    let tile = got
        .iter()
        .find(|h| h.kind == HighlightKind::Multi)
        .unwrap_or_else(|| panic!("no multi-kill: {got:#?}"));
    assert_eq!(tile.text, "A red soldier took out 3 in one blast");
}

/// Real causes in the ring feed the cause table: two burned, two died of plague.
#[test]
fn the_cause_table_draws_real_causes() {
    let mut w = World::new(200.0, 200.0, 1);
    let archer = defs::index_of("Archer");
    for i in 0..5 {
        w.units.push(mk_unit(i, 1, archer, at(10.0 + i as f32)));
    }
    w.records.kills.enabled = true;
    let causes = [
        CAUSE_FIRE,
        CAUSE_FIRE,
        CAUSE_PLAGUE,
        CAUSE_PLAGUE,
        CAUSE_EATEN,
    ];
    for (victim, cause) in causes.into_iter().enumerate() {
        records::record_death(&mut w, victim, cause, -1);
    }
    let report = Report::from_counts(vec![(0, 5, 4)], vec![(archer as u32, 5, 0)]);
    let got = highlights(&outcome_from(&w, Some(TeamId::Red)), &report);
    let tile = got
        .iter()
        .find(|h| h.kind == HighlightKind::Causes)
        .unwrap_or_else(|| panic!("no cause tile: {got:#?}"));
    assert_eq!(tile.text, "2 burned, 2 died of plague");
    assert_eq!(tile.team, None);
}
