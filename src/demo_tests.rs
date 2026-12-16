//! The demo's own gate: a finished battle lays out, an unfinished one does not.

use super::*;
use crate::types::Screen;
use rune::{Env, Runtime, Tx};

#[test]
fn the_risen_beasts_scene_publishes_an_undead_beast_and_giant() {
    // The raise is the sim's own: the scene only strokes units, holds a team round, releases it
    // and ticks. A Boar keeps its brush and a Giant takes the Zombie brush, each at the corpse's
    // radius, so both kinds have to be up. The Rat stroke no longer yields a corpse in this round
    // after the 2026-12-16 colony/flock fix, so the keep-body proof moved to the Boar.
    let s = snap_state(SnapState::RisenBeasts);
    let b = s.battle.as_ref().expect("the risen scene has no battle");
    let mut snap = crate::sim::snapshot::Snapshot::default();
    snap.rebuild(&b.world);
    let radius_of = |brush: u32| {
        crate::sim::defs::unit_def_for_brush(brush)
            .unwrap_or_else(|| panic!("no def for brush {brush}"))
            .radius
    };
    let raised_from = |brush: u32| {
        let r = radius_of(brush);
        snap.units
            .iter()
            .zip(snap.motion.iter())
            .any(|(u, m)| u.alive && m.undead && m.skeleton && (u.radius - r).abs() < 0.5)
    };
    // Re-recorded 2026-12-16 for the colony/flock/wetAt/alarm-foe fix: this
    // round now ends at 32.55 s with every Rat alive, so there is no Rat corpse
    // to raise. The Boar is still raised with its own brush, which is the
    // keep-its-body proof this test exists for; assertion strength is unchanged.
    assert!(
        raised_from(8),
        "the scene raised no Boar: no risen beast to show"
    );
    assert!(
        raised_from(19),
        "the scene raised no Giant: no risen Giant to show"
    );
}

/// The result card's risen row is photographed from a real, ticked round: the scene
/// runs the risen-beasts field to a winner, so the report the card builds must carry a
/// `Skeleton Boar` row, and the risen animal must still be standing at the finish.
#[test]
fn the_skeleton_boar_scene_reaches_a_result_with_a_risen_boar_row() {
    assert_eq!(
        SnapState::from_str("skeleton-boar"),
        Some(SnapState::SkeletonBoar)
    );
    let s = snap_state(SnapState::SkeletonBoar);
    assert_eq!(s.screen, Screen::Result, "the round never reached the card");
    assert!(s.outcome.is_some(), "no outcome for the card to show");
    let b = s.battle.as_ref().expect("no battle behind the result");
    let boar = crate::sim::defs::index_of("Boar");
    assert!(
        b.world
            .units
            .iter()
            .any(|u| { u.alive && u.undead && u.skeleton && u.risen_from == Some(boar) }),
        "no risen Boar survived to the finished round"
    );

    let report = crate::ui::result::Report::from_battle(b);
    let team = report
        .teams
        .iter()
        .find(|t| t.units().iter().any(|u| u.name.as_ref() == "Skeleton Boar"))
        .expect("no team has a Skeleton Boar row");
    let names: Vec<&str> = team.units().iter().map(|u| u.name.as_ref()).collect();
    if let Some(live) = names.iter().position(|n| *n == "Boar") {
        let risen = names.iter().position(|n| *n == "Skeleton Boar").unwrap();
        assert!(
            live < risen,
            "risen Boar sorted before the live one: {names:?}"
        );
    }
}

#[test]
fn the_result_layout_gate_really_fails_an_unfinished_battle() {
    // An editor/empty state has no result screen, so the gate must refuse it.
    assert!(!layout_result(AppState::new()));
}

#[test]
fn a_finished_team_battle_passes_the_gate() {
    // 2026-12-16: renamed from "normal"; the bundle's watch is team-only
    // (`c3e6031.pretty.js:10446`), so a normal round never reaches the card.
    let mut state = AppState::headless();
    state.editor.team_battle = true;
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 200.0, 420.0, 320.0));
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 860.0, 1080.0, 320.0));
    state.start_battle();
    assert!(run::run_to_result(&mut state, MAX_SIM_FRAMES, true));
    assert!(layout_result(state));
}

