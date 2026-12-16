//! The 2026-12-16 dead-arm check: `editor::on_key` no longer claims Tab, digits, E or C, and the
//! host's own Tab key still reaches the router that owns them.

use super::EditorState;
use rune::{Key, KeyEvent, Mods, Tx};

fn press(s: &mut EditorState, text: &str) -> bool {
    let ev = KeyEvent {
        key: Key::Text(text.to_string()),
        mods: Mods::default(),
    };
    let mut tx = Tx::default();
    super::on_key(s, &ev, &mut tx)
}

/// The four duplicate arms in `editor/keys.rs` were dead behind `run_keys::chain` (audit
/// 2026-12-16). They no longer claim those keys if the router order ever changes.
#[test]
fn editor_on_key_no_longer_claims_tab_digit_e_or_c() {
    let mut s = EditorState::new();
    let before = (
        s.tab_index,
        s.selected_brush,
        s.erase_mode,
        s.drawing.strokes.len(),
    );
    for gone in ["\t", "1", "5", "e", "E", "c", "C"] {
        assert!(
            !press(&mut s, gone),
            "{gone:?} must fall through the direct handler (2026-12-16)"
        );
        assert_eq!(
            (
                s.tab_index,
                s.selected_brush,
                s.erase_mode,
                s.drawing.strokes.len()
            ),
            before,
            "{gone:?} moved a field through a dead arm"
        );
    }
}

/// The host sends Tab as its own key, not as text, so the live binding must read both.
#[test]
fn the_hosts_tab_key_cycles_the_rows() {
    let mut s = EditorState::new();
    let ev = KeyEvent {
        key: Key::Tab,
        mods: Mods::default(),
    };
    let mut tx = Tx::default();
    assert!(crate::run::on_key(&mut s, &ev, &mut tx));
    assert_eq!(s.tab_index, 1, "the host's Tab must cycle");
}
