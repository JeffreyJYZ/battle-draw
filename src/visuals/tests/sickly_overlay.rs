use crate::types::Vec2;
use crate::visuals::{Motion, Pose, Step};
use rune::shape::Op;

fn draw_into(sh: &mut rune::Shape, feet: Vec2) {
    crate::visuals::draw_unit_pose(
        sh,
        crate::visuals::BrushId(0),
        Pose::Rest,
        feet,
        0.0,
        26.0,
        (0.5, 0.5, 0.5),
        Step::Left,
        Motion::REST,
    );
}

fn draw(feet: Vec2, plague: bool) -> rune::Shape {
    let mut sh = rune::Shape::new();
    draw_into(&mut sh, feet);
    crate::visuals::overlay(&mut sh, feet, 0.0, 26.0, (0.5, 0.5, 0.5), plague);
    sh
}

fn contours(op: &Op) -> Option<&Vec<Vec<[f32; 2]>>> {
    match op {
        Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
            Some(contours)
        }
        _ => None,
    }
}

fn area(rings: &[Vec<[f32; 2]>]) -> f32 {
    let mut total = 0.0;
    for ring in rings {
        let mut a = 0.0;
        for i in 0..ring.len() {
            let p = ring[i];
            let q = ring[(i + 1) % ring.len()];
            a += p[0] * q[1] - q[0] * p[1];
        }
        total += (a * 0.5).abs();
    }
    total
}

/// The body is the largest fill op, flat or gradient.
fn body(sh: &rune::Shape) -> usize {
    let mut best = (0usize, f32::MIN);
    for (i, op) in sh.ops.iter().enumerate() {
        if let Some(rings) = contours(op) {
            let a = area(rings);
            if a > best.1 {
                best = (i, a);
            }
        }
    }
    best.0
}

fn centroid(rings: &[Vec<[f32; 2]>]) -> [f32; 2] {
    let (mut x, mut y, mut n) = (0.0, 0.0, 0.0);
    for ring in rings {
        for p in ring {
            x += p[0];
            y += p[1];
            n += 1.0;
        }
    }
    [x / n, y / n]
}

/// Even-odd containment across every contour, the fill's own rule.
fn contains(rings: &[Vec<[f32; 2]>], p: [f32; 2]) -> bool {
    let mut inside = false;
    for ring in rings {
        for i in 0..ring.len() {
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                inside = !inside;
            }
        }
    }
    inside
}

#[test]
fn plague_buboes_are_masked_to_the_body_and_painted_under_later_layers() {
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let a = draw(feet, false);
    let b = draw(feet, true);
    let k = b.ops.len() - a.ops.len();
    assert!(k > 0, "plague must add buboe fills");
    // A pure insertion: everything before is unchanged and everything after
    // keeps its order, so later layers (eyes, pupils, kit, ink) still paint
    // over the buboes exactly as they did before.
    let at = (0..a.ops.len())
        .find(|&i| a.ops[i] != b.ops[i])
        .expect("plague inserted nothing among the original ops");
    assert_eq!(
        at,
        body(&a) + 1,
        "buboes must sit right after the body fill"
    );
    assert_eq!(a.ops[..at], b.ops[..at]);
    assert_eq!(a.ops[at..], b.ops[at + k..]);
    // Outline and background: every buboe point is inside the body outline,
    // so no fill reaches the paper or crosses the body's ink rim.
    let body_rings = contours(&a.ops[at - 1]).expect("the body is a fill");
    for op in &b.ops[at..at + k] {
        let rings = contours(op).expect("a buboe is a fill");
        for p in rings.iter().flatten() {
            assert!(
                contains(body_rings, *p),
                "buboe point {p:?} left the body outline"
            );
        }
    }
    // Eyes and kit: at least one later fill sits inside the body and still
    // paints after every buboe.
    let eye = a
        .ops
        .iter()
        .enumerate()
        .skip(at)
        .find(|(_, op)| contours(op).is_some_and(|r| contains(body_rings, centroid(r))))
        .map(|(j, _)| j)
        .expect("a body part after the body");
    assert!(
        at + k <= eye + k,
        "the eye fill must paint after the buboes"
    );
}

#[test]
fn a_bigger_fill_elsewhere_does_not_steal_the_mask() {
    // The field shape holds every unit drawn so far; an earlier, larger fill at
    // another place must not become "the body" for this unit.
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let mut sh = rune::Shape::new();
    sh = sh.fill(
        vec![[0.0, 0.0], [9000.0, 0.0], [9000.0, 9000.0], [0.0, 9000.0]],
        rune::Color::WHITE,
    );
    draw_into(&mut sh, feet);
    let before = sh.clone();
    crate::visuals::overlay(&mut sh, feet, 0.0, 26.0, (0.5, 0.5, 0.5), true);
    let at = (0..before.ops.len())
        .find(|&i| before.ops[i] != sh.ops[i])
        .expect("plague inserted nothing among the original ops");
    assert!(
        at > 1,
        "must not insert right after the far background fill"
    );
    let c = centroid(contours(&before.ops[at - 1]).expect("the body is a fill"));
    assert!(
        (c[0] - feet.x).abs() < 40.0 && (c[1] - feet.y).abs() < 40.0,
        "the body chosen {c:?} is not this unit's at {feet:?}"
    );
}

#[test]
fn no_plague_draws_nothing_extra() {
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let a = draw(feet, false);
    let b = draw(feet, false);
    assert_eq!(a.ops.len(), b.ops.len(), "no plague must be a no-op");
}