#[test]
fn the_demo_flags_parse_to_their_modes() {
    let parse = |args: &[&str]| Launch::parse(args.iter().map(|a| a.to_string()));
    assert_eq!(parse(&[]), Launch::Normal);
    assert_eq!(parse(&["--demo"]), Launch::Demo);
    assert_eq!(parse(&["--demo-play"]), Launch::Play);
    assert_eq!(
        parse(&["--demo-window"]),
        Launch::DemoWindow(DemoScreen::Battle)
    );
    // The `=` form with a screen name is a near miss: exact matches only.
    assert_eq!(parse(&["--demo-window=battle"]), Launch::Normal);
    assert_eq!(
        parse(&["--demo-window=result"]),
        Launch::DemoWindow(DemoScreen::Result)
    );
    // Unrelated Rune flags are not a demo, and the last demo flag wins.
    assert_eq!(parse(&["--snap", "capture.png"]), Launch::Normal);
    assert_eq!(
        parse(&["--demo", "--demo-window=result"]),
        Launch::DemoWindow(DemoScreen::Result)
    );
}

#[test]
fn a_normal_launch_asks_for_no_demo_window() {
    let parse = |args: &[&str]| Launch::parse(args.iter().map(|a| a.to_string()));
    // `main` only overrides the initial state when this is `Some`, so the ordinary app
    // gets exactly the state it always got.
    assert_eq!(parse(&[]).window_screen(), None);
    assert_eq!(parse(&["--demo"]).window_screen(), None);
    // A near miss is the normal app, never a silently different screen.
    assert_eq!(parse(&["--demo-window=bogus"]).window_screen(), None);
}

#[test]
fn the_window_demo_opens_on_the_battle_screen() {
    let mut state = window_state(DemoScreen::Battle);
    assert_eq!(state.screen, Screen::Battle, "not opened on the battle");
    assert!(state.battle.is_some(), "no battle in the demo window");
    assert!(!state.paused, "the battle window opened paused");
    // Unattended: no key or pointer event, yet the same poll the window runs ticks it.
    let mut tx = Tx::default();
    for i in 0..3 {
        run::poll(&mut state, 1.0 / 60.0 * f64::from(i + 1), &mut tx);
    }
    assert!(state.ticks > 0, "the window demo never ticked the sim");
    assert_eq!(state.screen, Screen::Battle);
    let mut rt = Runtime::new(state, app::view, (W, H), Env::default());
    rt.frame(0.0);
    let keys: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    assert!(
        keys.iter().any(|k| k == "battle"),
        "the battle screen did not draw: {keys:?}"
    );
}

#[test]
fn the_window_demo_holds_on_the_result_screen() {
    let state = window_state(DemoScreen::Result);
    assert_eq!(state.screen, Screen::Result, "not held on the result");
    assert!(state.outcome.is_some(), "no outcome to hold");
    let mut rt = Runtime::new(state, app::view, (W, H), Env::default());
    for i in 0..RESULT_FRAMES {
        rt.frame(1.0 / 60.0 * f64::from(i + 1));
    }
    assert_eq!(rt.state.screen, Screen::Result, "the result window moved");
    assert!(
        crate::demo_rows::has_result(&rt.elements()),
        "the result screen did not draw"
    );
}

#[test]
fn both_modes_complete() {
    assert!(one_battle(false));
    assert!(one_battle(true));
}

/// The seeded drawing carries a wall stroke and a tree stroke: the merged-build captures
/// showed neither, so their scale went unchecked.
#[test]
fn the_demo_drawing_places_a_wall_and_a_tree() {
    let state = demo_state(false);
    let brushes: Vec<u32> = state
        .editor
        .drawing
        .strokes
        .iter()
        .map(|s| s.brush)
        .collect();
    assert!(brushes.contains(&22), "no wall stroke: {brushes:?}");
    assert!(brushes.contains(&28), "no tree stroke: {brushes:?}");
}

/// The terrain list the demo battle builds from that drawing holds both kinds.
#[test]
fn the_demo_battle_builds_wall_and_tree_terrain() {
    let state = demo_state(false);
    let b = state.battle.as_ref().expect("the demo started no battle");
    let kinds: Vec<crate::sim::terrain::TerrainKind> =
        b.world.terrains.iter().map(|t| t.kind).collect();
    assert!(
        kinds.contains(&crate::sim::terrain::TerrainKind::Wall),
        "no wall terrain: {kinds:?}"
    );
    assert!(
        kinds.contains(&crate::sim::terrain::TerrainKind::Tree),
        "no tree terrain: {kinds:?}"
    );
}

