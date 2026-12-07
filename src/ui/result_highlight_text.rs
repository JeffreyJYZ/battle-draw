//! The highlight text's glue, each helper the bundle's own.
//!
//! `at` lowercases a brush, `st` pairs a team with it, `ot` capitalises, `ct` is the
//! clock, `lt` trims to one decimal and the friendly-fire line pluralises
//! (`c3e6031.pretty.js:8938-8955`, `:9152-9157`). Nothing here invents a word: every
//! literal comes from [`super::result_highlight_copy`] or is punctuation.

use crate::ui::result_highlight_copy as hc;

/// `at(t)`: the brush's display name, lowercased (`:8938`).
pub fn brush_lower(brush: u32) -> String {
    crate::ui::result_state::brush_name(brush).to_lowercase()
}

/// `st(t, e)`: `"a red soldier"` (`:8941`).
pub fn pair(team: usize, brush: u32) -> String {
    format!("a {} {}", hc::TEAM_WORDS[team], brush_lower(brush))
}

/// `ot(s)`: the first character uppercased (`:8944`).
pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// `ct(s)`: `"12s"` under a minute, `"2:05"` over it (`:8947`).
pub fn clock(seconds: f32) -> String {
    if seconds < 60.0 {
        return format!("{}s", seconds.round());
    }
    let minutes = (seconds / 60.0).floor();
    let rest = (seconds % 60.0).round();
    format!("{}:{:02}", minutes as i64, rest as i64)
}

/// `lt(t)`: at most one decimal (`:8953`).
pub fn one_decimal(value: f32) -> String {
    format!("{}", (value * 10.0).round() / 10.0)
}

/// The plural in a friendly-fire line: `soldiers`, but `cavalry` stays (`:9152-9157`).
pub fn plural(name: &str) -> String {
    if name.ends_with("cavalry") {
        name.to_string()
    } else {
        format!("{name}s")
    }
}

/// The sentence skeletons `gt()` can emit, `{}` standing for an interpolated value
/// (`c3e6031.pretty.js:9036-9381`). The `How they fell` list is checked separately, by
/// its own `count cause` parts.
const TEMPLATES: &[&str] = &[
    "Each {} {} took out {} on average",
    "{} {} {} {} in",
    "{} {} first, {} in",
    "{} took down {}",
    "{} took down {}, {} of them in one blast",
    "{} took out {} in one blast",
    "{} took out one of its own",
    "{} {} took out {} of their own",
    "{} brought down {}",
    "{} fell in 3 seconds, {} in",
    "{} won despite being outnumbered {}",
    "{} was {} at {}, and still won",
    "{} won with just {} left standing",
    "{} won without losing a single unit",
    "{} lost just {} of {}",
    "The last {} {} held out alone for {}s",
];

/// Whether `text` fits `template`, each `{}` as a lazy hole.
fn fits_template(text: &str, template: &str) -> bool {
    let parts: Vec<&str> = template.split("{}").collect();
    let mut rest = text;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            if i + 1 == parts.len() {
                return true;
            }
            continue;
        }
        if i == 0 {
            if !rest.starts_with(part) {
                return false;
            }
            rest = &rest[part.len()..];
        } else if i + 1 == parts.len() {
            return rest.ends_with(part);
        } else {
            match rest.find(part) {
                Some(at) => rest = &rest[at + part.len()..],
                None => return false,
            }
        }
    }
    rest.is_empty()
}

/// `How they fell`'s text: a joined list of `<count> <cause word>`.
fn is_cause_list(text: &str) -> bool {
    !text.is_empty()
        && text.split(", ").all(|part| {
            let Some((n, word)) = part.split_once(' ') else {
                return false;
            };
            !n.is_empty()
                && n.chars().all(|c| c.is_ascii_digit())
                && (0..=6).any(|cause| hc::cause_word(cause) == Some(word))
        })
}

/// Whether `text` is one of the reference's own highlight forms, so the screen test can
/// tell a tile from a caption nobody wrote. It is a shape check, not a copy check: the
/// exact texts are pinned by the highlight tests.
pub fn is_form(text: &str) -> bool {
    text == hc::WIPEOUT_TEXT
        || is_cause_list(text)
        || TEMPLATES.iter().any(|t| fits_template(text, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_is_the_bundles_two_cases() {
        assert_eq!(clock(0.0), "0s");
        assert_eq!(clock(12.4), "12s");
        assert_eq!(
            clock(59.6),
            "60s",
            "under a minute rounds, it does not carry"
        );
        assert_eq!(clock(60.0), "1:00");
        assert_eq!(clock(125.0), "2:05");
    }

    #[test]
    fn one_decimal_drops_a_trailing_zero() {
        assert_eq!(one_decimal(2.0), "2");
        assert_eq!(one_decimal(2.34), "2.3");
        assert_eq!(one_decimal(2.35), "2.4");
    }

    #[test]
    fn the_pair_is_a_team_word_and_a_lowercase_brush() {
        assert_eq!(pair(0, 0), "a red soldier");
        assert_eq!(pair(1, 7), "a blue ninja");
        assert_eq!(capitalize(&pair(0, 0)), "A red soldier");
    }

    #[test]
    fn cavalry_keeps_its_plural() {
        assert_eq!(plural("soldier"), "soldiers");
        assert_eq!(plural("cavalry"), "cavalry");
    }

    #[test]
    fn the_reference_forms_are_recognised_and_an_invented_caption_is_not() {
        for s in [
            "A red soldier took down a blue archer 1s in",
            "4 fell in 3 seconds, 0s in",
            "Red team won with just 2 left standing",
            "The last blue archer held out alone for 7s",
            "3 burned, 2 died of plague",
            "The two teams wiped each other out",
            "Each red soldier took out 2 on average",
            "A blue archer took out one of its own",
            "A red archer brought down a blue giant",
        ] {
            assert!(is_form(s), "{s:?} is a reference form");
        }
        for s in [
            "Deadliest",
            "Red team wins",
            "Units standing",
            "4 fell in 3 seconds",
        ] {
            assert!(!is_form(s), "{s:?} is not a reference form");
        }
    }
}
