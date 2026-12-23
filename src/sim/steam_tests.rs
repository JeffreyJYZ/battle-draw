//! Steam field formulas, through the production methods only.

use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

#[test]
fn a_fresh_field_is_empty_and_clear_empties_it() {
    let mut s = SteamField::new();
    assert_eq!(s.count(), 0);
    assert_eq!(s.at(0.0, 0.0, 0.0), 0.0);
    assert!(!s.blocks(0.0, 0.0, 10.0, 0.0, 0.0));
    s.add(1.0, 2.0, 10.0, 1.0, 0.0);
    assert_eq!(s.count(), 1);
    s.clear();
    assert_eq!(s.count(), 0);
}

#[test]
fn a_nearby_puff_merges_with_the_bundle_formula() {
    let mut s = SteamField::new();
    s.add(0.0, 0.0, 10.0, 2.0, 0.0);
    // 5 px away is inside 0.6 * 10, so it merges instead of appending.
    s.add(5.0, 0.0, 5.0, 1.0, 0.5);
    assert_eq!(
        s.count(),
        1,
        "a puff inside the merge radius must not append"
    );
    // remaining = 0 + 2 - 0.5 = 1.5; l = max(1.5, 1) / (1 - 0.15).
    let l = 1.5 / 0.85;
    // radius = min(70, max(10, 5) + 0.5).
    assert!(close(s.radius[0], 10.5), "radius {}", s.radius[0]);
    // born = time - l * Lt.
    assert!(close(s.born[0], 0.5 - l * 0.15), "born {}", s.born[0]);
    assert!(close(s.life[0], l), "life {}", s.life[0]);
}

#[test]
fn a_far_puff_appends_and_the_radius_merges_up() {
    let mut s = SteamField::new();
    s.add(0.0, 0.0, 10.0, 2.0, 0.0);
    // 7 px away is outside 0.6 * 10 = 6, so it appends.
    s.add(7.0, 0.0, 10.0, 1.0, 0.0);
    assert_eq!(s.count(), 2);
    // A second merge with a larger puff raises the stored radius.
    s.add(0.0, 0.0, 30.0, 1.0, 0.0);
    assert_eq!(s.count(), 2);
    assert!(close(s.radius[0], 33.0), "radius {}", s.radius[0]);
}

#[test]
fn the_cap_replaces_the_oldest_born() {
    let mut s = SteamField::new();
    for k in 0..CAP {
        // Far apart so nothing merges, born in increasing order.
        s.add(k as f32 * 100.0, 0.0, 1.0, 100.0, k as f32);
    }
    assert_eq!(s.count(), CAP);
    // The oldest is index 0 (born 0). A new puff recycles it.
    s.add(5000.0, 0.0, 2.0, 100.0, 100.0);
    assert_eq!(s.count(), CAP);
    assert!(
        close(s.x[0], 5000.0),
        "oldest slot not recycled: {}",
        s.x[0]
    );
}

#[test]
fn thickness_ramps_up_then_down() {
    let mut s = SteamField::new();
    s.add(0.0, 0.0, 10.0, 1.0, 0.0);
    // e = 0.075 < 0.15: e / Lt.
    assert!(close(s.thickness(0, 0.075), 0.075 / 0.15));
    // e = 0.15: the peak, 1.
    assert!(close(s.thickness(0, 0.15), 1.0));
    // e = 0.575: 1 - (0.575 - 0.15) / 0.85.
    assert!(close(s.thickness(0, 0.575), 1.0 - 0.425 / 0.85));
    // Before birth and at the end of life it is zero.
    assert_eq!(s.thickness(0, -0.1), 0.0);
    assert_eq!(s.thickness(0, 1.0), 0.0);
}

#[test]
fn at_is_thickness_weighted_by_distance() {
    let mut s = SteamField::new();
    s.add(0.0, 0.0, 10.0, 1.0, 0.0);
    // Peak thickness at the centre.
    assert!(close(s.at(0.0, 0.0, 0.15), 1.0));
    // Half a radius out: 1 - 0.25.
    assert!(close(s.at(5.0, 0.0, 0.15), 0.75));
    // Outside the disc: nothing.
    assert_eq!(s.at(10.0, 0.0, 0.15), 0.0);
}

#[test]
fn blocks_projects_onto_the_segment() {
    let mut s = SteamField::new();
    s.add(50.0, 0.0, 20.0, 1.0, 0.0);
    // At peak thickness the centre of the puff blocks a segment through it.
    assert!(s.blocks(0.0, 0.0, 100.0, 0.0, 0.15));
    // A segment that misses the puff does not.
    assert!(!s.blocks(0.0, 100.0, 100.0, 100.0, 0.15));
    // The projection clamps: a puff beyond the segment's end is measured from
    // that end, so a 20 px radius 21 px past it does not block.
    assert!(!s.blocks(0.0, 0.0, 10.0, 0.0, 0.15));
    // Thick enough only above the threshold: at the edge coverage is low.
    assert!(!s.blocks(0.0, 19.0, 100.0, 19.0, 0.15));
}

#[test]
fn step_expires_and_drifts_up() {
    let mut s = SteamField::new();
    s.add(0.0, 20.0, 10.0, 1.0, 0.0);
    s.add(100.0, 20.0, 10.0, 0.5, 0.0);
    s.step(1.0, 0.75);
    // The 0.5-life puff is gone at 0.75; the survivor drifted 6 px up.
    assert_eq!(s.count(), 1);
    assert!(close(s.y[0], 14.0), "y {}", s.y[0]);
    s.step(1.0, 1.0);
    assert_eq!(s.count(), 0);
}