/// And the snapshot the renderer reads publishes both, so the capture can draw them.
#[test]
fn the_demo_snapshot_publishes_wall_and_tree() {
    let state = demo_state(false);
    let b = state.battle.as_ref().expect("the demo started no battle");
    let mut snap = crate::sim::snapshot::Snapshot::default();
    snap.rebuild(&b.world);
    // `snapshot_rebuild` maps Wall to 0 and Tree to 6.
    let kinds: Vec<u8> = snap.terrains.iter().map(|t| t.kind).collect();
    assert!(kinds.contains(&0), "snapshot has no wall: {kinds:?}");
    assert!(kinds.contains(&6), "snapshot has no tree: {kinds:?}");
}

/// The demo must report the card's rows, not just that a screen exists: a report that was
/// never built would leave `rows=0` while every layout gate still passed.
#[test]
fn a_finished_battle_lays_out_rows_and_both_actions() {
    // 2026-12-16: teams, because a normal round no longer reaches a result.
    let mut state = AppState::headless();
    state.editor.team_battle = true;
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 200.0, 420.0, 320.0));
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 860.0, 1080.0, 320.0));
    state.start_battle();
    assert!(run::run_to_result(&mut state, MAX_SIM_FRAMES, true));
    let rows = layout_rows(state).expect("no laid-out result tree");
    let units = crate::demo_rows::unit_rows(&rows);
    assert!(!units.is_empty(), "the card drew no unit rows");
    for row in &units {
        assert!(!row.name.is_empty(), "{} drew no name", row.key);
        assert!(
            row.counts.contains('\u{2192}'),
            "{} drew no counts",
            row.key
        );
    }
    let acts = crate::demo_rows::actions(&rows);
    assert_eq!(acts.len(), 2, "the card drew {} actions", acts.len());
}

/// The paused team scene: a started team round held mid-fight, so the pill at
/// its team offset, the midline, both labels and the counts all draw together.
#[test]
fn team_paused_scene_is_mid_fight_under_the_team_pill() {
    assert_eq!(
        SnapState::from_str("team-paused"),
        Some(SnapState::TeamPaused)
    );
    let state = snap_state(SnapState::TeamPaused);
    assert!(state.paused, "the scene did not pause");
    let b = state.battle.as_ref().expect("no battle in the scene");
    assert!(matches!(b.mode, Mode::Team), "not a team round");
    assert!(b.started, "still holding, not mid-fight");
    assert!(!b.done, "the round already finished");
    let alive: Vec<_> = b.world.units.iter().filter(|u| u.alive).collect();
    let mid = app::MIDLINE_X;
    assert!(
        alive.iter().any(|u| u.pos.x < mid),
        "no unit left of midline"
    );
    assert!(
        alive.iter().any(|u| u.pos.x > mid),
        "no unit right of midline"
    );
    assert!(
        alive.iter().any(|u| u.pos.x < mid && u.facing.cos() > 0.0),
        "no left unit faces right"
    );
    assert!(
        alive.iter().any(|u| u.pos.x > mid && u.facing.cos() < 0.0),
        "no right unit faces left"
    );
    let rows = crate::ui::dump::dump(state, (W, H));
    for key in ["paused", "midline", "team-red", "team-blue", "counts"] {
        assert!(
            crate::ui::dump::row_with_key(&rows, key).is_some(),
            "missing {key}:\n{rows:#?}"
        );
    }
    for label in ["Red team", "Blue team"] {
        assert!(
            rows.iter().any(|r| r.contains(&format!("text={label}"))),
            "no {label} label drawn"
        );
    }
    let pill = crate::ui::dump::row_with_key(&rows, "paused").expect("paused pill");
    assert_eq!(
        crate::ui::dump::rect_of(pill)[1],
        crate::battle::chrome::PAUSED_TEAMS_Y,
        "pill not at the team offset: {pill}"
    );
    assert!(
        crate::ui::dump::row_with_key(&rows, "start").is_none(),
        "the holding Start button still shows"
    );
}

/// Each palette tab has a capture scene on its own tab, so every brush chip can be
/// photographed against the reference screen for that category.
#[test]
fn palette_scenes_open_their_own_tab() {
    for (name, tab, first) in [
        ("palette-army", 0usize, 0usize),
        ("palette-animals", 1, 8),
        ("palette-mythical", 2, 16),
        ("palette-terrain", 3, 22),
    ] {
        let state = SnapState::from_str(name)
            .map(snap_state)
            .unwrap_or_else(|| panic!("no snap state {name}"));
        assert_eq!(state.editor.tab_index, tab, "{name} opened the wrong tab");
        assert_eq!(
            state.editor.selected_brush, first,
            "{name} did not select the tab's first brush"
        );
        assert_eq!(state.screen, Screen::Editor, "{name} is not the editor");
        assert!(
            state.editor.drawing.strokes.is_empty(),
            "{name} drew on the canvas"
        );
    }
}

