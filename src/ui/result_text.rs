//! The result screen's computed copy: which string each case prints.
//!
//! Split from [`super::result_state`] so each file stays small. Every literal here is
//! [`crate::ui::result_copy`]'s, and the composed forms are the reference's own:
//! `jt()` for a band (`c3e6031.pretty.js:9938-9947`) and `summary.outcome + " in " + inWords`
//! (`1ba73cf.js`, module 2201).

use crate::ui::result_copy as copy;
use crate::ui::result_state::TeamId;

/// The banner's copy for this outcome: `resultText: _[this.result] ?? ""` (`1ba73cf.js`).
pub fn banner_text(winner: Option<TeamId>) -> &'static str {
    match winner {
        Some(t) => t.banner(),
        None => copy::BANNER_DRAW,
    }
}

/// The card's title: `teamNames[winner]+" wins"`, `"It's a draw"`, or `"Battle report"`.
pub fn title_text(winner: Option<TeamId>) -> &'static str {
    match winner {
        Some(t) => t.report_title(),
        None => copy::REPORT_DRAW,
    }
}

/// The outcome band's copy, `jt()` (`c3e6031.pretty.js:9938-9947`). An unfinished round has
/// no caption in the reference either, so it prints nothing rather than inventing one.
pub fn band_text(band: crate::sim::battle::Band) -> &'static str {
    use crate::sim::battle::Band;
    match band {
        Band::Decisive => "Decisive victory",
        Band::Pyrrhic => "Pyrrhic victory",
        Band::Victory => "Victory",
        Band::MutualDestruction => "Mutual destruction",
        Band::Ongoing => "",
    }
}

/// The sub line under the card's title: `summary.outcome + " in " + inWords(duration)`.
pub fn sub_text(band: crate::sim::battle::Band, duration: f32) -> String {
    let band = band_text(band);
    if band.is_empty() {
        return copy::in_words(duration);
    }
    format!("{band} in {}", copy::in_words(duration))
}
