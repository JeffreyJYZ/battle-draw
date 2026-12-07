//! The persisted mute flag: absent, round trip, corrupt, and the reference's value.

use super::*;
use std::path::PathBuf;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir =
            std::env::temp_dir().join(format!("battle-draw-prefs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Dir(dir)
    }
    fn path(&self) -> PathBuf {
        self.0.join("prefs.json")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn absent_is_unmuted() {
    let dir = Dir::new("absent");
    assert!(!MutePref::at(dir.path()).muted());
}

#[test]
fn a_toggle_round_trips_through_the_file() {
    let dir = Dir::new("roundtrip");
    let mut p = MutePref::at(dir.path());
    assert!(!p.muted());
    p.store(true);
    assert!(p.muted());
    assert!(MutePref::at(dir.path()).muted(), "the file did not keep it");
    let mut again = MutePref::at(dir.path());
    again.store(false);
    assert!(!again.muted());
    assert!(!MutePref::at(dir.path()).muted());
}

#[test]
fn the_file_holds_the_references_key_and_value() {
    let dir = Dir::new("shape");
    let mut p = MutePref::at(dir.path());
    p.store(true);
    let raw = std::fs::read(dir.path()).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(
        json.get(KEY).and_then(|v| v.as_str()),
        Some("1"),
        "expected the reference's \"1\" under {KEY}: {json}"
    );
    p.store(false);
    let raw = std::fs::read(dir.path()).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(json.get(KEY).and_then(|v| v.as_str()), Some("0"));
}

#[test]
fn a_corrupt_file_is_unmuted_not_a_crash() {
    let dir = Dir::new("corrupt");
    std::fs::create_dir_all(&dir.0).unwrap();
    std::fs::write(dir.path(), b"{ not json").unwrap();
    assert!(!MutePref::at(dir.path()).muted());
    // The store keeps the bad file beside it, as its own contract says.
    assert!(dir.0.join("prefs.json.bad").exists());
}

#[test]
fn a_wrong_type_or_unknown_value_is_unmuted() {
    let dir = Dir::new("wrong-type");
    std::fs::create_dir_all(&dir.0).unwrap();
    for body in [
        r#"{"battle-draw:muted": 1}"#,
        r#"{"battle-draw:muted": true}"#,
        r#"{"battle-draw:muted": "yes"}"#,
        r#"{"battle-draw:muted": ""}"#,
        r#"{"other": "1"}"#,
        r#"[]"#,
    ] {
        std::fs::write(dir.path(), body).unwrap();
        assert!(!MutePref::at(dir.path()).muted(), "read {body} as muted");
        // A wrong-shape file is moved aside on load; put a clean one back for the next.
        let _ = std::fs::remove_file(dir.0.join("prefs.json.bad"));
    }
}

#[test]
fn memory_settings_never_touch_a_file() {
    let mut p = MutePref::memory();
    assert!(!p.is_persistent());
    assert!(!p.muted());
    p.store(true);
    assert!(p.muted());
    assert_eq!(p.writes(), 1);
    assert_eq!(p.prefs.path(), None);
}
