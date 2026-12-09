//! Reading the rendered result card back, for the reconciliation tests.

/// One drawn element's key and text, as a headless frame lists it.
pub struct Drawn {
    pub key: Option<String>,
    pub text: Option<String>,
}

/// Every `report-highlight-{label,text}-{i}` pair the card drew, as `(label, text)`.
pub fn tiles(frame: &[Drawn]) -> Vec<(String, String)> {
    let text_at = |key: String| {
        frame
            .iter()
            .find(|e| e.key.as_deref() == Some(key.as_str()))
            .and_then(|e| e.text.clone())
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    for e in frame {
        let Some(key) = e.key.as_deref() else {
            continue;
        };
        let Some(rest) = key.strip_prefix("report-highlight-label-") else {
            continue;
        };
        let Ok(i) = rest.parse::<usize>() else {
            continue;
        };
        out.push((
            e.text.clone().unwrap_or_default(),
            text_at(format!("report-highlight-text-{i}")),
        ));
    }
    out
}
