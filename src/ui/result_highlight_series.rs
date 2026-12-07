//! The series-derived tiles: Bloodiest moment, and the winner block (Underdog, Comeback,
//! Close call, Flawless, Rout, Last stand) or the draw's Wipeout.
//!
//! Ported from `gt()`'s `samples` block (`c3e6031.pretty.js:9235-9381`). The bundle's
//! `samples` is a flat `[t, left, right, ...]` array; ours is the same triples in
//! [`Battle::series`], so `H = samples.length / 3` is `series.len()`.

use crate::ui::result_copy as copy;
use crate::ui::result_highlight_copy as hc;
use crate::ui::result_highlight_text as txt;
use crate::ui::result_highlights::{Battle, Highlight, HighlightKind, strongest};

/// The reference's `nt` (`:8934`): the ratio under which a win is an upset.
pub const UPSET: f32 = 0.67;

/// The tiles this module owns, in the bundle's push order.
pub fn all(b: &Battle, out: &mut Vec<Highlight>) {
    super::result_highlight_moment::moment(b, out);
    match b.winner {
        Some(w) => winner(b, w, out),
        None if b.draw => wipeout(b, out),
        None => {}
    }
}

/// `:9264-9346`: the winner's comeback, close call, rout and last stand.
fn winner(b: &Battle, w: usize, out: &mut Vec<Highlight>) {
    let r = 1 - w;
    let s = b.series;
    let last = |team: usize| s.last().map(|x| b.alive(*x, team)).unwrap_or(0);
    let final_ratio = if !s.is_empty() && last(r) > 0 && last(w) > 0 {
        last(w) as f32 / last(r) as f32
    } else {
        1.0
    };
    let mut low: Option<(f32, f32, u32, u32)> = None;
    for x in s {
        let (mine, theirs) = (b.alive(*x, w), b.alive(*x, r));
        if mine == 0 || theirs == 0 {
            continue;
        }
        let ratio = mine as f32 / theirs as f32;
        if low.is_none_or(|l| ratio < l.0) {
            low = Some((ratio, x.0, mine, theirs));
        }
    }
    let icon = strongest(&b.strength, w);
    if final_ratio <= UPSET {
        let n = last(r) as f32 / last(w) as f32;
        let lead = if n >= 1.95 {
            format!("{} to 1", n.round())
        } else {
            format!("{} to {}", last(r), last(w))
        };
        out.push(Highlight {
            kind: HighlightKind::Underdog,
            label: hc::UNDERDOG,
            text: format!(
                "{} won despite being outnumbered {lead}",
                copy::TEAM_NAMES[w]
            ),
            icon,
            team: Some(w),
            score: 50.0 + 40.0 * (1.0 - final_ratio),
        });
    } else if let Some((ratio, at, mine, theirs)) = low.filter(|l| l.0 <= UPSET) {
        let n = theirs as f32 / mine as f32;
        let behind = if n >= 1.95 {
            format!("outnumbered {} to 1", n.round())
        } else {
            format!("down {mine} to {theirs}")
        };
        out.push(Highlight {
            kind: HighlightKind::Comeback,
            label: hc::COMEBACK,
            text: format!(
                "{} was {behind} at {}, and still won",
                copy::TEAM_NAMES[w],
                txt::clock(at)
            ),
            icon,
            team: Some(w),
            score: 55.0 + 40.0 * (1.0 - ratio),
        });
    }
    let left = b.total[w].saturating_sub(b.lost[w]);
    if b.total[w] >= 3 && (left <= 2 || left as f32 / b.total[w] as f32 <= 0.1) {
        out.push(Highlight {
            kind: HighlightKind::Close,
            label: hc::CLOSE_CALL,
            text: format!("{} won with just {left} left standing", copy::TEAM_NAMES[w]),
            icon,
            team: Some(w),
            score: 40.0 + 20.0 * (1.0 - left as f32 / b.total[w] as f32),
        });
    } else if b.total[r] >= 5 && b.lost[w] == 0 {
        out.push(Highlight {
            kind: HighlightKind::Flawless,
            label: hc::FLAWLESS,
            text: format!("{} won without losing a single unit", copy::TEAM_NAMES[w]),
            icon,
            team: Some(w),
            score: 60.0,
        });
    } else if b.total[r] >= 5 && b.lost[w] as f32 <= 0.1 * b.total[w] as f32 {
        out.push(Highlight {
            kind: HighlightKind::Rout,
            label: hc::ROUT,
            text: format!(
                "{} lost just {} of {}",
                copy::TEAM_NAMES[w],
                b.lost[w],
                b.total[w]
            ),
            icon,
            team: Some(w),
            score: 40.0,
        });
    }
    stand(b, r, out);
}

/// `:9347-9371`: the loser's last unit, alone for the seconds from one left to none.
fn stand(b: &Battle, r: usize, out: &mut Vec<Highlight>) {
    let s = b.series;
    let mut alone_since: Option<f32> = None;
    let mut held = 0.0;
    for i in 1..s.len() {
        let (prev, cur) = (b.alive(s[i - 1], r), b.alive(s[i], r));
        if cur == 1 && prev > 1 {
            alone_since = Some(s[i].0);
        } else if cur > 1 {
            alone_since = None;
        } else if cur == 0 && prev == 1 {
            if let Some(d) = alone_since {
                held = s[i].0 - d;
            }
        }
    }
    if held < 5.0 {
        return;
    }
    let Some(k) = b.entries.iter().rev().find(|k| k.victim_team == r) else {
        return;
    };
    out.push(Highlight {
        kind: HighlightKind::Stand,
        label: hc::LAST_STAND,
        text: format!(
            "The last {} {} held out alone for {}s",
            hc::TEAM_WORDS[r],
            txt::brush_lower(k.victim as u32),
            held.round()
        ),
        icon: Some(k.victim as u32),
        team: Some(r),
        score: (25.0 + 2.0 * held).min(65.0),
    });
}

/// `:9372-9381`: a draw with no winner.
fn wipeout(b: &Battle, out: &mut Vec<Highlight>) {
    out.push(Highlight {
        kind: HighlightKind::Wipeout,
        label: hc::WIPEOUT,
        text: hc::WIPEOUT_TEXT.to_string(),
        icon: strongest(&b.strength, 0),
        team: None,
        score: 50.0,
    });
}
