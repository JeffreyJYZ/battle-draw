//! The highlight tiles' words, each the bundle's own.
//!
//! `gt()` builds the tiles at `c3e6031.pretty.js:9036-9398`: the labels, the team words
//! `et = ["red", "blue"]` (`:8933`), and the three cause tables `ft`/`pt`/`mt`
//! (`:8972-8992`). The sentence glue lives in [`super::result_highlight_text`]; this file
//! is only the closed vocabulary, so an invented word fails a test rather than shipping.

use crate::sim::kill_log::{
    CAUSE_BLAST, CAUSE_EATEN, CAUSE_FIRE, CAUSE_PLAGUE, CAUSE_THROWN, CAUSE_TURNED,
};

pub const DEADLIEST: &str = "Deadliest";
pub const FIRST_BLOOD: &str = "First blood";
pub const MVP: &str = "MVP";
pub const MULTI_KILL: &str = "Multi-kill";
pub const FRIENDLY_FIRE: &str = "Friendly fire";
pub const GIANT_SLAYER: &str = "Giant slayer";
pub const HOW_THEY_FELL: &str = "How they fell";
pub const BLOODIEST_MOMENT: &str = "Bloodiest moment";
pub const UNDERDOG: &str = "Underdog";
pub const COMEBACK: &str = "Comeback";
pub const CLOSE_CALL: &str = "Close call";
pub const FLAWLESS: &str = "Flawless";
pub const ROUT: &str = "Rout";
pub const LAST_STAND: &str = "Last stand";
pub const WIPEOUT: &str = "Wipeout";
/// The draw tile's whole sentence (`:9377`).
pub const WIPEOUT_TEXT: &str = "The two teams wiped each other out";
/// The fallbacks when a cause has no word in the tables (`:9060`, `:9070`).
pub const TOOK_DOWN: &str = "took down";
pub const FELL: &str = "fell";

/// `et = ["red", "blue"]` (`:8933`): the lowercase team word inside a sentence.
pub const TEAM_WORDS: [&str; 2] = ["red", "blue"];

/// `ft` (`:8972-8977`): what the killer did, when it is known.
pub fn killer_verb(cause: u8) -> Option<&'static str> {
    match cause {
        CAUSE_BLAST => Some("blew up"),
        CAUSE_EATEN => Some("swallowed"),
        CAUSE_FIRE => Some("burned"),
        CAUSE_TURNED => Some("turned"),
        _ => None,
    }
}

/// `pt` (`:8978-8984`): how the victim fell, when no killer is known.
pub fn fall_verb(cause: u8) -> Option<&'static str> {
    match cause {
        CAUSE_BLAST => Some("was blown up"),
        CAUSE_FIRE => Some("burned"),
        CAUSE_PLAGUE => Some("died of plague"),
        CAUSE_THROWN => Some("was flung to its death"),
        CAUSE_TURNED => Some("turned"),
        _ => None,
    }
}

/// `mt` (`:8985-8991`): the summary word in `How they fell`.
pub fn cause_word(cause: u8) -> Option<&'static str> {
    match cause {
        CAUSE_BLAST => Some("blown up"),
        CAUSE_FIRE => Some("burned"),
        CAUSE_PLAGUE => Some("died of plague"),
        CAUSE_THROWN => Some("flung to their deaths"),
        CAUSE_EATEN => Some("swallowed whole"),
        CAUSE_TURNED => Some("turned"),
        _ => None,
    }
}

/// Every literal this module owns: the labels, the team words and each cause word once.
#[cfg_attr(not(test), allow(dead_code))]
pub fn all() -> Vec<&'static str> {
    let mut out = vec![
        DEADLIEST,
        FIRST_BLOOD,
        MVP,
        MULTI_KILL,
        FRIENDLY_FIRE,
        GIANT_SLAYER,
        HOW_THEY_FELL,
        BLOODIEST_MOMENT,
        UNDERDOG,
        COMEBACK,
        CLOSE_CALL,
        FLAWLESS,
        ROUT,
        LAST_STAND,
        WIPEOUT,
        WIPEOUT_TEXT,
        TOOK_DOWN,
        FELL,
        TEAM_WORDS[0],
        TEAM_WORDS[1],
    ];
    for cause in 0..=6 {
        for w in [killer_verb(cause), fall_verb(cause), cause_word(cause)] {
            if let Some(w) = w {
                if !out.contains(&w) {
                    out.push(w);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cause_word_is_the_bundles_own() {
        assert_eq!(killer_verb(CAUSE_BLAST), Some("blew up"));
        assert_eq!(killer_verb(CAUSE_EATEN), Some("swallowed"));
        assert_eq!(fall_verb(CAUSE_PLAGUE), Some("died of plague"));
        assert_eq!(fall_verb(CAUSE_THROWN), Some("was flung to its death"));
        assert_eq!(cause_word(CAUSE_THROWN), Some("flung to their deaths"));
        assert_eq!(cause_word(CAUSE_EATEN), Some("swallowed whole"));
        assert_eq!(cause_word(CAUSE_FIRE), Some("burned"));
        // A plain blow has no entry in any table: the text falls back to `took down`/`fell`.
        assert_eq!(killer_verb(crate::sim::kill_log::CAUSE_BLOW), None);
        assert_eq!(fall_verb(crate::sim::kill_log::CAUSE_BLOW), None);
        assert_eq!(cause_word(crate::sim::kill_log::CAUSE_BLOW), None);
    }

    #[test]
    fn the_vocabulary_has_no_duplicates() {
        let mut got = all();
        let n = got.len();
        got.sort_unstable();
        got.dedup();
        assert_eq!(got.len(), n);
    }
}
