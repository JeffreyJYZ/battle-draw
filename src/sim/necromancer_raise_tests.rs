//! The production corpse gate: only brushes the bundle registers a risen type
//! for come back when a Necromancer raises a batch of bodies.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// Run the real `raise` over a cluster of dead bodies and return the base brush
/// each risen unit came from (`u.risen_from`), in world order.
fn raise_bodies(brushes: &[&str]) -> Vec<String> {
    let mut w = World::new(1280.0, 720.0, 3);
    let necro = w.units.len();
    w.units.push(mk_unit(
        necro as u32,
        0,
        index_of("Necromancer"),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    let mut slots = Vec::new();
    for (i, brush) in brushes.iter().enumerate() {
        let s = w.units.len();
        w.units.push(mk_unit(
            s as u32,
            1,
            index_of(brush),
            Vec2 {
                x: 210.0 + i as f32 * 2.0,
                y: 300.0,
            },
        ));
        w.units[s].alive = false;
        w.units[s].hp = 0.0;
        slots.push(s);
    }
    raise(&mut w, necro, slots[0]);
    w.units
        .iter()
        .filter(|u| u.alive && u.risen_from.is_some())
        .map(|u| UNIT_DEFS[u.risen_from.expect("a risen body")].name.clone())
        .collect()
}

/// `raiseable()` now carries the bundle's `v.b[type]` gate (`c3:18607`): the
/// Dragon, Piranha and Snake corpses stay down, while Boar, Rat and Giant rise.
#[test]
fn corpses_without_a_risen_type_stay_down() {
    let risen = raise_bodies(&["Dragon", "Piranha", "Snake", "Boar", "Rat", "Giant"]);
    for name in ["Boar", "Rat", "Giant"] {
        assert!(
            risen.iter().any(|r| r == name),
            "{name} has a risen type and should rise"
        );
    }
    for name in ["Dragon", "Piranha", "Snake"] {
        assert!(
            !risen.iter().any(|r| r == name),
            "{name} has no risen type and must stay down"
        );
    }
    assert_eq!(
        risen.len(),
        3,
        "only the three registered brushes should rise"
    );
}
