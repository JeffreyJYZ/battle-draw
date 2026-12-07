//! What the result card actually drew, for `--demo` to print.
//!
//! The demo's layout gate only proves the screen exists; this says which per-unit rows and
//! which actions are in it, so a missing [`crate::ui::result::Report`] reads as `rows=0`
//! instead of passing silently.

use rune::ElementInfo;

/// One drawn element's key and its text-or-label.
pub struct Drawn(pub String, pub String);

/// One row's drawn text: `report-unit-name-<side>-<index>` and its counts beside it.
pub struct Row {
    pub key: String,
    pub name: String,
    pub counts: String,
}

/// The card's per-unit rows, in paint order, each with the name and counts it draws.
pub fn unit_rows(rows: &[ElementInfo]) -> Vec<Row> {
    let find = |key: &str| -> String {
        rows.iter()
            .find(|e| e.key.as_deref() == Some(key))
            .map(drawn_text)
            .unwrap_or_default()
    };
    let mut out: Vec<Row> = rows
        .iter()
        .filter_map(|e| {
            let key = e.key.clone()?;
            let rest = key.strip_prefix("report-unit-name-")?;
            let counts = find(&format!("report-unit-counts-{rest}"));
            Some(Row {
                name: find(&key),
                key: key.clone(),
                counts,
            })
        })
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

/// The two action buttons, by key and label (`New battle` / `Close`).
pub fn actions(rows: &[ElementInfo]) -> Vec<Drawn> {
    rows.iter()
        .filter(|e| {
            let k = e.key.as_deref().unwrap_or("");
            k.starts_with("result-action-") && !k.contains("label")
        })
        .filter_map(|e| {
            e.key
                .clone()
                .map(|k| Drawn(k, e.label.clone().unwrap_or_default()))
        })
        .collect()
}

/// The text an element draws, or its label when it draws none.
fn drawn_text(e: &ElementInfo) -> String {
    e.text
        .clone()
        .or_else(|| e.label.clone())
        .unwrap_or_default()
}

/// The same gate `demo::layout_result` applies: the screen, its chart and a winner line.
pub fn has_result(rows: &[ElementInfo]) -> bool {
    let has = |key: &str| rows.iter().any(|e| e.key.as_deref() == Some(key));
    let winner = rows
        .iter()
        .find(|e| e.key.as_deref() == Some("result-text"))
        .and_then(|e| e.text.clone().or_else(|| e.label.clone()))
        .unwrap_or_default();
    has("result") && has("report-chart") && !winner.is_empty()
}

/// Prints every unit row and action, then one tally line.
pub fn print(rows: &[ElementInfo]) {
    let units = unit_rows(rows);
    let acts = actions(rows);
    for r in &units {
        println!("DEMO row {} {} {}", r.key, r.name, r.counts);
    }
    for d in &acts {
        println!("DEMO action {} = {}", d.0, d.1);
    }
    println!("DEMO card rows={} actions={}", units.len(), acts.len());
}
