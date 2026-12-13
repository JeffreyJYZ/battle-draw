//! Battle HUD: the per-unit counts panel, as the reference draws it at bottom left.
//!
//! REPORT.md §1 lists a bottom-left counts panel showing per-unit counts, folding surplus
//! rows into `+N more`. The reference's own fps/stats block (`#stats`) is debug-only and
//! hidden unless asked for, so nothing numeric beyond those counts is drawn.

use crate::data::BRUSHES;
use crate::sim::snapshot::Snapshot;
use crate::types::BrushId;
use crate::ui::chip;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, canvas, col, row, text};
use std::cell::Cell;

/// Rows the counts panel shows before folding the rest into `+N more` (reference: 7).
pub const MAX_ROWS: usize = 7;

// The reference keeps `expanded` as component data (`1ba73cf.js` `UnitCounts`:
// `data(){return{…,expanded:!1}}`, `computed:{listed(){return this.expanded?this.order:…}}`).
// The port builds its view from `AppState`, whose editor fields belong to another lane and
// whose `src/app.rs` is owned elsewhere, so the one transient flag these two surfaces need
// lives here, beside the only code that reads it. Thread-local, not process-wide: a test
// thread and the live window each get their own toggle, so parallel tests cannot flip each
// other's panel.
thread_local! {
    static EXPANDED: Cell<bool> = const { Cell::new(false) };
}

/// Whether the counts panel is showing every brush rather than the first [`MAX_ROWS`].
pub fn expanded() -> bool {
    EXPANDED.with(Cell::get)
}

/// Sets the expanded state. Scene builders call it to photograph the panel folded and
/// expanded; tests use it to start from a known collapse.
pub fn set_expanded(value: bool) {
    EXPANDED.with(|cell| cell.set(value));
}

fn toggle_expanded() {
    EXPANDED.with(|cell| cell.set(!cell.get()));
}

/// Distance the panel keeps from the window's left and bottom edges (reference: 14).
pub const PANEL_INSET: f32 = 14.0;
/// One count row's height.
const ROW_H: f32 = 20.0;
/// Side of the brush sprite drawn at the head of a count row.
const SPRITE: f32 = 18.0;

/// Alive units per brush, in first-appearance order in the snapshot's unit list — the order the
/// units entered the drawing — never by count. Sorting by count swapped two rows mid-battle
/// whenever their numbers crossed, so a player tracking one brush ended up reading the other's
/// line. Rank comes from each brush's first unit in the list whether that unit lives or not
/// (dead units stay in the list), so a brush whose earliest unit dies keeps its place; brush id
/// breaks any tie, which makes the order total and deterministic for a given snapshot.
pub fn counts(snap: &Snapshot) -> Vec<(u32, u32)> {
    let mut per: Vec<(u32, u32, usize)> = Vec::new();
    for (at, u) in snap.units.iter().enumerate() {
        let id = u.brush.0;
        match per.iter_mut().find(|(b, _, _)| *b == id) {
            Some((_, n, _)) => {
                if u.alive {
                    *n += 1;
                }
            }
            None => per.push((id, u32::from(u.alive), at)),
        }
    }
    per.retain(|(_, n, _)| *n > 0);
    per.sort_by(|a, b| a.2.cmp(&b.2).then(a.0.cmp(&b.0)));
    per.into_iter().map(|(brush, n, _)| (brush, n)).collect()
}

/// Panel height for `rows` rows, capped at [`MAX_ROWS`].
pub fn panel_height(rows: usize) -> f32 {
    rows.min(MAX_ROWS) as f32 * ROW_H + 12.0
}

/// The bottom-left counts panel.
pub fn counts_panel(snap: &Snapshot, viewport: (f32, f32)) -> El {
    counts_panel_with(counts(snap).as_slice(), viewport)
}

