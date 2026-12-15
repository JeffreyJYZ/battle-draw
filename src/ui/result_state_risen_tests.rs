//! A battle-driven proof that a risen unit gets its own `Skeleton <base>` row.
//!
//! Split from `result_state_tests.rs` so both files stay under the line cap.

use super::*;

#[test]
fn a_risen_unit_gets_its_own_skeleton_row() {
    use crate::sim::damage;
    use crate::sim::defs::index_of;
    use crate::sim::world::mk_unit;
    use crate::types::{Drawing, Vec2};

    let empty = Drawing::default();
    let mut b = crate::sim::battle::Battle::new_normal(&empty, &empty, 5);
    b.started = true;
    let mut add = |team: u8, brush: &str, x: f32| {
        let i = b.world.units.len();
        b.world.units.push(mk_unit(
            i as u32,
            team,
            index_of(brush),
            Vec2 { x, y: 300.0 },
        ));
        i
    };
    add(0, "Necromancer", 200.0);
    add(0, "Boar", 1000.0); // alive and far from the raise
    let boar = add(0, "Boar", 210.0);
    let giant = add(0, "Giant", 220.0);
    for i in [boar, giant] {
        damage::apply(&mut b.world, i, 10_000.0, -1);
    }
    b.world.records.last_blow = f32::NEG_INFINITY;
    for _ in 0..90 {
        b.tick_force(1.0 / 60.0);
    }
    assert!(
        b.world.units[boar].corpse.raised,
        "the Boar corpse was not raised"
    );
    assert!(
        b.world.units[giant].corpse.raised,
        "the Giant corpse was not raised"
    );

    let report = Report::from_battle(&b);
    let rows = &report.teams[0];
    let names: Vec<&str> = rows.units().iter().map(|u| u.name.as_ref()).collect();
    assert!(names.contains(&"Boar"), "{names:?}");
    assert!(names.contains(&"Skeleton Boar"), "{names:?}");
    assert!(names.contains(&"Skeleton Giant"), "{names:?}");
    assert!(
        !names.iter().any(|n| n.starts_with("Zombie")),
        "a risen Giant must not read Zombie: {names:?}"
    );
    let at = |name: &str| names.iter().position(|n| *n == name).expect(name);
    assert!(at("Boar") < at("Skeleton Boar"), "{names:?}");
    assert!(at("Skeleton Boar") < at("Skeleton Giant"), "{names:?}");
    let live = rows
        .units()
        .iter()
        .find(|u| u.name == "Boar")
        .expect("Boar row");
    assert_eq!(
        (live.fielded, live.survived),
        (2, 1),
        "the risen Boar must not merge into the live row"
    );
}