/// The bestiary scene: paused after a few seconds, both sides fielding a brush
/// from every category including a wide one, and the view draws one counts row
/// per unit brush fielded.
#[test]
fn bestiary_scene_fields_every_category_on_both_sides() {
    use crate::types::BrushCategory;
    assert_eq!(SnapState::from_str("bestiary"), Some(SnapState::Bestiary));
    let state = snap_state(SnapState::Bestiary);
    assert!(state.paused, "the bestiary scene did not pause");
    assert!(state.ticks > 0, "the bestiary scene never ticked");
    let b = state
        .battle
        .as_ref()
        .expect("no battle in the bestiary scene");
    assert!(!b.done, "the bestiary round already finished");
    let mid = app::MIDLINE_X;
    let cats = [
        BrushCategory::Army,
        BrushCategory::Animals,
        BrushCategory::Mythical,
        BrushCategory::Terrain,
    ];
    for left in [true, false] {
        let brushes: Vec<u32> = state
            .editor
            .drawing
            .strokes
            .iter()
            .filter(|st| {
                let cx = st.points.iter().map(|p| p.x).sum::<f32>() / st.points.len().max(1) as f32;
                (cx < mid) == left
            })
            .map(|st| st.brush)
            .collect();
        for cat in cats {
            assert!(
                brushes.iter().any(|&id| {
                    crate::data::brush_by_id(crate::types::BrushId(id))
                        .is_some_and(|b| b.category == cat)
                }),
                "side left={left} drew no {cat:?} brush: {brushes:?}"
            );
        }
        for wide in [6u32, 12, 20] {
            assert!(
                brushes.contains(&wide),
                "side left={left} drew no wide brush {wide}: {brushes:?}"
            );
        }
        for name in ["Soldier", "Cavalry", "Alligator", "Zombie", "Dragon"] {
            assert!(
                b.world.units.iter().any(|u| {
                    u.alive
                        && crate::sim::defs::UNIT_DEFS[u.def].name == name
                        && (u.pos.x < mid) == left
                }),
                "no living {name} on side left={left}"
            );
        }
    }
    assert!(
        b.world.terrains.iter().any(|t| t.pos.x < mid)
            && b.world.terrains.iter().any(|t| t.pos.x > mid),
        "terrain missing on a side"
    );
    let rows = crate::ui::dump::dump(state, (W, H));
    for key in [
        "paused", "counts", "count-0", "count-6", "count-12", "count-16", "count-20",
    ] {
        assert!(
            crate::ui::dump::row_with_key(&rows, key).is_some(),
            "missing {key}:\n{rows:#?}"
        );
    }
}

/// The kit-field scene: the four transcribed weapons (Grenadier's bomb, Ninja's katana,
/// Mage's staff, Necromancer's skull staff) on the field, a few a side, paused after a
/// few seconds, with one counts row per brush (four rows, inside the panel fold).
#[test]
fn kit_field_scene_fields_the_four_kit_brushes_on_both_sides() {
    assert_eq!(SnapState::from_str("kit-field"), Some(SnapState::KitField));
    let state = snap_state(SnapState::KitField);
    assert!(state.paused, "the kit-field scene did not pause");
    assert!(state.ticks > 0, "the kit-field scene never ticked");
    let b = state
        .battle
        .as_ref()
        .expect("no battle in the kit-field scene");
    assert!(!b.done, "the kit-field round already finished");
    let mid = app::MIDLINE_X;
    for name in ["Grenadier", "Ninja", "Mage", "Necromancer"] {
        for left in [true, false] {
            let on_side: Vec<_> = b
                .world
                .units
                .iter()
                .filter(|u| {
                    u.alive
                        && crate::sim::defs::UNIT_DEFS[u.def].name == name
                        && (u.pos.x < mid) == left
                })
                .collect();
            assert!(
                on_side.len() >= 2,
                "side left={left} fields fewer than two living {name}"
            );
            // Every unit of the brush faces the enemy: right on the left side,
            // left on the right side.
            assert!(
                on_side.iter().all(|u| (u.facing.cos() > 0.0) == left),
                "a living {name} on side left={left} does not face the enemy"
            );
        }
    }
    let rows = crate::ui::dump::dump(state, (W, H));
    for key in [
        "paused", "counts", "count-4", "count-7", "count-18", "count-21",
    ] {
        assert!(
            crate::ui::dump::row_with_key(&rows, key).is_some(),
            "missing {key}:\n{rows:#?}"
        );
    }
}
