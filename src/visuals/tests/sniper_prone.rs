//! The prone Sniper: one connected body, the same body in every frame, no other brush moved.
//! The far prone boot used to march as a detached body loop (loose `feet` ellipses matched no
//! accent); `tools/geom/poses.ts` now joins it with legs and boot layers. Prone beside upright
//! in one frame is state (`stance.prone`), not paint variance, so same-state paint is held here.

use crate::types::Vec2;
use crate::visuals::tests::data::rows;
use rune::shape::Op;

const SNIPER: u32 = 2;
const QUAD: f32 = 48.0;
/// Grid pitch in points; every feet position below is a multiple of it.
const STEP: f32 = 0.75;
/// Cells each way from the feet (±3 body radii: past rifle tip and trailing boots).
const HALF: i32 = 32;

fn draw(pose: crate::visuals::Pose, feet: Vec2, facing: f32) -> rune::Shape {
    let mut sh = rune::Shape::new();
    crate::visuals::draw_unit_pose(
        &mut sh,
        crate::types::BrushId(SNIPER),
        pose,
        feet,
        facing,
        QUAD,
        (0.5, 0.45, 0.3),
        crate::visuals::Step::Left,
        crate::visuals::Motion::REST,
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

/// Painted ink of one draw on a feet-anchored grid: `(width, height, 4-connected bodies)`.
fn ink(pose: crate::visuals::Pose, feet: Vec2, facing: f32) -> (f32, f32, usize) {
    let fills = fill_contours(&draw(pose, feet, facing));
    let n = (2 * HALF + 1) as usize;
    let mut cells = vec![false; n * n];
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for gy in -HALF..=HALF {
        for gx in -HALF..=HALF {
            let (x, y) = (feet.x + gx as f32 * STEP, feet.y + gy as f32 * STEP);
            if fills.iter().any(|f| inside(f, x, y)) {
                cells[(gy + HALF) as usize * n + (gx + HALF) as usize] = true;
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    assert!(x1 >= x0, "nothing painted");
    (x1 - x0, y1 - y0, bodies(&cells, n))
}

fn bodies(cells: &[bool], n: usize) -> usize {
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
fn a_prone_sniper_is_one_connected_body() {
    for facing in [0.0, std::f32::consts::PI] {
        let feet = Vec2 { x: 384.0, y: 384.0 };
        let (w, h, bodies) = ink(crate::visuals::Pose::Prone, feet, facing);
        assert_eq!(
            bodies, 1,
            "facing {facing}: prone ink is {bodies} bodies, the trailing boot is detached"
        );
        assert!(
            w > h * 1.5,
            "facing {facing}: prone ink {w:.1}x{h:.1} does not lie along the ground"
        );
    }
}

#[test]
fn prone_boots_are_boot_layers_and_the_body_is_one_loop() {
    let layers =
        crate::visuals::layers_pose(crate::visuals::BrushId(SNIPER), crate::visuals::Pose::Prone);
    let tags: Vec<&str> = layers.iter().map(|l| l.tag).collect();
    assert!(
        tags.contains(&"foot.0") && tags.contains(&"foot.1"),
        "prone layers {tags:?} carry no boot layers"
    );
    let body = layers
        .iter()
        .find(|l| l.tag == "body")
        .expect("a body layer");
    assert_eq!(
        body.loops.len(),
        1,
        "the prone body layer marched {} loops, one is the detached ball",
        body.loops.len()
    );
    let prone = crate::visuals::silhouette_pose(
        crate::visuals::BrushId(SNIPER),
        crate::visuals::Pose::Prone,
    );
    let outer = prone.iter().filter(|l| !l.hole).count();
    assert_eq!(outer, 1, "the prone silhouette has {outer} outer loops");
}

#[test]
fn same_state_snipers_paint_equal_bounds() {
    let spots = [(384.0, 384.0), (512.25, 384.0), (384.0, 512.25)].map(|(x, y)| Vec2 { x, y });
    for pose in [crate::visuals::Pose::Prone, crate::visuals::Pose::Rest] {
        let mut first: Option<(f32, f32)> = None;
        for feet in spots {
            for facing in [0.0, std::f32::consts::PI] {
                let (w, h, _) = ink(pose, feet, facing);
                match first {
                    None => first = Some((w, h)),
                    Some((fw, fh)) => {
                        assert!(
                            (w - fw).abs() <= STEP && (h - fh).abs() <= STEP,
                            "{pose:?} at {feet:?} facing {facing}: {w:.2}x{h:.2}, want {fw:.2}x{fh:.2}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn one_brush_per_category_is_unchanged() {
    // Pinned rest areas: only the Sniper's prone pose changed, so a moved pin moved another brush.
    // Soldier and Sniper pins include the 2026-12-13 rifle arm, which does protrude.
    for (name, area) in [
        ("Soldier", 4.5345f32), // arm taper 0.17x0.115 -> 0.24x0.17, 2026-12-14
        ("Sniper", 4.8454),     // arm taper 0.17x0.115 -> 0.24x0.17, 2026-12-14
        ("Boar", 3.7676),
        ("Zombie", 4.4438),
        ("Wall", 2.4905),
    ] {
        let row = rows().into_iter().find(|r| r.name == name).expect(name);
        assert!(
            (row.area - area).abs() < 0.002,
            "{name} rest area {} was {area}",
            row.area
        );
    }
}
