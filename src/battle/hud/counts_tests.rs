use super::*;
use crate::battle::hud::test_support::{unit, unit_on};
use crate::sim::snapshot::Snapshot;

#[test]
fn counts_group_by_brush_and_skip_the_dead() {
    let snap = Snapshot {
        units: vec![unit(0, true), unit(0, true), unit(2, true), unit(2, false)],
        ..Default::default()
    };
    assert_eq!(counts(&snap), vec![(0, 2), (2, 1)]);
}
fn snap_of(spec: &[(u32, bool)]) -> Snapshot {
    Snapshot {
        units: spec
            .iter()
            .map(|&(brush, alive)| unit(brush, alive))
            .collect(),
        ..Default::default()
    }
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
fn team_snap() -> Snapshot {
    Snapshot {
        units: vec![
            unit_on(2, true, 0),
            unit_on(2, true, 0),
            unit_on(2, true, 0),
            unit_on(2, true, 1),
            unit_on(0, false, 0),
            unit_on(0, true, 1),
            unit_on(0, true, 1),
        ],
        ..Default::default()
    }
}
#[test]
fn team_counts_split_each_brush_by_team_in_first_appearance_order() {
    let snap = team_snap();
    assert_eq!(team_counts(&snap), vec![(2, 3, 1), (0, 0, 2)]);
    let totals: Vec<(u32, u32)> = team_counts(&snap)
        .iter()
        .map(|&(b, r, bl)| (b, r + bl))
        .collect();
    assert_eq!(totals, counts(&snap), "split must sum to the merged counts");
}
