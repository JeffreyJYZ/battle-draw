//! Hit flash and hop squash are keyed by world index, while the field draws snapshot
//! rows: a prop ahead of the units must never shift an effect onto its neighbour.

use super::*;
use crate::battle::field_fixture;
use crate::sim::hill;
use crate::sim::snapshot::Snapshot;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// A world with a hill first, then a live Slime: `Snapshot::rebuild` drops the hill,
/// so the Slime is row 0 while its world index is 1.
fn hill_then_slime() -> (World, Snapshot) {
    let mut w = World::new(1280.0, 720.0, 1);
    hill::spawn_hill(&mut w, Vec2 { x: 50.0, y: 50.0 }, 0, 1);
    let def = crate::sim::defs::index_of("Slime");
    let mut s = mk_unit(1, 1, def, Vec2 { x: 300.0, y: 300.0 });
    s.max_hp = 100.0;
    s.hp = 100.0;
    w.units.push(s);
    let mut snap = Snapshot::default();
    snap.rebuild(&w);
    (w, snap)
}

/// One drawn row whose real world unit is index 1 (a hill's slot is 0).
fn row_world_one() -> Snapshot {
    Snapshot {
        units: vec![field_fixture::unit(17, 400.0, 8.63)],
        unit_world: vec![1],
        ..Snapshot::default()
    }
}

fn drawn_colors(s: &Snapshot) -> Vec<(f32, f32, f32, f32)> {
    field_fixture::fills(&field_fixture::render(s))
        .into_iter()
        .map(|(c, _)| (c.r, c.g, c.b, c.a))
        .collect()
}

/// The drawn ink box as `(x0, width, y0, height)`.
fn drawn_box(s: &Snapshot) -> (f32, f32, f32, f32) {
    field_fixture::ink_bbox(&field_fixture::render(s))
}

#[test]
fn the_snapshot_drops_the_hill_but_keeps_the_world_index() {
    let (_w, snap) = hill_then_slime();
    assert_eq!(snap.units.len(), 1, "the hill was published as a unit");
    assert_eq!(snap.hills.len(), 1, "the hill was not published as scenery");
    assert_eq!(
        snap.unit_world,
        vec![1],
        "the Slime's row lost its world index"
    );
    assert_eq!(snap.world_index(0), 1);
}

#[test]
fn the_drawn_body_flashes_from_its_world_slot_not_its_row() {
    let snap = row_world_one();
    reset();
    let base = drawn_colors(&snap);
    // The row's real world unit (1) is hit: the drawn body must brighten.
    frame(|e| e.flash[1] = 1.0);
    let hit = drawn_colors(&snap);
    assert_ne!(
        hit, base,
        "the hit unit's flash never reached the drawn body"
    );
    // Only the hill's earlier slot (0) is hit: the drawn body must not change.
    frame(|e| {
        e.flash[0] = 1.0;
        e.flash[1] = 0.0;
    });
    let prop = drawn_colors(&snap);
    assert_eq!(prop, base, "the hill's slot flashed the drawn unit");
    reset();
}

#[test]
fn the_drawn_body_squashes_from_its_world_slot_not_its_row() {
    let snap = row_world_one();
    reset();
    let base = drawn_box(&snap);
    frame(|e| e.squash[1] = 1.22);
    let squashed = drawn_box(&snap);
    assert!(
        squashed.1 > base.1,
        "the landing did not widen the drawn body"
    );
    assert!(
        squashed.3 < base.3,
        "the landing did not flatten the drawn body"
    );
    frame(|e| {
        e.squash[0] = 1.22;
        e.squash[1] = 1.0;
    });
    let prop = drawn_box(&snap);
    assert_eq!(prop, base, "the hill's slot squashed the drawn unit");
    reset();
}

#[test]
fn a_prop_free_snapshot_maps_every_row_to_itself() {
    let mut w = World::new(100.0, 100.0, 1);
    for id in 0..2 {
        w.units.push(mk_unit(
            id,
            0,
            0,
            Vec2 {
                x: id as f32,
                y: 0.0,
            },
        ));
    }
    let mut snap = Snapshot::default();
    snap.rebuild(&w);
    assert_eq!(snap.unit_world, vec![0, 1]);
    assert_eq!(snap.world_index(0), 0);
    assert_eq!(snap.world_index(1), 1);
    // A hand-built snapshot with no map falls back to its row.
    assert_eq!(Snapshot::default().world_index(3), 3);
}
