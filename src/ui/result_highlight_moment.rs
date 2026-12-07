//! Bloodiest moment: the 3-second window that lost the most units.
//!
//! Split from [`super::result_highlight_series`] so each file stays small. One block of
//! `gt()` (`c3e6031.pretty.js:9235-9263`), read off the alive series alone.

use crate::ui::result_highlight_copy as hc;
use crate::ui::result_highlight_text as txt;
use crate::ui::result_highlights::{Battle, Highlight, HighlightKind, mode};

/// Push the tile when some window lost at least four units and a fifth of the field.
pub fn moment(b: &Battle, out: &mut Vec<Highlight>) {
    let s = b.series;
    let mut best: Option<(i64, f32)> = None;
    let mut a = 0;
    for end in 0..s.len() {
        while s[end].0 - s[a].0 > 3.0 {
            a += 1;
        }
        let fell = (s[a].1 + s[a].2) as i64 - (s[end].1 + s[end].2) as i64;
        if best.is_none_or(|c| fell > c.0) {
            best = Some((fell, s[a].0));
        }
    }
    let Some((fell, at)) = best else { return };
    let fielded = b.total[0] + b.total[1];
    if fell < 4 || (fell as f32) < 0.2 * fielded as f32 {
        return;
    }
    let icon = mode(
        b.entries
            .iter()
            .filter(|k| k.time >= at && k.time <= at + 3.5)
            .map(|k| k.victim as u32),
    );
    out.push(Highlight {
        kind: HighlightKind::Moment,
        label: hc::BLOODIEST_MOMENT,
        text: format!("{fell} fell in 3 seconds, {} in", txt::clock(at)),
        icon,
        team: None,
        score: (20.0 + 4.0 * fell as f32).min(60.0),
    });
}
