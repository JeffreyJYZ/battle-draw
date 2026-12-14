//! Standing beans: the boots join the body, in boot colour, and nothing else moved.
//! `beanFeet`'s ellipses (r (0.33, 0.2) at (±0.42, -0.18)) only just kiss the body ellipse, so
//! the boots floated as separate islands under every upright bean. `layers.ts` now marches
//! each boot with a leg taper into the body, inside the boot's own layer.

use super::layers_fixture::{layers_of, row, same, t3};
use crate::types::Vec2;
use crate::visuals::tests::data::{idx, rows};
use rune::shape::Op;

const QUAD: f32 = 48.0;
/// Grid pitch in points; every feet position below is a multiple of it.
const STEP: f32 = 0.75;
/// Cells each way from the feet (±3 body radii covers hat, staff and boots).
const HALF: i32 = 32;
/// `FEET` (`u_palette`, `accents.ts`): every bean's boot colour.
const FEET: (f32, f32, f32) = (0.165, 0.153, 0.188);

fn draw(brush: u32, feet: Vec2, facing: f32) -> rune::Shape {
    draw_moved(
        brush,
        feet,
        facing,
        crate::visuals::Step::Left,
        crate::visuals::Motion::REST,
    )
}

fn draw_moved(
    brush: u32,
    feet: Vec2,
    facing: f32,
    step: crate::visuals::Step,
    m: crate::visuals::Motion,
) -> rune::Shape {
    let mut sh = rune::Shape::new();
    crate::visuals::draw_unit_pose(
        &mut sh,
        crate::visuals::BrushId(brush),
        crate::visuals::Pose::Rest,
        feet,
        facing,
        QUAD,
        (0.5, 0.45, 0.3),
        step,
        m,
    );
    sh
}

fn fill_contours(sh: &rune::Shape) -> Vec<Vec<Vec<[f32; 2]>>> {
    let mut out = Vec::new();
    for op in sh.ops.iter().skip(1) {
        match op {
            Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
                out.push(contours.clone())
            }
            _ => {}
        }
    }
    out
}

fn inside(contours: &[Vec<[f32; 2]>], x: f32, y: f32) -> bool {
    let mut odd = false;
    for c in contours {
        for i in 0..c.len() {
            let a = c[i];
            let b = c[(i + 1) % c.len()];
            if (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
                odd = !odd;
            }
        }
    }
    odd
}

/// 4-connected bodies in the painted ink on a feet-anchored grid.
fn bodies(
    brush: u32,
    feet: Vec2,
    facing: f32,
    step: crate::visuals::Step,
    m: crate::visuals::Motion,
) -> usize {
    let fills = fill_contours(&draw_moved(brush, feet, facing, step, m));
    let n = (2 * HALF + 1) as usize;
    let mut cells = vec![false; n * n];
    for gy in -HALF..=HALF {
        for gx in -HALF..=HALF {
            let (x, y) = (feet.x + gx as f32 * STEP, feet.y + gy as f32 * STEP);
            if fills.iter().any(|f| inside(f, x, y)) {
                cells[(gy + HALF) as usize * n + (gx + HALF) as usize] = true;
            }
        }
    }
    let mut seen = vec![false; cells.len()];
    let mut count = 0;
    for start in 0..cells.len() {
        if !cells[start] || seen[start] {
            continue;
        }
        count += 1;
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(c) = stack.pop() {
            let (x, y) = (c % n, c / n);
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx as usize >= n || ny as usize >= n {
                    continue;
                }
                let k = ny as usize * n + nx as usize;
                if cells[k] && !seen[k] {
                    seen[k] = true;
                    stack.push(k);
                }
            }
        }
    }
    count
}

#[test]
fn a_standing_unit_is_one_connected_body() {
    // No "Warrior" brush exists in the catalogue: Roman is the standing warrior bean.
    for name in ["Soldier", "Sniper", "Roman", "Mage"] {
        let brush = idx(name) as u32;
        for facing in [0.0, std::f32::consts::PI] {
            let feet = Vec2 { x: 384.0, y: 384.0 };
            assert_eq!(
                bodies(
                    brush,
                    feet,
                    facing,
                    crate::visuals::Step::Left,
                    crate::visuals::Motion::REST
                ),
                1,
                "{name} facing {facing}: standing ink is not one body, a boot floats"
            );
        }
    }
}

#[test]
fn a_striding_soldier_is_one_connected_body() {
    // At full stride the feet sit ±0.75 out from their rest centres; the leg taper rides with
    // its foot and its hip stays inside the body, so the ink never splits at any phase.
    let brush = idx("Soldier") as u32;
    let feet = Vec2 { x: 384.0, y: 384.0 };
    let walking = crate::visuals::Motion {
        stride: 1.0,
        ..crate::visuals::Motion::REST
    };
    for phase in [0.0f32, std::f32::consts::PI, 0.7, 2.0, 4.0] {
        let step = crate::visuals::Step::of_phase(phase);
        assert_eq!(
            bodies(brush, feet, 0.0, step, walking),
            1,
            "Soldier at phase {phase}: striding ink split, a boot floats"
        );
    }
}

#[test]
fn standing_boots_keep_their_colour() {
    for name in ["Soldier", "Sniper"] {
        let r = row(name);
        for tag in ["foot.0", "foot.1"] {
            let layer = layers_of(&r, tag)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("{name} has no {tag} layer"));
            assert!(
                same(t3(layer.accent), FEET),
                "{name} {tag} accent {:?} is not FEET {FEET:?}",
                layer.accent
            );
            // One marched loop, reaching up into the body (the leg taper, hip at (0, -1.0)).
            assert_eq!(
                layer.loops.len(),
                1,
                "{name} {tag} marched {} loops",
                layer.loops.len()
            );
            let top = layer.loops[0]
                .pts
                .iter()
                .map(|p| p[1])
                .fold(f32::MAX, f32::min);
            assert!(
                top <= -1.0,
                "{name} {tag} loop top {top} never enters the body (hip (0, -1.0))"
            );
        }
    }
    // The painted boot ink is filled in FEET at each boot's centre.
    let brush = idx("Soldier") as u32;
    let feet = Vec2 { x: 384.0, y: 384.0 };
    let sh = draw(brush, feet, 0.0);
    let radius = QUAD / 6.0;
    for cx in [-0.42f32, 0.42] {
        let (x, y) = (feet.x + cx * radius, feet.y - 0.18 * radius);
        let painted = sh.ops.iter().skip(1).any(|op| {
            matches!(op, Op::FillCompound { contours, color, .. }
				if same((color.r, color.g, color.b), FEET) && inside(contours, x, y))
        });
        assert!(painted, "no FEET-coloured fill at boot centre ({x}, {y})");
    }
}

#[test]
fn standing_feet_leave_rest_areas_unchanged() {
    // The join rides inside the boot layers; the rest silhouettes (entry loops) do not move.
    // Soldier and Sniper pins include the 2026-12-13 rifle arm, which does protrude.
    for (name, area) in [
        ("Soldier", 4.5345f32), // arm taper 0.17x0.115 -> 0.24x0.17, 2026-12-14
        ("Sniper", 4.8454),     // arm taper 0.17x0.115 -> 0.24x0.17, 2026-12-14
        ("Roman", 5.5386),
        ("Mage", 5.4515), // arm taper 0.17x0.115 -> 0.24x0.17, 2026-12-14
    ] {
        let r = rows().into_iter().find(|r| r.name == name).expect(name);
        assert!(
            (r.area - area).abs() < 0.002,
            "{name} rest area {} was {area}",
            r.area
        );
    }
}
