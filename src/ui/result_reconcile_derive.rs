//! Independent re-derivation of the kill-derived tiles.
//!
//! This is a second implementation of the bundle's rules (`c3e6031.pretty.js:8993-9263`),
//! written from the extracted source rather than from `result_highlight_kills.rs`, so a
//! wrong count, wrong pick or wrong rounding in the card shows up as a disagreement. Only
//! the closed vocabulary and the brush names are shared; every count, key and comparison
//! is recomputed here.

#[path = "result_reconcile_derive_mvp.rs"]
mod mvp_rules;
pub use mvp_rules::mvp;

use crate::sim::kill_log::{KillRecord, NO_BRUSH, NO_TEAM};
use crate::ui::result_highlight_copy as hc;

/// One tile the rules say must be on the card: its label and its sentence.
pub struct Tile {
    pub label: &'static str,
    pub text: String,
}

/// The bundle's `it(faction) >= 0`: a faction this app has a team for.
pub fn valid(k: &KillRecord) -> bool {
    (k.kill.victim_team as usize) < 2
}

/// A kill with a killer on a known team, friend or foe (`it(killerFaction) >= 0`).
pub fn known_team(k: &KillRecord) -> Option<usize> {
    let team = k.kill.attacker_team;
    if k.kill.attacker == NO_BRUSH || team == NO_TEAM {
        return None;
    }
    let team = team as usize;
    (team < 2).then_some(team)
}

/// A hostile kill's `(brush, team)`: a known killer on a known team, not its own.
pub fn hostile(k: &KillRecord) -> Option<(u16, usize)> {
    let team = known_team(k)?;
    if team == k.kill.victim_team as usize {
        return None;
    }
    Some((k.kill.attacker, team))
}

/// `l(t) = 4096 * killer + (killerGen % 4096)` (`:9001`): one unit's own key.
pub fn key(k: &KillRecord) -> u64 {
    4096 * u64::from(k.kill.attacker) + u64::from(k.killer_gen % 4096)
}

/// `at(t)`: the brush's display name, lowercased (`:8938`).
fn lower(brush: u16) -> String {
    crate::ui::result_state::brush_name(u32::from(brush)).to_lowercase()
}

/// `st(team, brush)`: the bundle's `"a red soldier"` (`:8941`).
fn pair(team: usize, brush: u16) -> String {
    format!("a {} {}", hc::TEAM_WORDS[team], lower(brush))
}

/// `ot(s)`: the first character uppercased (`:8944`).
fn capitalise(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// `ct(s)`: `"12s"` under a minute, `"2:05"` over it (`:8947`).
fn clock(seconds: f32) -> String {
    if seconds < 60.0 {
        return format!("{}s", seconds.round());
    }
    let minutes = (seconds / 60.0).floor();
    let rest = (seconds % 60.0).round();
    format!("{}:{:02}", minutes as i64, rest as i64)
}

/// `lt(t)`: at most one decimal, trailing zero dropped (`:8953`).
fn one_decimal(value: f32) -> String {
    format!("{}", (value * 10.0).round() / 10.0)
}

/// `:9048-9083`: the earliest kill, from its killer's side or the victim's fall.
pub fn first(kills: &[KillRecord]) -> Option<Tile> {
    let k = kills.iter().find(|k| valid(k))?;
    let at = format!("{} in", clock(k.kill.time));
    let text = match hostile(k) {
        Some((brush, killer_team)) => format!(
            "{} {} {} {}",
            capitalise(&pair(killer_team, brush)),
            hc::killer_verb(k.kill.cause).unwrap_or(hc::TOOK_DOWN),
            pair(k.kill.victim_team as usize, k.kill.victim),
            at
        ),
        None => format!(
            "{} {} first, {}",
            capitalise(&pair(k.kill.victim_team as usize, k.kill.victim)),
            hc::fall_verb(k.kill.cause).unwrap_or(hc::FELL),
            at
        ),
    };
    Some(Tile {
        label: hc::FIRST_BLOOD,
        text,
    })
}

/// `:9024-9047`: the brush that took out the most enemies per unit fielded. `fielded` is
/// per team a `(brush, count)` map, first-seen order, recomputed from the battle's world.
pub fn deadliest(kills: &[KillRecord], fielded: &[Vec<(u32, u32)>; 2]) -> Option<Tile> {
    let mut per_brush: Vec<((usize, u16), u32)> = Vec::new();
    for k in kills.iter().filter(|k| valid(k)) {
        let Some((brush, team)) = hostile(k) else {
            continue;
        };
        match per_brush
            .iter_mut()
            .find(|((t, b), _)| *t == team && *b == brush)
        {
            Some((_, n)) => *n += 1,
            None => per_brush.push(((team, brush), 1)),
        }
    }
    let mut best: Option<((usize, u16), f32)> = None;
    for ((team, brush), n) in per_brush {
        let start = fielded[team]
            .iter()
            .find(|(b, _)| *b == u32::from(brush))
            .map(|(_, n)| *n)
            .unwrap_or(0);
        if n < 4 || start < 2 {
            continue;
        }
        let rate = n as f32 / start as f32;
        if rate >= 1.5 && best.is_none_or(|(_, r)| rate > r) {
            best = Some(((team, brush), rate));
        }
    }
    let ((team, brush), rate) = best?;
    Some(Tile {
        label: hc::DEADLIEST,
        text: format!(
            "Each {} {} took out {} on average",
            hc::TEAM_WORDS[team],
            lower(brush),
            one_decimal(rate)
        ),
    })
}

/// `:9235-9263`: the three-second window that lost the most units, when it lost at least
/// four and a fifth of the field.
pub fn moment(series: &[(f32, u32, u32)], total: u32) -> Option<Tile> {
    let mut best: Option<(i64, f32)> = None;
    let mut a = 0;
    for end in 0..series.len() {
        while series[end].0 - series[a].0 > 3.0 {
            a += 1;
        }
        let fell = (series[a].1 + series[a].2) as i64 - (series[end].1 + series[end].2) as i64;
        if best.is_none_or(|b| fell > b.0) {
            best = Some((fell, series[a].0));
        }
    }
    let (fell, at) = best?;
    if fell < 4 || (fell as f32) < 0.2 * total as f32 {
        return None;
    }
    Some(Tile {
        label: hc::BLOODIEST_MOMENT,
        text: format!("{fell} fell in 3 seconds, {} in", clock(at)),
    })
}
