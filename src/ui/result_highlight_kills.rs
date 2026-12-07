//! The kill-derived tiles: Deadliest, First blood, MVP, Multi-kill, Friendly fire, How
//! they fell.
//!
//! Each is one block of `gt()` (`c3e6031.pretty.js:9014-9234`), keeping its order of pushes
//! and its scores. The bundle's killer identity is a unit index plus `killerGen`; the ring
//! carries only the brush, so [`Battle::entries`]' `killer` is that brush and two units of
//! one brush count as one killer here.

use crate::sim::kill_log::CAUSE_BLAST;
use crate::ui::result_highlight_copy as hc;
use crate::ui::result_highlight_text as txt;
use crate::ui::result_highlights::{Battle, Entry, Highlight, HighlightKind, bump, count};

/// Every kill tile, in the bundle's own push order.
pub fn all(b: &Battle, out: &mut Vec<Highlight>) {
    deadliest(b, out);
    first(b, out);
    mvp_and_multi(b, out);
    super::result_highlight_falls::all(b, out);
}

/// `:9024-9047`: the brush that took out the most enemies per unit fielded.
fn deadliest(b: &Battle, out: &mut Vec<Highlight>) {
    let mut per_type: Vec<(u32, u32)> = Vec::new();
    for k in &b.entries {
        let (Some(team), Some(brush)) = (k.killer_team, k.killer) else {
            continue;
        };
        if team == k.victim_team {
            continue;
        }
        bump(&mut per_type, team as u32 * 1000 + brush as u32);
    }
    let mut best: Option<(f32, u32, u32)> = None;
    for (key, n) in &per_type {
        let (team, brush) = (key / 1000, key % 1000);
        let fielded = count(&b.strength[team as usize], brush);
        if *n < 4 || fielded < 2 {
            continue;
        }
        let rate = *n as f32 / fielded as f32;
        if rate >= 1.5 && best.is_none_or(|w| rate > w.0) {
            best = Some((rate, brush, team));
        }
    }
    if let Some((rate, brush, team)) = best {
        out.push(Highlight {
            kind: HighlightKind::Deadliest,
            label: hc::DEADLIEST,
            text: format!(
                "Each {} {} took out {} on average",
                hc::TEAM_WORDS[team as usize],
                txt::brush_lower(brush),
                txt::one_decimal(rate)
            ),
            icon: Some(brush),
            team: Some(team as usize),
            score: 25.0 + (10.0 * rate).min(40.0),
        });
    }
}

/// `:9048-9083`: the earliest valid kill, with the killer's deed or the victim's fall.
fn first(b: &Battle, out: &mut Vec<Highlight>) {
    let Some(k) = b.entries.first() else { return };
    let clock = format!("{} in", txt::clock(k.time));
    let (text, icon, team) = match (k.killer, k.killer_team) {
        (Some(brush), Some(killer_team)) => (
            format!(
                "{} {} {} {}",
                txt::capitalize(&txt::pair(killer_team, brush as u32)),
                hc::killer_verb(k.cause).unwrap_or(hc::TOOK_DOWN),
                txt::pair(k.victim_team, k.victim as u32),
                clock
            ),
            brush,
            killer_team,
        ),
        _ => (
            format!(
                "{} {} first, {}",
                txt::capitalize(&txt::pair(k.victim_team, k.victim as u32)),
                hc::fall_verb(k.cause).unwrap_or(hc::FELL),
                clock
            ),
            k.victim,
            k.victim_team,
        ),
    };
    out.push(Highlight {
        kind: HighlightKind::First,
        label: hc::FIRST_BLOOD,
        text,
        icon: Some(icon as u32),
        team: Some(team),
        score: 12.0,
    });
}

/// `:9002-9023` and `:9084-9133`: the busiest killer and the biggest one-blast streak.
fn mvp_and_multi(b: &Battle, out: &mut Vec<Highlight>) {
    let mut groups: Vec<(u64, u32, u16, usize)> = Vec::new();
    for k in &b.entries {
        let (Some(team), Some(brush)) = (k.killer_team, k.killer) else {
            continue;
        };
        if team == k.victim_team {
            continue;
        }
        match groups.iter_mut().find(|(key, ..)| *key == k.key()) {
            Some((_, n, ..)) => *n += 1,
            None => groups.push((k.key(), 1, brush, team)),
        }
    }
    let mut mvp: Option<(u32, u64, u16, usize)> = None;
    for (key, n, brush, team) in &groups {
        if mvp.is_none_or(|m| *n > m.0) {
            mvp = Some((*n, *key, *brush, *team));
        }
    }
    let blasts: Vec<&Entry> = b
        .entries
        .iter()
        .filter(|k| k.cause == CAUSE_BLAST && k.killer.is_some() && k.killer_team.is_some())
        .collect();
    let mut multi: Option<(u32, u64, u16, usize)> = None;
    for (a, blast) in blasts.iter().enumerate() {
        let mut n = 0;
        for e in &blasts[a..] {
            if e.time - blast.time > 0.2 {
                break;
            }
            if e.key() == blast.key() {
                n += 1;
            }
        }
        if multi.is_none_or(|m| n > m.0) {
            multi = Some((
                n,
                blast.key(),
                blast.killer.unwrap(),
                blast.killer_team.unwrap(),
            ));
        }
    }
    let mvp = mvp.filter(|m| m.0 >= 3);
    let multi = multi.filter(|m| m.0 >= 3);
    let joint = matches!((mvp, multi), (Some(m), Some(x)) if m.1 == x.1);
    if let Some((n, _, brush, team)) = mvp {
        if !(joint && multi.is_some_and(|x| x.0 >= n)) {
            let extra = match (joint, multi) {
                (true, Some(x)) => format!(", {} of them in one blast", x.0),
                _ => String::new(),
            };
            out.push(Highlight {
                kind: HighlightKind::Mvp,
                label: hc::MVP,
                text: format!(
                    "{} took down {n}{extra}",
                    txt::capitalize(&txt::pair(team, brush as u32))
                ),
                icon: Some(brush as u32),
                team: Some(team),
                score: (30.0 + 6.0 * n as f32).max(if joint {
                    40.0 + 8.0 * multi.unwrap().0 as f32
                } else {
                    0.0
                }),
            });
        }
    }
    if let Some((n, _, brush, team)) = multi {
        if !(joint && mvp.is_some_and(|m| n < m.0)) {
            out.push(Highlight {
                kind: HighlightKind::Multi,
                label: hc::MULTI_KILL,
                text: format!(
                    "{} took out {n} in one blast",
                    txt::capitalize(&txt::pair(team, brush as u32))
                ),
                icon: Some(brush as u32),
                team: Some(team),
                score: 40.0 + 8.0 * n as f32,
            });
        }
    }
}
