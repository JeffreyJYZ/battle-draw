//! The preference store against a real file: every persisted field, broken files, an
//! unwritable directory, and the proof that nothing here touches the user's own file.

use super::*;
use std::path::PathBuf;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        // One test's witness must not inherit another's open on a shared thread.
        reset_opened_default_path();
        let dir = std::env::temp_dir().join(format!(
            "battle-draw-prefs-store-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn file(&self) -> PathBuf {
        self.0.join("prefs.json")
    }

    /// A store on this temp file, asserting it is not the user's real one.
    fn pref(&self) -> MutePref {
        let file = self.file();
        let p = MutePref::at(file.clone());
        assert_eq!(
            p.prefs.path(),
            Some(file.as_path()),
            "the store is not the temp file"
        );
        let default = default_prefs_path();
        assert_ne!(
            p.prefs.path(),
            Some(default.as_path()),
            "the store opened the default prefs path"
        );
        assert!(
            !opened_default_path(),
            "the user's real prefs file was opened"
        );
        p
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The path [`MutePref::open`] would use, computed from the environment exactly as the
/// store resolves it, and without opening (so without reading) anything.
fn default_prefs_path() -> PathBuf {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    let config = if let Some(dir) = var("RUNE_PREFS_DIR") {
        PathBuf::from(dir)
    } else if let Some(root) = var("RUNE_DIRS_ROOT") {
        PathBuf::from(root).join("config")
    } else if cfg!(target_os = "macos") {
        PathBuf::from(var("HOME").unwrap_or_default()).join("Library/Application Support")
    } else if cfg!(windows) {
        var("APPDATA").map(PathBuf::from).unwrap_or_default()
    } else {
        var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(var("HOME").unwrap_or_default()).join(".config"))
    };
    config.join(APP_ID).join("prefs.json")
}

fn read_json(path: PathBuf) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn the_store_under_test_is_a_temp_file_never_the_default() {
    let dir = TempDir::new("redirect");
    let p = dir.pref();
    assert!(p.prefs.path().unwrap().starts_with(&dir.0));
    assert!(!opened_default_path());

    // A memory store persists nothing at all.
    let m = MutePref::memory();
    assert_eq!(m.prefs.path(), None);
    assert!(!m.is_persistent());
    assert!(!opened_default_path());
}

#[test]
fn every_persisted_field_round_trips_through_the_file() {
    let dir = TempDir::new("fields");
    // The store's whole persisted surface today: the mute flag, in both directions and
    // across several writes. A new persisted field belongs in this loop.
    for muted in [true, false, true, true, false] {
        let mut p = dir.pref();
        p.store(muted);
        assert_eq!(p.muted(), muted);
        assert_eq!(dir.pref().muted(), muted, "a fresh open lost {muted}");
    }
}

#[test]
fn the_file_carries_exactly_the_fields_the_app_persists() {
    let dir = TempDir::new("schema");
    let mut p = dir.pref();
    p.store(true);
    let json = read_json(dir.file());
    let obj = json.as_object().expect("the store writes a JSON object");
    let keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        vec![KEY],
        "the persisted schema changed; extend the round-trip test: {json}"
    );
    assert_eq!(obj[KEY], serde_json::json!("1"));
}

#[test]
fn a_foreign_key_is_kept_when_the_mute_flag_is_written() {
    let dir = TempDir::new("foreign");
    std::fs::write(dir.file(), br#"{"other-version:size": 14}"#).unwrap();
    let mut p = dir.pref();
    p.store(true);
    let json = read_json(dir.file());
    assert_eq!(
        json["other-version:size"],
        serde_json::json!(14),
        "another version's key was dropped"
    );
    assert_eq!(json[KEY], "1");
}

#[test]
fn broken_files_load_defaults_and_never_panic() {
    let cases: &[(&str, &[u8])] = &[
        ("empty", b""),
        ("truncated", br#"{"battle-draw:muted": "1"#),
        ("garbage", b"\xff\xfe not json"),
        ("null", b"null"),
        ("array", b"[]"),
        ("number", b"42"),
        ("string", br#""1""#),
        ("wrong-number", br#"{"battle-draw:muted": 1}"#),
        ("wrong-bool", br#"{"battle-draw:muted": true}"#),
        ("wrong-object", br#"{"battle-draw:muted": {}}"#),
        ("wrong-null", br#"{"battle-draw:muted": null}"#),
        ("unknown-key", br#"{"other": "1"}"#),
    ];
    for (name, body) in cases {
        let dir = TempDir::new(name);
        std::fs::write(dir.file(), body).unwrap();
        let p = dir.pref();
        assert!(!p.muted(), "{name} loaded as muted");
        // Whatever happened on load, a later toggle writes a good file again.
        let mut p = p;
        p.store(true);
        assert!(dir.pref().muted(), "{name} could not be overwritten");
    }
}

#[test]
fn an_unreadable_file_is_moved_aside_byte_for_byte() {
    let dir = TempDir::new("bad-sidecar");
    let body = br#"{"battle-draw:muted": "1""#;
    std::fs::write(dir.file(), body).unwrap();
    let p = dir.pref();
    assert!(!p.muted());
    assert!(
        !dir.file().exists(),
        "the unparseable file still sits at the live path"
    );
    assert_eq!(
        std::fs::read(dir.0.join("prefs.json.bad")).unwrap(),
        body.as_slice(),
        "the bad file was not kept"
    );
}

#[test]
fn a_store_path_that_is_a_directory_does_not_panic() {
    let dir = TempDir::new("path-is-dir");
    std::fs::create_dir_all(dir.file()).unwrap();
    let file = dir.file();
    let mut p = MutePref::at(file.clone());
    assert_eq!(p.prefs.path(), Some(file.as_path()));
    assert!(!p.muted());
    p.store(true); // the save fails; the run must keep the in-memory value
    assert!(p.muted());
}

#[test]
fn a_parent_that_is_a_file_does_not_panic() {
    let dir = TempDir::new("parent-file");
    let blocker = dir.0.join("blocker");
    std::fs::write(&blocker, b"x").unwrap();
    let mut p = MutePref::at(blocker.join("prefs.json"));
    p.store(true);
    assert!(p.muted(), "a failed save lost the in-memory value");
}

#[cfg(unix)]
#[test]
fn a_read_only_directory_does_not_crash_a_toggle() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("readonly");
    let mut p = dir.pref();
    p.store(true);
    assert!(dir.pref().muted());
    let before = std::fs::read(dir.file()).unwrap();

    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o555)).unwrap();
    // Root ignores the mode bits; then the check is meaningless and says so.
    let probe = dir.0.join("probe");
    let writable = std::fs::File::create(&probe).is_ok();
    let _ = std::fs::remove_file(&probe);

    let mut outcome = None;
    if !writable {
        // The app path: a toggle whose save fails must not panic, and the run stays right.
        let mut app = crate::app::AppState::for_test(dir.pref());
        assert!(app.muted);
        app.toggle_mute();
        assert!(!app.muted, "the in-memory flag did not follow the toggle");
        assert_eq!(app.mute_pref.writes(), 1);

        let mut p = dir.pref();
        p.store(false);
        outcome = Some((p.writes(), p.muted()));
    }
    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o755)).unwrap();

    if let Some((writes, muted)) = outcome {
        assert_eq!(writes, 1);
        assert!(
            !muted,
            "the in-memory value did not follow the failed write"
        );
        assert!(dir.pref().muted(), "the file kept the last saved value");
        assert_eq!(
            std::fs::read(dir.file()).unwrap(),
            before,
            "a failed write changed the file"
        );
    }
}
