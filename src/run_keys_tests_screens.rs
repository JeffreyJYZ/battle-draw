//! The beds and the per-screen diff helpers the chain suites share.

use super::*;

/// One key press carrying modifiers, the way the window delivers a chord.
pub(super) fn chord(rt: &mut Runtime<AppState>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    rt.frame(DT);
}

/// The modifiers, so a chord reads as one line instead of a `..Mods::default()` block.
const PLAIN: Mods = Mods {
    shift: false,
    cmd: false,
    alt: false,
    ctrl: false,
    logo: false,
};

pub(super) fn cmd() -> Mods {
    Mods { cmd: true, ..PLAIN }
}

pub(super) fn ctrl() -> Mods {
    Mods {
        ctrl: true,
        ..PLAIN
    }
}

pub(super) fn alt() -> Mods {
    Mods { alt: true, ..PLAIN }
}

pub(super) fn shift() -> Mods {
    Mods {
        shift: true,
        ..PLAIN
    }
}

/// Every screen the chain can meet: the editor, a held round, a running round (paused, so no
/// frame tick can move a field on its own) and the finished card. A key that acts on one of them
/// must be refused on the screens it has no target on.
pub(super) fn all_screens() -> Vec<(&'static str, Runtime<AppState>)> {
    vec![
        ("editor", editor()),
        ("held battle", held_battle()),
        ("running battle", paused_battle()),
        ("result", result()),
    ]
}

/// Only the named fields may differ, naming the screen in a failure.
#[track_caller]
pub(super) fn only_on(where_: &str, before: &Snap, after: &Snap, allowed: &[&str]) {
    for (name, same) in before.same(after) {
        if allowed.contains(&name) {
            continue;
        }
        assert!(
            same,
            "{where_}: {name} moved with only {allowed:?}: {before:?} -> {after:?}"
        );
    }
}

/// Nothing moved, naming the screen in a failure.
#[track_caller]
pub(super) fn unchanged_on(where_: &str, before: &Snap, after: &Snap) {
    only_on(where_, before, after, &[]);
}
