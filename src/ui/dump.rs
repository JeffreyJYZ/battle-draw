//! Reading a headless view tree back as text, for dumps in any lane's tests.

use crate::app::AppState;
use rune::{Env, Runtime};

/// Render one frame of the app headless and list every element as
/// `key role label text rect`, indented by depth. No window, no capture, no launch.
pub fn dump(state: AppState, size: (f32, f32)) -> Vec<String> {
    let mut rt = Runtime::new(state, crate::app::view, size, Env::default());
    rt.frame(0.0);
    let mut out = Vec::new();
    for e in rt.elements() {
        let depth = e.path.matches('/').count();
        let key = e.key.clone().unwrap_or_default();
        let label = e.label.clone().unwrap_or_default();
        let text = e.text.clone().unwrap_or_default();
        let [x, y, w, h] = e.rect;
        out.push(format!(
            "{}{key} role={} label={label} text={text} rect=({x:.1},{y:.1},{w:.1},{h:.1})",
            "  ".repeat(depth),
            e.role
        ));
    }
    out
}

/// Keys of every row, in paint order.
pub fn keys_of(rows: &[String]) -> Vec<String> {
    rows.iter()
        .filter_map(|r| {
            let key = r.trim_start().split(' ').next()?.trim();
            if key.is_empty() || key.starts_with("role=") {
                None
            } else {
                Some(key.to_string())
            }
        })
        .collect()
}

/// The first row whose key is exactly `key`.
pub fn row_with_key<'a>(rows: &'a [String], key: &str) -> Option<&'a str> {
    rows.iter()
        .find(|r| r.trim_start().split(' ').next() == Some(key))
        .map(|r| r.as_str())
}

/// A row's rect as `[x, y, w, h]`.
pub fn rect_of(row: &str) -> [f32; 4] {
    let at = row.find("rect=(").expect("rect in row") + "rect=(".len();
    let nums: Vec<f32> = row[at..]
        .split(')')
        .next()
        .unwrap()
        .split(',')
        .map(|n| n.parse().unwrap())
        .collect();
    [nums[0], nums[1], nums[2], nums[3]]
}

/// The text an element actually draws, empty for a container.
pub fn text_of(row: &str) -> &str {
    row.split_once(" text=")
        .and_then(|(_, rest)| rest.split_once(" rect="))
        .map(|(t, _)| t)
        .unwrap_or("")
}

/// The label an element carries, empty for a container.
pub fn label_of(row: &str) -> &str {
    row.split_once(" label=")
        .and_then(|(_, rest)| rest.split_once(" text="))
        .map(|(l, _)| l)
        .unwrap_or("")
}

/// A fresh app with one stroke drawn, so the unit pill's predicate holds.
pub fn app_with_units() -> AppState {
    let mut state = AppState::new();
    state.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    state
}

/// Every chip row, in paint order, excluding the chip's own interior elements.
pub fn chips_of(rows: &[String]) -> Vec<&str> {
    rows.iter()
        .map(|r| r.as_str())
        .filter(|r| {
            let key = r.trim_start().split(' ').next().unwrap_or("");
            key.starts_with("chip-") && key != "chip-art" && key != "chip-silhouette"
        })
        .collect()
}
