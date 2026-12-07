//! persist: round-trip, version tag, corrupt and oversized input, concurrent writers.

use super::*;
use crate::types::{Stroke, Vec2};

/// Fresh dir per call, so parallel tests in one binary never share a path.
fn tmp() -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("battle-draw-test-{}", unique_suffix()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn one_stroke() -> Drawing {
    let mut d = Drawing::default();
    d.strokes.push(Stroke {
        points: vec![Vec2 { x: 1.0, y: 2.0 }],
        width: 3.0,
        brush: 4,
    });
    d
}

#[test]
fn round_trip() {
    let base = tmp();
    save_to(&base, "a", &one_stroke()).unwrap();
    let loaded = load_from(&base, "a").unwrap();
    assert_eq!(loaded.strokes.len(), 1);
    assert_eq!(loaded.strokes[0].brush, 4);
    assert_eq!(loaded.strokes[0].points[0].x, 1.0);
}

#[test]
fn index_lists_saved_names() {
    let base = tmp();
    save_to(&base, "a", &one_stroke()).unwrap();
    save_to(&base, "b", &one_stroke()).unwrap();
    assert_eq!(list_in(&base), vec!["a".to_string(), "b".to_string()]);
}

#[test]
fn writes_v1_tag() {
    let base = tmp();
    save_to(&base, "v", &one_stroke()).unwrap();
    let text = fs::read_to_string(base.join("v.json")).unwrap();
    assert!(text.contains("\"v\":1"), "file was {text}");
    assert_eq!(VERSION, 1);
}

#[test]
fn corrupt_file_errors() {
    let base = tmp();
    fs::write(base.join("b.json"), "{not json").unwrap();
    assert!(matches!(load_from(&base, "b"), Err(PersistError::Corrupt)));
}

#[test]
fn unknown_version_errors() {
    let base = tmp();
    fs::write(base.join("f.json"), r#"{"v":99,"strokes":[]}"#).unwrap();
    assert!(matches!(
        load_from(&base, "f"),
        Err(PersistError::Version(99))
    ));
}

#[test]
fn missing_dir_load() {
    let base = std::env::temp_dir().join(format!("battle-draw-missing-{}", unique_suffix()));
    let _ = fs::remove_dir_all(&base);
    assert!(matches!(load_from(&base, "x"), Err(PersistError::Io(_))));
}

#[test]
fn bad_name_rejected() {
    let base = tmp();
    for name in ["", "../x", "a/b", "a\\b"] {
        assert!(matches!(
            save_to(&base, name, &one_stroke()),
            Err(PersistError::BadName)
        ));
    }
}

#[test]
fn oversized_rejected() {
    let base = tmp();
    let mut d = Drawing::default();
    d.strokes.push(Stroke {
        points: vec![Vec2 { x: 0.0, y: 0.0 }; 100_000],
        width: 1.0,
        brush: 0,
    });
    assert!(matches!(
        save_to(&base, "big", &d),
        Err(PersistError::Oversized)
    ));
}

#[test]
fn delete_removes_file_and_index_entry() {
    let base = tmp();
    save_to(&base, "a", &one_stroke()).unwrap();
    delete_in(&base, "a").unwrap();
    assert!(!base.join("a.json").exists());
    assert!(list_in(&base).is_empty());
}

#[test]
fn concurrent_saves_do_not_collide() {
    let base = tmp();
    std::thread::scope(|s| {
        for i in 0..8 {
            let base = base.clone();
            s.spawn(move || save_to(&base, &format!("n{i}"), &one_stroke()).unwrap());
        }
    });
    let names = list_in(&base);
    assert_eq!(names.len(), 8, "index was {names:?}");
    for i in 0..8 {
        let n = format!("n{i}");
        assert!(names.contains(&n), "index missing {n}");
        assert_eq!(load_from(&base, &n).unwrap().strokes.len(), 1);
    }
}

#[test]
fn concurrent_saves_to_same_name_keep_one_whole_file() {
    let base = tmp();
    std::thread::scope(|s| {
        for _ in 0..8 {
            let base = base.clone();
            s.spawn(move || save_to(&base, "same", &one_stroke()).unwrap());
        }
    });
    // last writer wins, but the file is always a complete drawing, never torn
    assert_eq!(load_from(&base, "same").unwrap().strokes.len(), 1);
}

#[test]
fn unique_suffix_differs_within_one_tick() {
    let a = unique_suffix();
    let b = unique_suffix();
    assert_ne!(a, b);
    assert!(a.starts_with(&std::process::id().to_string()));
}
