//! The victim-side tiles: Friendly fire and How they fell.
//!
//! Both blocks of `gt()` at `c3e6031.pretty.js:9134-9234`, split out of
//! [`super::result_highlight_kills`] so each file stays small. They read the same
//! [`Battle`] entries and keep the bundle's push order.

use crate::ui::result_highlight_copy as hc;
use crate::ui::result_highlight_text as txt;
use crate::ui::result_highlights::{Battle, Entry, Highlight, HighlightKind, bump, mode};

/// Both tiles, in the bundle's order.
pub fn all(b: &Battle, out: &mut Vec<Highlight>) {
    friendly(b, out);
    giant(b, out);
    causes(b, out);
}

/// `:9134-9169`: kills of a team's own by a team's own.
fn friendly(b: &Battle, out: &mut Vec<Highlight>) {
    let own: Vec<&Entry> = b
        .entries
        .iter()
        .filter(|k| {
            k.killer.is_some() && k.killer_team.is_some() && k.killer_team == Some(k.victim_team)
        })
        .collect();
    if own.is_empty() {
        return;
    }
    let brush = mode(own.iter().map(|k| k.killer.unwrap() as u32)).unwrap();
    let team = own
        .iter()
        .find(|k| k.killer == Some(brush as u16))
        .and_then(|k| k.killer_team)
        .unwrap();
    let n = own
        .iter()
        .filter(|k| k.killer == Some(brush as u16) && k.killer_team == Some(team))
        .count() as u32;
    let text = if n == 1 {
        format!(
            "{} took out one of its own",
            txt::capitalize(&txt::pair(team, brush))
        )
    } else {
        format!(
            "{} {} took out {n} of their own",
            txt::capitalize(hc::TEAM_WORDS[team]),
            txt::plural(&txt::brush_lower(brush))
        )
    };
    out.push(Highlight {
        kind: HighlightKind::Friendly,
        label: hc::FRIENDLY_FIRE,
        text,
        icon: Some(brush),
        team: Some(team),
        score: if n >= 2 { 45.0 + 8.0 * n as f32 } else { 22.0 },
    });
}

/// `:9170-9196`: the heaviest victim taken by a much lighter killer, a ratio of 6 or more.
///
/// The record carries the victim's mass; the killer's is the definition's
/// (`motion_for(def).mass`), the same table the sim reads. The ant hill is skipped,
/// as the bundle skips `Y.e.AntHill` (`:9177`).
fn giant(b: &Battle, out: &mut Vec<Highlight>) {
    let hill = crate::sim::defs::index_of(crate::sim::defs_table::HILL) as u16;
    let mut best: Option<(f32, &Entry)> = None;
    for k in &b.entries {
        let (Some(team), Some(killer)) = (k.killer_team, k.killer) else {
            continue;
        };
        if team == k.victim_team || k.victim == hill {
            continue;
        }
        let mass = crate::sim::motion::motion_for(killer as usize).mass;
        let ratio = k.victim_mass / mass.max(0.001);
        if ratio >= 6.0 && best.is_none_or(|r| ratio > r.0) {
            best = Some((ratio, k));
        }
    }
    if let Some((ratio, k)) = best {
        let (killer, team) = (k.killer.unwrap(), k.killer_team.unwrap());
        out.push(Highlight {
            kind: HighlightKind::Giant,
            label: hc::GIANT_SLAYER,
            text: format!(
                "{} brought down {}",
                txt::capitalize(&txt::pair(team, killer as u32)),
                txt::pair(k.victim_team, k.victim as u32)
            ),
            icon: Some(killer as u32),
            team: Some(team),
            score: 30.0 + 6.0 * ratio.log2(),
        });
    }
}

/// `:9197-9234`: the top three causes, counted only when they explain a quarter of the kills.
fn causes(b: &Battle, out: &mut Vec<Highlight>) {
    let mut by_cause: Vec<(u32, u32)> = Vec::new();
    for k in &b.entries {
        if hc::cause_word(k.cause).is_some() {
            bump(&mut by_cause, k.cause as u32);
        }
    }
    let mut top: Vec<(u32, u32)> = by_cause.into_iter().filter(|(_, n)| *n >= 2).collect();
    top.sort_by_key(|a| std::cmp::Reverse(a.1));
    top.truncate(3);
    let sum: u32 = top.iter().map(|(_, n)| *n).sum();
    let total = b.entries.len() as u32;
    if total == 0 || sum < 3 || sum as f32 / (total as f32) < 0.25 {
        return;
    }
    let icon = mode(
        b.entries
            .iter()
            .filter(|k| hc::cause_word(k.cause).is_some())
            .map(|k| k.victim as u32),
    )
    .unwrap_or(0);
    let text = txt::capitalize(
        &top.iter()
            .map(|(cause, n)| format!("{n} {}", hc::cause_word(*cause as u8).unwrap()))
            .collect::<Vec<_>>()
            .join(", "),
    );
    out.push(Highlight {
        kind: HighlightKind::Causes,
        label: hc::HOW_THEY_FELL,
        text,
        icon: Some(icon),
        team: None,
        score: 25.0 + (sum as f32 / total as f32) * 50.0,
    });
}
