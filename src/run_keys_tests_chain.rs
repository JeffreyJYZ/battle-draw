//! The reference's chain on every screen: pause, the two `Enter` cases, and the paused step.

use super::screens::{all_screens, only_on, unchanged_on};
use super::*;

/// `Space` pauses the editor too: its hint advertises the key and the editor already draws the
/// paused pill (`editor/mod.rs`), so the key now has a visible effect there (2026-12-16). A live
/// round still freezes; the card keeps its report gate, where only Escape acts.
#[test]
fn space_pauses_the_editor_and_a_live_round() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, " ");
        if where_ == "editor" {
            only_on(where_, &before, &snap(&rt), &["paused"]);
            assert_ne!(
                rt.state.paused, before.paused,
                "{where_}: the advertised Space must pause the editor"
            );
            let first = snap(&rt);
            text(&mut rt, " ");
            only_on(where_, &first, &snap(&rt), &["paused"]);
            assert_eq!(
                rt.state.paused, before.paused,
                "{where_}: the second Space restores the editor"
            );
        } else if where_ == "held battle" || where_ == "running battle" {
            only_on(where_, &before, &snap(&rt), &["paused", "ticks", "time"]);
            assert_ne!(
                rt.state.paused, before.paused,
                "{where_}: Space must toggle pause"
            );
            let first = snap(&rt);
            text(&mut rt, " ");
            only_on(where_, &first, &snap(&rt), &["paused", "ticks", "time"]);
            assert_eq!(
                rt.state.paused, before.paused,
                "{where_}: the second Space must toggle it back"
            );
        } else {
            unchanged_on(where_, &before, &snap(&rt));
            assert_eq!(
                rt.state.paused, before.paused,
                "{where_}: the report gate takes only Escape"
            );
        }
    }
}

/// `Enter` releases a held round, `Enter` on the card rebuilds it, and neither does more.
#[test]
fn enter_releases_the_hold_and_nothing_else() {
    let mut rt = held_battle();
    let before = snap(&rt);
    press(&mut rt, Key::Enter);
    only_on("held battle", &before, &snap(&rt), &["started"]);
    assert!(
        rt.state.battle.as_ref().unwrap().started,
        "Enter must start it"
    );

    let mut rt = result();
    let before = snap(&rt);
    press(&mut rt, Key::Enter);
    only_on(
        "result",
        &before,
        &snap(&rt),
        &[
            "screen", "seed", "started", "alive", "outcome", "ticks", "time", "done",
        ],
    );
    assert_eq!(rt.state.screen, Screen::Battle);
    assert_eq!(rt.state.seed, before.seed + 1, "one press, one battle");
}

/// `Enter` on a running round has nothing to release, and nothing to rebuild: it falls through.
#[test]
fn enter_on_a_running_round_changes_nothing() {
    let mut rt = paused_battle();
    let before = snap(&rt);
    press(&mut rt, Key::Enter);
    unchanged_on("running battle", &before, &snap(&rt));
}

/// `Period` steps exactly one fixed tick while paused, and nothing else.
#[test]
fn period_steps_one_tick_while_paused() {
    let mut rt = paused_battle();
    let before = snap(&rt);
    text(&mut rt, ".");
    let after = snap(&rt);
    only_on("running battle", &before, &after, &["ticks", "time"]);
    assert_eq!(after.ticks, before.ticks + 1, "one press, one tick");
    assert!(
        (after.time - before.time - 1.0 / 60.0).abs() < 1e-5,
        "one fixed tick, got {}",
        after.time - before.time
    );
    let one = snap(&rt);
    text(&mut rt, ".");
    let two = snap(&rt);
    only_on("running battle", &one, &two, &["ticks", "time"]);
    assert_eq!(two.ticks, one.ticks + 1, "a second press is a second tick");
}

/// `Period` outside a paused live round moves nothing: unpaused, and paused with nothing to step.
#[test]
fn period_is_inert_where_it_cannot_step() {
    for (where_, mut rt) in [
        ("editor", editor()),
        ("held battle", held_battle()),
        ("result", result()),
    ] {
        let before = snap(&rt);
        text(&mut rt, ".");
        unchanged_on(where_, &before, &snap(&rt));

        // Space now pauses the editor too (2026-12-16), but the editor and the card have no sim
        // to step, and the held round has no time to advance.
        text(&mut rt, " ");
        let paused = snap(&rt);
        text(&mut rt, ".");
        unchanged_on(where_, &paused, &snap(&rt));
    }
}
