//! The Necromancer's staff skull used to paint as a featureless white egg: the transcription
//! carried the dome and jaw silhouette (`staff.skull`) but not the shader's socket `paint()`s
//! over it, so at field scale it read as a lollipop. These sockets are the reference's own
//! (`beanWeapon` shape 45, `c3e6031.pretty.js:22213`): two r 0.1 circles in SOCKET at rest
//! (`raise` 0), where `o` is the skull frame the dome and jaw already give.

use super::layers_fixture::{draw_at, fills, layers_of, row, same};
use crate::types::Vec2;
use crate::visuals::tests::data::{idx, in_drawn};
use crate::visuals::*;

/// `SKULL` beside the SDFs (`:22213`): the skull fill the sockets sit on.
const SKULL_COLOUR: (f32, f32, f32) = (0.9, 0.87, 0.78);
/// `SOCKET` beside it: the dark the sockets (and, at rest, the teeth) paint in.
const SOCKET_COLOUR: (f32, f32, f32) = (0.1, 0.06, 0.12);
/// One body radius at unit scale in points, as `kit_weapons` measures the extent gate.
const UNIT_RADIUS: f32 = 8.63;
/// The smallest part the draw does not drop, in points (`MIN_PART_PX`).
const MIN_PART_PX: f32 = 0.55;

fn bbox(pts: &[[f32; 2]]) -> (f32, f32, f32, f32) {
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    (x0, y0, x1, y1)
}

fn centroid(pts: &[[f32; 2]]) -> [f32; 2] {
    let n = pts.len() as f32;
    [
        pts.iter().map(|p| p[0]).sum::<f32>() / n,
        pts.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

fn luminance(c: (f32, f32, f32)) -> f32 {
    0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2
}

#[test]
fn necromancers_skull_has_two_dark_sockets_in_its_upper_half() {
    let necro = row("Necromancer");
    let skulls = layers_of(&necro, "staff.skull");
    let sockets = layers_of(&necro, "staff.socket");
    assert_eq!(skulls.len(), 1, "staff.skull layer missing");
    assert_eq!(sockets.len(), 1, "staff.socket layer missing");
    let (skull, socket) = (skulls[0], sockets[0]);
    assert!(
        same(
            (skull.accent[0], skull.accent[1], skull.accent[2]),
            SKULL_COLOUR
        ),
        "skull fill is not SKULL"
    );
    assert!(
        same(
            (socket.accent[0], socket.accent[1], socket.accent[2]),
            SOCKET_COLOUR
        ),
        "socket fill is not SOCKET"
    );
    assert!(
        luminance(SOCKET_COLOUR) < luminance(SKULL_COLOUR) * 0.5,
        "the socket colour is not a dark hollow against the skull"
    );
    assert_eq!(socket.ink, 0.0, "a socket is paint(), never inked()");

    let skull_pts: Vec<[f32; 2]> = skull
        .loops
        .iter()
        .flat_map(|l| l.pts.iter().copied())
        .collect();
    let (_, y0, _, y1) = bbox(&skull_pts);
    let mid_y = (y0 + y1) / 2.0;
    let upper: Vec<[f32; 2]> = socket
        .loops
        .iter()
        .filter_map(|l| {
            let c = centroid(&l.pts);
            (c[1] < mid_y).then_some(c)
        })
        .collect();
    assert!(
        upper.len() >= 2,
        "fewer than two socket regions sit in the skull's upper half"
    );
    let mut xs: Vec<f32> = upper.iter().map(|c| c[0]).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(
        xs[1] - xs[0] > 0.2,
        "the sockets are not a pair astride the dome centre-line"
    );
    for c in &upper {
        assert!(
            in_drawn(&skull.loops, *c),
            "socket centre {c:?} is not painted over by the skull"
        );
    }
    // Each socket on its own clears the size the draw keeps at unit scale, so the pair
    // survives on the field and not only in the chip.
    for l in &socket.loops {
        let (x0, y0, x1, y1) = bbox(&l.pts);
        assert!(
            (x1 - x0) * UNIT_RADIUS >= MIN_PART_PX && (y1 - y0) * UNIT_RADIUS >= MIN_PART_PX,
            "a socket is {}x{} px at unit scale",
            (x1 - x0) * UNIT_RADIUS,
            (y1 - y0) * UNIT_RADIUS
        );
    }
}

#[test]
fn necromancers_sockets_survive_at_unit_scale_and_ride_the_staff() {
    let d = desc(BrushId(idx("Necromancer") as u32));
    let socket = d
        .layers
        .iter()
        .find(|l| l.tag == "staff.socket")
        .expect("Necromancer has no staff.socket layer");
    // The sockets are painted on the skull, so they take the staff's sway with it.
    assert_eq!(
        socket.part,
        PartKind::Weapon,
        "sockets do not ride the staff"
    );
    assert!(
        socket.extent >= (MIN_PART_PX * 0.5) / UNIT_RADIUS,
        "socket layer extent {} is under the draw's gate",
        socket.extent
    );
    // Drawn at exactly a unit radius, the socket fill is still painted.
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let sh = draw_at(
        idx("Necromancer") as u32,
        feet,
        UNIT_RADIUS * 6.0,
        Step::Left,
    );
    assert!(
        fills(&sh)
            .iter()
            .any(|(c, pts)| same((c.r, c.g, c.b), SOCKET_COLOUR) && !pts.is_empty()),
        "no SOCKET fill survives a draw at unit scale"
    );
}
