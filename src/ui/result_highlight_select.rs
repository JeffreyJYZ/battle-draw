//! The tile cap: score order, then the bundle's duplicate rule.
//!
//! Split from [`super::result_highlights`] so each file stays small. This is `gt()`'s
//! last block (`c3e6031.pretty.js:9383-9398`): sort by score, walk, skip a duplicate,
//! stop at the cap.

use crate::ui::result_highlights::{Highlight, HighlightKind};

/// Sort by score, then keep the first `max` after the bundle's duplicate rule: one tile
/// per kind, and of MVP / Multi-kill / Deadliest only one when exactly one of the pair is
/// Deadliest and both share a team and an icon.
pub fn select(mut tiles: Vec<Highlight>, max: usize) -> Vec<Highlight> {
    tiles.sort_by(|a, b| b.score.total_cmp(&a.score));
    let trio = |h: &Highlight| {
        matches!(
            h.kind,
            HighlightKind::Mvp | HighlightKind::Multi | HighlightKind::Deadliest
        )
    };
    let mut out: Vec<Highlight> = Vec::new();
    for tile in tiles {
        if out.len() >= max {
            break;
        }
        let duplicate = out.iter().any(|kept| {
            kept.kind == tile.kind
                || (trio(kept)
                    && trio(&tile)
                    && (kept.kind == HighlightKind::Deadliest)
                        != (tile.kind == HighlightKind::Deadliest)
                    && kept.team == tile.team
                    && kept.icon == tile.icon)
        });
        if !duplicate {
            out.push(tile);
        }
    }
    out
}
