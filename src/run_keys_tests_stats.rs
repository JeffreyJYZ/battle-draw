//! The Backquote half of the chain: the stats state on every screen that owns it
//! (docs/reports/2026-12-16-ui-input-audit.md).

use super::screens::{all_screens, only_on, unchanged_on};
use super::*;

/// `Backquote` toggles the stats state wherever the state exists: the editor and the battle both
/// act (the bundle's one-screen app has no screen gate, 2026-12-16). The card keeps its report
/// gate. The overlay itself still draws only on the battle: `ui/battle_debug.rs` calls
/// `stats::block(&s.editor.debug_stats, battle, viewport)`, which needs a `&Battle`, and
/// `back_to_editor` clears the battle, so the editor has no world to print counters from.
#[test]
fn backquote_toggles_stats_on_the_editor_and_battle() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "`");
        if where_ == "editor" || where_ == "held battle" || where_ == "running battle" {
            only_on(where_, &before, &snap(&rt), &["stats"]);
            assert!(
                rt.state.editor.debug_stats.open(),
                "{where_}: no stats block"
            );
            let open = snap(&rt);
            text(&mut rt, "`");
            only_on(where_, &open, &snap(&rt), &["stats"]);
            assert!(!rt.state.editor.debug_stats.open(), "{where_}: still open");
        } else {
            unchanged_on(where_, &before, &snap(&rt));
            assert!(
                !rt.state.editor.debug_stats.open(),
                "{where_}: the report gate takes only Escape"
            );
        }
    }
}
