//! The wall's stone: courses and joints at the shader's spacing, chips on a damaged edge.

use super::*;
use crate::battle::terrain_detail::{mask, mix};
use crate::battle::terrain_wall_courses::{COURSES, MORTAR, course_lines};
use crate::sim::snapshot::Snapshot;
use rune::shape::Op;

fn wall(hp: f32, radius: f32) -> SnapTerrain {
    SnapTerrain {
        kind: 0,
        pos: Vec2 { x: 400.0, y: 400.0 },
        radius,
        hp,
        ..SnapTerrain::default()
    }
}

fn rendered(hp: f32, radius: f32) -> Shape {
    let snap = Snapshot {
        terrains: vec![wall(hp, radius)],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn strokes(sh: &Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { points, color, .. } => Some((*color, points.clone())),
            _ => None,
        })
        .collect()
}

fn near(a: rune::Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 0.02 && (a.g - b.1).abs() < 0.02 && (a.b - b.2).abs() < 0.02
}

#[test]
fn the_face_is_laid_in_blocks_at_the_shaders_spacing() {
    // A big wall, so several `BLOCK`-long blocks fit across it.
    let loops = mask(BrushId(22), Vec2 { x: 400.0, y: 400.0 }, 80.0);
    let lines = course_lines(&loops);
    let mut vertical_count = 0;
    let mut horizontal = 0;
    for l in &lines {
        let vertical = l.iter().all(|p| (p[0] - l[0][0]).abs() < 0.01);
        let dy = (l[l.len() - 1][1] - l[0][1]).abs();
        if vertical && l.len() > 2 {
            vertical_count += 1;
            // Both courses' joints are whole half-blocks: course 0 on `BLOCK`, course 1 offset
            // half a block (`walls.frag:152` `along = px.x / BLOCK + course * 0.5`).
            let k = l[0][0] / (BLOCK * 0.5);
            assert!(
                (k - k.round()).abs() < 1e-3,
                "a joint at x {} is not a half-block multiple",
                l[0][0]
            );
        } else if !vertical && dy < WALL_FACE_PX && l.len() > 4 {
            horizontal += 1;
            // The horizontal course rides half the face's depth under the ridge.
            for p in l {
                assert!(
                    p[1] >= 400.0,
                    "the course line at y {:.1} left the wall",
                    p[1]
                );
            }
        }
    }
    assert!(
        vertical_count >= 2,
        "only {vertical_count} block joints on a wide wall"
    );
    assert_eq!(
        horizontal,
        COURSES - 1,
        "the face draws one line per course boundary"
    );
    // And the joints reach the drawn shape: a mortar stroke per joint, in the face's darker tone.
    let st = strokes(&rendered(0.0, 40.0));
    let face = (
        WALL_FILL.0 * FACE_DARK,
        WALL_FILL.1 * FACE_DARK,
        WALL_FILL.2 * FACE_DARK,
    );
    let mortar = (face.0 * MORTAR, face.1 * MORTAR, face.2 * MORTAR);
    assert!(
        st.iter().any(|(c, _)| near(*c, mortar)),
        "the drawn wall carries no mortar joint"
    );
}

#[test]
fn the_top_is_laid_in_flagstones() {
    // The flagstone net is a Voronoi of `FLAG` cells: a big square of `4 * FLAG` a side holds
    // roughly `4 * 4 * 2` edges, never none and never a hairline grid.
    let square = vec![vec![
        [0.0, 0.0],
        [4.0 * FLAG, 0.0],
        [4.0 * FLAG, 4.0 * FLAG],
        [0.0, 4.0 * FLAG],
    ]];
    let edges = super::voronoi_edges(&square, FLAG);
    assert!(
        edges.len() >= 8 && edges.len() <= 80,
        "16 flagstone cells drew {} edges",
        edges.len()
    );
    // Every edge is a real net edge, so its ends sit inside one cell of their shared pair.
    for (_, e) in &edges {
        for p in e {
            assert!(
                p[0] >= -1.0 && p[0] <= 4.0 * FLAG + 1.0,
                "a flagstone edge left the square"
            );
        }
    }
}

#[test]
fn a_damaged_wall_shows_chips() {
    // The mask's green channel is the damage, read here from the remaining `hp`: an intact wall's
    // top is the mask plus its two end-taper cuts, a half-ruined one is bitten all round its edge.
    let top_contours = |hp: f32| -> usize {
        let sh = rendered(hp, 40.0);
        let mut fills = 0;
        for op in sh.ops.iter() {
            let contours = match op {
                Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
                    contours
                }
                _ => continue,
            };
            fills += 1;
            if fills == 3 {
                return contours.len();
            }
        }
        0
    };
    let whole = top_contours(0.0);
    let hurt = top_contours(0.5);
    assert_eq!(
        whole, 3,
        "an intact wall's top is its mask plus the two end cuts"
    );
    assert!(
        hurt > whole,
        "a damaged wall drew {hurt} contours, not more than {whole}"
    );
    // And the crack net shows on it: the ink-mixed edges, none on the intact wall.
    let top = (
        WALL_FILL.0 * TOP_LIGHT,
        WALL_FILL.1 * TOP_LIGHT,
        WALL_FILL.2 * TOP_LIGHT,
    );
    let crack = mix(top, (0.114, 0.102, 0.133), 0.85);
    let has_crack = |hp: f32| {
        strokes(&rendered(hp, 40.0))
            .iter()
            .any(|(c, _)| near(*c, crack))
    };
    assert!(!has_crack(0.0), "an intact wall drew cracks");
    assert!(has_crack(0.5), "a damaged wall drew no crack net");
}
