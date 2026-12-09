//! The MVP rule, re-derived: the busiest unit, with its own one-blast streak.
//!
//! One block of `gt()` (`c3e6031.pretty.js:9002-9023`, `:9084-9133`). The bundle drops the
//! tile when the same unit's blast streak is at least as large, and only then adds the
//! `, N of them in one blast` clause.

use super::{Tile, capitalise, hostile, key, known_team, pair, valid};
use crate::sim::kill_log::{CAUSE_BLAST, KillRecord};
use crate::ui::result_highlight_copy as hc;

pub fn mvp(kills: &[KillRecord]) -> Option<Tile> {
    let mut groups: Vec<(u64, u32, u16, usize)> = Vec::new();
    for k in kills.iter().filter(|k| valid(k)) {
        let Some((brush, team)) = hostile(k) else {
            continue;
        };
        match groups.iter_mut().find(|(g, ..)| *g == key(k)) {
            Some((_, n, ..)) => *n += 1,
            None => groups.push((key(k), 1, brush, team)),
        }
    }
    let mut top: Option<(u32, u64, u16, usize)> = None;
    for (g, n, brush, team) in &groups {
        if top.is_none_or(|t| *n > t.0) {
            top = Some((*n, *g, *brush, *team));
        }
    }
    let blasts: Vec<&KillRecord> = kills
        .iter()
        .filter(|k| valid(k) && k.kill.cause == CAUSE_BLAST && known_team(k).is_some())
        .collect();
    let mut streak: Option<(u32, u64)> = None;
    for a in 0..blasts.len() {
        let mut n = 0;
        for b in &blasts[a..] {
            if b.kill.time - blasts[a].kill.time > 0.2 {
                break;
            }
            if key(b) == key(blasts[a]) {
                n += 1;
            }
        }
        if streak.is_none_or(|s| n > s.0) {
            streak = Some((n, key(blasts[a])));
        }
    }
    let (n, one, brush, team) = top.filter(|t| t.0 >= 3)?;
    let blast = streak.filter(|s| s.0 >= 3);
    let joint = blast.is_some_and(|s| s.1 == one);
    if joint && blast.is_some_and(|s| s.0 >= n) {
        return None;
    }
    let extra = match (joint, blast) {
        (true, Some(s)) => format!(", {} of them in one blast", s.0),
        _ => String::new(),
    };
    Some(Tile {
        label: hc::MVP,
        text: format!("{} took down {n}{extra}", capitalise(&pair(team, brush))),
    })
}
