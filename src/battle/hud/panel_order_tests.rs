use super::*;
use crate::battle::hud::counts;

/// The battle panel alone in a full-size parent, built from the live snapshot counts.
fn battle_counts_host(s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
    let mut snap = Snapshot::default();
    if let Some(battle) = &s.battle {
        snap.rebuild(&battle.world);
    }
    col()
        .key("counts-host")
        .w_full()
        .h_full()
        .child(counts_panel_with(
            counts(&snap).as_slice(),
            cx.window_size(),
        ))
}

/// A battle whose first-drawn brush (2) outnumbers the second (0). With `cross`, just
/// enough brush-2 units are dead that its count falls below brush 0's.
fn crossed_battle(cross: bool) -> crate::app::AppState {
    let mut s = crate::app::AppState::new();
    let mut first = crate::app::stroke(2, 100.0, 1100.0, 300.0);
    first.width = 40.0;
    s.editor.drawing.strokes.push(first);
    let mut second = crate::app::stroke(0, 100.0, 500.0, 400.0);
    second.width = 12.0;
    s.editor.drawing.strokes.push(second);
    s.start_battle();
    if cross {
        let battle = s.battle.as_mut().expect("the battle started");
        let alive = |def: usize| {
            battle
                .world
                .units
                .iter()
                .filter(|u| u.alive && !u.is_prop() && u.def == def)
                .count()
        };
        let (lead, chase) = (alive(2), alive(0));
        assert!(
            lead > chase + 5,
            "fixture needs brush 2 ahead by more than 5, got {lead} vs {chase}"
        );
        let want = lead - chase + 5;
        let mut killed = 0usize;
        for u in battle.world.units.iter_mut() {
            if killed >= want {
                break;
            }
            if u.alive && !u.is_prop() && u.def == 2 {
                u.alive = false;
                killed += 1;
            }
        }
        assert_eq!(killed, want, "fixture could not cross the counts");
    }
    s
}

fn panel_row_keys(s: crate::app::AppState) -> Vec<String> {
    let mut rt = rune::Runtime::new(s, battle_counts_host, (1280.0, 720.0), rune::Env::default());
    rt.frame(0.0);
    rt.elements()
        .iter()
        .filter_map(|e| e.key.as_deref())
        .filter(|key| {
            key.strip_prefix("count-")
                .map(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
                .unwrap_or(false)
        })
        .map(str::to_string)
        .collect()
}

fn battle_counts_of(s: &crate::app::AppState) -> Vec<(u32, u32)> {
    let mut snap = Snapshot::default();
    snap.rebuild(&s.battle.as_ref().expect("the battle started").world);
    counts(&snap)
}

/// The rendered panel keeps brush 2's row above brush 0's both before and after their
/// counts cross, while the numbers themselves track their own brush.
#[test]
fn the_panel_rows_do_not_swap_when_the_counts_cross() {
    let before = crossed_battle(false);
    let before_counts = battle_counts_of(&before);
    let after = crossed_battle(true);
    let after_counts = battle_counts_of(&after);

    assert_eq!(
        before_counts.iter().map(|(b, _)| *b).collect::<Vec<_>>(),
        vec![2, 0],
        "fixture order: {before_counts:?}"
    );
    assert!(
        before_counts[0].1 > before_counts[1].1,
        "fixture must start uncrossed: {before_counts:?}"
    );
    assert!(
        after_counts[0].1 < after_counts[1].1,
        "fixture must end crossed: {after_counts:?}"
    );
    assert_ne!(
        before_counts, after_counts,
        "the two states must differ for the crossing to be real"
    );
    assert_eq!(
        after_counts.iter().map(|(b, _)| *b).collect::<Vec<_>>(),
        vec![2, 0],
        "crossed order: {after_counts:?}"
    );

    let before_keys = panel_row_keys(before);
    assert_eq!(
        before_keys,
        vec!["count-2".to_string(), "count-0".to_string()]
    );
    assert_eq!(panel_row_keys(after), before_keys);
}