/// The bottom-left counts panel, built from an already-computed per-brush count list
/// (brush id, count) in the caller's order. The battle passes [`counts`], whose order is
/// first appearance and never depends on the live numbers, so rows cannot swap places
/// mid-battle. Also used by the editor, whose counts come from the drawing's strokes
/// rather than a live snapshot.
pub fn counts_panel_with(counts: &[(u32, u32)], _viewport: (f32, f32)) -> El {
    let p = t::palette();
    let all = counts;
    let open = expanded();
    let listed = if open {
        all.len()
    } else {
        all.len().min(MAX_ROWS)
    };
    // The reference pins the panel by its bottom edge (`#counts{left:14px;bottom:14px}`,
    // `1ba73cf.js`), so its height comes from its content and the bottom stays put however
    // many rows it lists. Pinning both edges is what keeps that true: a top computed from the
    // row count under-measures the `+N more` control and pushed the panel 5 points past the
    // window edge once eight brush types were drawn.
    let mut panel = col()
        .key("counts")
        .role("status")
        .label("Units on the field")
        .pin(Some(PANEL_INSET), None, None, Some(PANEL_INSET))
        .gap(2.0)
        .px(6.0)
        .py(6.0)
        .radius(10.0)
        .fill(p.panel)
        .border(1.0, p.hairline);
    for (id, n) in all.iter().take(listed) {
        panel = panel.child(count_row(*id, *n, p.ink, p.ink_muted));
    }
    if all.len() > MAX_ROWS {
        // `button.count-more` (`1ba73cf.js` `UnitCounts`): `click` flips `expanded`, the label
        // reads `Show less` while it is open, and `.count-more` carries `cursor:pointer`.
        let label = if open {
            "Show less".to_string()
        } else {
            format!("+{} more", all.len() - MAX_ROWS)
        };
        panel = panel.child(
            text(label.clone())
                .key("count-more")
                .role("button")
                .label(label)
                .px(6.0)
                .py(2.0)
                .radius(6.0)
                .cursor(Cursor::Pointer)
                .font(t::display(12.0, 500.0))
                .color(p.ink_muted)
                .on_press(|_: &mut crate::app::AppState| toggle_expanded()),
        );
    }
    panel
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_for(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_from_counts(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_counts(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

fn count_row(brush: u32, n: u32, ink: Color, muted: Color) -> El {
    let mut r = row().key(format!("count-{brush}")).center_y().gap(6.0);
    if let Some(b) = crate::data::brush_by_id(BrushId(brush)) {
        r = r.child(
            canvas(chip::sprite_shape(b, SPRITE))
                .key("count-sprite")
                .size(SPRITE, SPRITE),
        );
    }
    r.child(
        text(n.to_string())
            .key("count-n")
            .font(t::display(12.0, 700.0))
            .color(ink),
    )
    .child(
        text(brush_name(brush))
            .key("count-name")
            .font(t::display(12.0, 500.0))
            .color(muted),
    )
}

/// The sprite a count row draws for `brush`, if the brush is known. Exposed so a test can check
/// that a row carries its brush's art and that two brushes differ.
pub fn row_sprite(brush: u32) -> Option<rune::Shape> {
    crate::data::brush_by_id(BrushId(brush)).map(|b| chip::sprite_shape(b, SPRITE))
}

fn brush_name(id: u32) -> &'static str {
    BRUSHES.get(id as usize).map(|b| b.name).unwrap_or("unit")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::snapshot::SnapUnit;
    use crate::types::{BrushId, Vec2};

    fn unit(brush: u32, alive: bool) -> SnapUnit {
        SnapUnit {
            pos: Vec2 { x: 0.0, y: 0.0 },
            z: 0.0,
            facing: 0.0,
            hp_ratio: 1.0,
            team: 0,
            alive,
            brush: BrushId(brush),
            phase: 0.0,
            state: 0,
            morale: 1.0,
            plague: false,
            bravery: 1.0,
            radius: 8.63,
            color: crate::data::BRUSHES[brush as usize].color,
            pose: crate::sim::pose::POSE_REST,
            pose_variant: 0,
        }
    }

    #[test]
    fn counts_group_by_brush_and_skip_the_dead() {
        let mut snap = Snapshot::default();
        snap.units = vec![unit(0, true), unit(0, true), unit(2, true), unit(2, false)];
        assert_eq!(counts(&snap), vec![(0, 2), (2, 1)]);
    }

    fn snap_of(spec: &[(u32, bool)]) -> Snapshot {
        let mut snap = Snapshot::default();
        snap.units = spec
            .iter()
            .map(|&(brush, alive)| unit(brush, alive))
            .collect();
        snap
    }

    /// Brush 2 entered the drawing before brush 0, so its row leads even though its id is
    /// higher, and it keeps leading after its count falls below brush 0's: the order is
    /// first appearance, and each number stays with its own brush through the crossing.
    #[test]
    fn counts_keep_first_appearance_order_when_the_counts_cross() {
        let mut units: Vec<(u32, bool)> = (0..28).map(|_| (2, true)).collect();
        units.extend((0..18).map(|_| (0, true)));
        assert_eq!(counts(&snap_of(&units)), vec![(2, 28), (0, 18)]);

        for entry in units.iter_mut().take(11) {
            entry.1 = false;
        }
        assert_eq!(counts(&snap_of(&units)), vec![(2, 17), (0, 18)]);
    }

    /// Rank comes from the first unit of a brush in the list, dead or alive, so a brush
    /// whose earliest unit died does not drop behind a brush drawn after it.
    #[test]
    fn counts_rank_comes_from_first_appearance_even_when_that_unit_is_dead() {
        let snap = snap_of(&[(2, false), (0, true), (2, true)]);
        assert_eq!(counts(&snap), vec![(2, 1), (0, 1)]);
    }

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
        let mut rt =
            rune::Runtime::new(s, battle_counts_host, (1280.0, 720.0), rune::Env::default());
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

    #[test]
    fn the_panel_grows_with_rows_and_stops_at_the_cap() {
        assert!(panel_height(2) < panel_height(5));
        assert_eq!(panel_height(MAX_ROWS), panel_height(MAX_ROWS + 9));
    }

    /// A state whose drawing spawns eight distinct brush types, so the panel lists seven
    /// rows and a `+N more` control without it.
    fn eight_brush_state() -> crate::app::AppState {
        let mut s = crate::app::AppState::headless();
        for brush in 0..8u32 {
            let y = 260.0 + brush as f32 * 24.0;
            let mut stroke = crate::app::stroke(brush, 120.0, 520.0, y);
            stroke.width = 20.0;
            s.editor.drawing.strokes.push(stroke);
        }
        assert_eq!(s.unit_counts().len(), 8, "fixture must spawn eight types");
        s
    }

    /// The counts panel alone in a full-size parent, as the app renders it, so the rects read
    /// back below are the panel's and not the chrome's around it. The runtime sizes a view's
    /// root to the window, so the panel must be a child or the root stretch would mask its
    /// own sizing.
    fn counts_only(s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
        let counts = s.unit_counts();
        col()
            .key("counts-host")
            .w_full()
            .h_full()
            .child(counts_panel_with(counts.as_slice(), cx.window_size()))
    }

    /// The bottom edge is the reference's fixed 14 points (`#counts{bottom:14px}`), so the
    /// panel must grow upward and stay inside the window however many rows it lists. The
    /// element rect is the border box, so `y + h` includes the bottom border.
    #[test]
    fn the_panel_bottom_stays_inside_the_window_folded_and_expanded() {
        for (w, h) in [(1280.0, 720.0), (1024.0, 640.0), (1600.0, 900.0)] {
            for open in [false, true] {
                set_expanded(open);
                let mut rt = rune::Runtime::new(
                    eight_brush_state(),
                    counts_only,
                    (w, h),
                    rune::Env::default(),
                );
                rt.frame(0.0);
                let els = rt.elements();
                let panel = els
                    .iter()
                    .find(|e| e.key.as_deref() == Some("counts"))
                    .expect("the panel drew");
                let [_, py, _, ph] = panel.rect;
                assert!(
                    (py + ph - (h - PANEL_INSET)).abs() <= 0.5,
                    "{}x{} expanded {open}: panel bottom {} not the {} inset",
                    w,
                    h,
                    py + ph,
                    h - PANEL_INSET
                );
                for e in &els {
                    let [x, y, ew, eh] = e.rect;
                    assert!(
                        x >= -0.5 && y >= -0.5 && x + ew <= w + 0.5 && y + eh <= h + 0.5,
                        "{}x{} expanded {open}: {:?} rect {:?} leaves the window",
                        w,
                        h,
                        e.key,
                        e.rect
                    );
                }
            }
        }
        set_expanded(false);
    }

    #[test]
    fn every_count_row_carries_its_brush_sprite() {
        for id in [0u32, 2, 22] {
            let sh = row_sprite(id).expect("known brush");
            assert!(!sh.is_empty(), "brush {id} drew nothing");
        }
        // Two different brushes produce two different sprites.
        let a = row_sprite(0).unwrap();
        let b = row_sprite(2).unwrap();
        assert_ne!(a.ops, b.ops, "brushes 0 and 2 share one sprite");

        // Rendered rows each carry a sprite image child keyed count-sprite.
        use crate::ui::dump;
        let mut s = crate::app::AppState::new();
        s.editor.drawing.strokes.push(crate::types::Stroke {
            points: vec![
                crate::types::Vec2 { x: 100.0, y: 400.0 },
                crate::types::Vec2 { x: 500.0, y: 400.0 },
            ],
            width: 12.0,
            brush: 0,
        });
        s.editor.drawing.strokes.push(crate::types::Stroke {
            points: vec![
                crate::types::Vec2 { x: 100.0, y: 500.0 },
                crate::types::Vec2 { x: 500.0, y: 500.0 },
            ],
            width: 12.0,
            brush: 2,
        });
        s.start_battle();
        let rows = dump::dump(s, (1280.0, 720.0));
        let sprites: Vec<&String> = rows
            .iter()
            .filter(|r| r.trim_start().starts_with("count-sprite"))
            .collect();
        assert!(
            sprites.len() >= 2,
            "expected a sprite per row, got {}",
            sprites.len()
        );
    }
}
