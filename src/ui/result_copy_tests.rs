//! The closed copy set: every constant the result screen owns, pinned to the bundle.

use crate::ui::result_copy::{all, in_words};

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
        // The highlight tiles' vocabulary (`c3e6031.pretty.js:8933`, `:8972-9398`).
        "Deadliest",
        "First blood",
        "MVP",
        "Multi-kill",
        "Friendly fire",
        "Giant slayer",
        "How they fell",
        "Bloodiest moment",
        "Underdog",
        "Comeback",
        "Close call",
        "Flawless",
        "Rout",
        "Last stand",
        "Wipeout",
        "The two teams wiped each other out",
        "took down",
        "fell",
        "red",
        "blue",
        "blew up",
        "swallowed",
        "burned",
        "turned",
        "was blown up",
        "died of plague",
        "was flung to its death",
        "blown up",
        "flung to their deaths",
        "swallowed whole",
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
