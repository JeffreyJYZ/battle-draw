use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::formation::{formation_delta, layout_cohort};
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;

#[test]
fn layout_slots_centered_sorted_files_laid_out() {
    let mut w = World::new(800.0, 600.0, 1);
    let points = [
        (100.0, 300.0),
        (140.0, 300.0),
        (100.0, 380.0),
        (140.0, 380.0),
    ];
    for (i, (x, y)) in points.iter().enumerate() {
        w.units.push(mk_unit(
            i as u32,
            0,
            index_of("Roman"),
            Vec2 { x: *x, y: *y },
        ));
        w.units[i].cohort = 0;
    }
    w.join_cohort(0, 0);
    w.cohorts[0].joined = 4;
    w.cohorts[0].size = 4;
    layout_cohort(&mut w, 0, true);
    let c = &w.cohorts[0];
    assert_eq!(c.laid_out, 4);
    assert!(
        c.files > 1,
        "expected more than one file column, got {}",
        c.files
    );
    let mut sx = 0.0;
    let mut sy = 0.0;
    for u in &w.units {
        sx += u.slot_x;
        sy += u.slot_y;
    }
    assert!(sx.abs() < 1e-3, "slot_x sum {sx}");
    assert!(sy.abs() < 1e-3, "slot_y sum {sy}");
}

#[test]
fn drilled_unit_moves_toward_its_slot() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Roman"), Vec2 { x: 0.0, y: 0.0 }));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        charging: false,
        front: 0.0,
        files: 1,
        laid_out: 1,
        cx: 0.0,
        cy: 0.0,
        ..Cohort::default()
    });
    w.units[0].slot_x = 10.0;
    w.units[0].slot_y = -5.0;
    let me = w.units[0].pos;
    let f = UNIT_DEFS[w.units[0].def].flock();
    let d = formation_delta(&w, 0, me, 0, 0, f);
    assert!((d.x - 30.0).abs() < 1e-3, "dx");
    assert!((d.y + 15.0).abs() < 1e-3, "dy");
}

#[test]
fn non_drilled_soldier_formation_uses_home_and_off() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 200.0 },
    ));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        charging: false,
        off_x: 5.0,
        off_y: -3.0,
        front: 0.0,
        files: 1,
        laid_out: 1,
        ..Cohort::default()
    });
    let me = w.units[0].pos;
    let f = UNIT_DEFS[w.units[0].def].flock();
    let d = formation_delta(&w, 0, me, 0, 0, f);
    assert!((d.x - 6.0).abs() < 1e-3, "dx");
    assert!((d.y + 3.6).abs() < 1e-3, "dy");
}

#[test]
fn charging_and_zero_formation_weight_give_zero_delta() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 200.0 },
    ));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        charging: true,
        off_x: 5.0,
        off_y: -3.0,
        ..Cohort::default()
    });
    let me = w.units[0].pos;
    let f = UNIT_DEFS[w.units[0].def].flock();
    let d = formation_delta(&w, 0, me, 0, 0, f);
    assert_eq!(d.x, 0.0);
    assert_eq!(d.y, 0.0);
}

#[test]
fn charge_end_clears_charging_and_sync_relayout_runs() {
    let mut w = World::new(800.0, 600.0, 1);
    for (i, (x, y)) in [(100.0, 300.0), (140.0, 300.0)].iter().enumerate() {
        w.units.push(mk_unit(
            i as u32,
            0,
            index_of("Roman"),
            Vec2 { x: *x, y: *y },
        ));
        w.units[i].cohort = 0;
    }
    w.join_cohort(0, 0);
    w.cohorts[0].joined = 2;
    w.cohorts[0].size = 2;
    w.cohorts[0].charging = true;
    w.update_cohorts(1.0 / 60.0);
    w.shape_cohorts(1.0 / 60.0);
    assert!(!w.cohorts[0].charging);
}

#[path = "formation_contact_tests.rs"]
mod contact;

#[path = "formation_contact_bundle_tests.rs"]
mod contact_bundle;

#[path = "formation_wheel_tests.rs"]
mod wheel;

#[path = "formation_guard_tests.rs"]
mod guard;

#[path = "cohort_order_tests.rs"]
mod order;

/// `layout_cohort` runs its trig through `Det`, so the front is a fixed bit
/// pattern. The five points are a fixture where the platform's `atan2` and
/// `libm`'s disagree in the last bit (`1085673148` vs `1085673147`), so a
/// regression to `f32::atan2` is visible on macOS too.
#[test]
fn layout_front_is_the_deterministic_pca_angle() {
    let mut w = World::new(800.0, 600.0, 1);
    let pts = [
        (-97.099495f32, -14.00914f32),
        (-46.176956, 193.42725),
        (-190.91446, -169.80765),
        (-162.42389, -111.83732),
        (101.627716, -36.011047),
    ];
    for (i, (x, y)) in pts.iter().enumerate() {
        w.units.push(mk_unit(
            i as u32,
            0,
            index_of("Roman"),
            Vec2 { x: *x, y: *y },
        ));
        w.units[i].cohort = 0;
    }
    w.join_cohort(0, 0);
    w.cohorts[0].joined = 5;
    w.cohorts[0].size = 5;
    layout_cohort(&mut w, 0, true);
    assert_eq!(w.cohorts[0].files, 5);
    assert_eq!(w.cohorts[0].front.to_bits(), 1_085_673_147);
}
