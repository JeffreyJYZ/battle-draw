//! Trees vs the team counts panel: the panel is opaque and drawn after the canvas,
//! so canvas terrain may pass under it. This pins that relationship with real builders.

use super::*;
use crate::battle::field;
use crate::battle::hud::set_expanded;
use crate::sim::snapshot::Snapshot;
use crate::types::Vec2;
use rune::Color;
use rune::shape::Op;

fn tree_color() -> Color {
    let (r, g, b) = crate::battle::ground::terrain_color(crate::sim::terrain::TerrainKind::Tree);
    Color { r, g, b, a: 1.0 }
}

fn terrain_tree_extent(snap: &Snapshot) -> (f32, f32, f32, f32) {
    // (min_x, max_y, ...) bottom-left extent of painted tree fills.
    let sh = field::shape(snap, &[], 1280.0, 720.0);
    let leaf = tree_color();
    let bark = Color {
        r: 0.45,
        g: 0.31,
        b: 0.2,
        a: 1.0,
    };
    let mut x0 = f32::MAX;
    let mut x1 = f32::MIN;
    let mut y0 = f32::MAX;
    let mut y1 = f32::MIN;
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
        {
            let is_tree = (color.r - leaf.r).abs() < 1e-2 && (color.g - leaf.g).abs() < 1e-2
                || (color.r - bark.r).abs() < 1e-2 && (color.g - bark.g).abs() < 1e-2;
            if !is_tree {
                continue;
            }
            for p in contours.iter().flatten() {
                x0 = x0.min(p[0]);
                x1 = x1.max(p[0]);
                y0 = y0.min(p[1]);
                y1 = y1.max(p[1]);
            }
        }
    }
    (x0, y0, x1, y1)
}

fn render_team_panel(rows: &[(u32, u32, u32)]) -> Vec<rune::ElementInfo> {
    thread_local! {
        static ROWS: std::cell::RefCell<Vec<(u32, u32, u32)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    // reuse a simple host via counts_panel_teams directly is not possible without cx; use Runtime
    ROWS.with(|r| *r.borrow_mut() = rows.to_vec());
    fn host(_s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> rune::El {
        let rows = ROWS.with(|r| r.borrow().clone());
        let mut col = rune::col().key("counts-host").w_full().h_full();
        col = col.child(counts_panel_teams(&rows, cx.window_size()));
        col
    }
    let mut rt = rune::Runtime::new(
        crate::app::AppState::headless(),
        host,
        (1280.0, 720.0),
        rune::Env::default(),
    );
    rt.frame(0.0);
    rt.elements()
}

#[test]
fn trees_stop_above_the_team_panel_or_pass_under_it() {
    set_expanded(false);
    // A tree prop in the bottom-left of a 1280x720 field.
    let mut snap = Snapshot::default();
    snap.terrains.push(crate::sim::snapshot::SnapTerrain {
        kind: 6,
        pos: Vec2 { x: 200.0, y: 600.0 },
        radius: 5.5,
        ..crate::sim::snapshot::SnapTerrain::default()
    });
    let (_tx0, _ty0, _tx1, tree_bottom) = terrain_tree_extent(&snap);

    let els = render_team_panel(&[(0, 14, 14), (2, 9, 9)]);
    let panel = els
        .iter()
        .find(|e| e.key.as_deref() == Some("counts"))
        .expect("panel drew")
        .rect;
    // Either the trees keep a margin above the panel's top edge, or the panel (drawn
    // after the canvas, opaque fill) covers whatever terrain sits beneath it. Pin the
    // current relationship: trees do not extend below the panel's top edge by more than
    // the panel's own inset; if they did, the panel's fill would be the thing hiding them.
    assert!(
        tree_bottom.is_finite() && tree_bottom > 0.0,
        "no tree fill was painted; extent {tree_bottom}"
    );
    assert!(
        tree_bottom <= panel[1] + 1.0,
        "tree extent bottom {tree_bottom:.2} sits below panel top {panel_top:.2}",
        panel_top = panel[1]
    );
}
