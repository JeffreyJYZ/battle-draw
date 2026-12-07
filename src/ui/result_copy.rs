//! Every string the result screen draws, and nothing else.
//!
//! The set is closed: each constant quotes the bundle line it comes from, and the tests
//! assert that what the view draws is a subset of it. Anything invented here shows up as a
//! failed test rather than in the UI.

/// `_={left:"Red team wins!",right:"Blue team wins!",draw:"It's a draw!"}` and
/// `resultText: _[this.result] ?? ""` (`1ba73cf.js`, module 2201).
pub const BANNER_LEFT: &str = "Red team wins!";
pub const BANNER_RIGHT: &str = "Blue team wins!";
pub const BANNER_DRAW: &str = "It's a draw!";
/// The no-result case: the banner element is hidden, so it draws nothing.
pub const BANNER_NONE: &str = "";

/// The report card's title (`1ba73cf.js` module 2201):
/// `t.winner>=0 ? teamNames[t.winner]+" wins" : "draw"===result ? "It's a draw" : "Battle report"`.
pub const REPORT_LEFT: &str = "Red team wins";
pub const REPORT_RIGHT: &str = "Blue team wins";
pub const REPORT_DRAW: &str = "It's a draw";
pub const REPORT_NONE: &str = "Battle report";

/// `const $ = ["Red team", "Blue team"]` (`c3e6031.pretty.js:8931`).
pub const TEAM_NAMES: [&str; 2] = ["Red team", "Blue team"];

/// `<span class="report-badge">Winner</span>` (`1ba73cf.js` module 2201).
pub const WINNER_BADGE: &str = "Winner";

/// `<span class="report-section-title">Units standing</span>` and the plot's own
/// `aria-label="Units standing on each team over the battle"` (`1ba73cf.js` module 2201).
pub const UNITS_STANDING: &str = "Units standing";
pub const CHART_ARIA: &str = "Units standing on each team over the battle";

/// The summary row `Pt()` appends: `name: "Total"` (`c3e6031.pretty.js:10062`), and the
/// `→` its counts are joined by (`1ba73cf.js`, `<span class="report-unit-counts">`).
pub const TOTAL: &str = "Total";
pub const ARROW: &str = "\u{2192}";

/// `.report-close`'s `aria-label="Close"` and `title="Close (Esc)"` (`1ba73cf.js`).
pub const CLOSE: &str = "Close";
pub const CLOSE_TITLE: &str = "Close (Esc)";

/// `#again` and its `title="New battle (Enter)"` (`1ba73cf.js`).
pub const NEW_BATTLE: &str = "New battle";
pub const NEW_BATTLE_TITLE: &str = "New battle (Enter)";

/// `#stats-button` and its `title="The battle's stats"` (`1ba73cf.js`). The report card is
/// always open here, so the button itself is not drawn; the string is kept with its source
/// so an open/close toggle can be wired without inventing copy.
pub const STATS: &str = "Stats";
pub const STATS_TITLE: &str = "The battle's stats";

/// `jt()`'s outcome bands (`c3e6031.pretty.js:9939-9947`), in `Band` order.
pub const BANDS: [&str; 5] = [
    "Decisive victory",
    "Pyrrhic victory",
    "Victory",
    "Ongoing",
    "Mutual destruction",
];

/// `Tt(s)` (`c3e6031.pretty.js:9949-9963`): `"3 seconds"`, `"1 minute"`,
/// `"2 minutes 5 seconds"`.
pub fn in_words(seconds: f32) -> String {
    let t = seconds.round().max(1.0) as u32;
    let minutes = t / 60;
    let secs = t % 60;
    let unit = |n: u32, name: &str| format!("{n} {name}{}", if n == 1 { "" } else { "s" });
    if minutes == 0 {
        unit(secs, "second")
    } else if secs == 0 {
        unit(minutes, "minute")
    } else {
        format!("{} {}", unit(minutes, "minute"), unit(secs, "second"))
    }
}

/// The whole closed set of strings: every constant above. The screen tests assert that what
/// the view draws is a subset of this, so invented copy fails a test rather than shipping.
pub fn all() -> Vec<&'static str> {
    let mut out = vec![
        BANNER_LEFT,
        BANNER_RIGHT,
        BANNER_DRAW,
        BANNER_NONE,
        REPORT_LEFT,
        REPORT_RIGHT,
        REPORT_DRAW,
        REPORT_NONE,
        TEAM_NAMES[0],
        TEAM_NAMES[1],
        WINNER_BADGE,
        UNITS_STANDING,
        CHART_ARIA,
        TOTAL,
        ARROW,
        CLOSE,
        CLOSE_TITLE,
        NEW_BATTLE,
        NEW_BATTLE_TITLE,
        STATS,
        STATS_TITLE,
    ];
    out.extend(BANDS);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_is_exactly_the_bundles() {
        let mut got = all();
        got.sort_unstable();
        let mut want = vec![
            "",
            "Battle report",
            "Blue team wins",
            "Blue team wins!",
            "Close",
            "Close (Esc)",
            "Decisive victory",
            "It's a draw",
            "It's a draw!",
            "Mutual destruction",
            "New battle",
            "New battle (Enter)",
            "Ongoing",
            "Pyrrhic victory",
            "Red team",
            "Red team wins",
            "Red team wins!",
            "Stats",
            "The battle's stats",
            "Total",
            "Units standing",
            "Units standing on each team over the battle",
            "Victory",
            "Winner",
            "\u{2192}",
            "Blue team",
        ];
        want.sort_unstable();
        assert_eq!(got, want, "the copy set drifted from the bundle");
    }

    #[test]
    fn in_words_pluralises_like_the_bundle() {
        assert_eq!(in_words(0.0), "1 second", "Tt clamps to one second");
        assert_eq!(in_words(1.0), "1 second");
        assert_eq!(in_words(59.4), "59 seconds");
        assert_eq!(in_words(60.0), "1 minute");
        assert_eq!(in_words(61.0), "1 minute 1 second");
        assert_eq!(in_words(125.0), "2 minutes 5 seconds");
        assert_eq!(in_words(120.0), "2 minutes");
    }
}
