//! Iso-lines: marching squares over a cell field.

use super::*;
use crate::battle::terrain_cells::Lattice;

fn lat() -> Lattice {
    Lattice {
        x0: 0.0,
        y0: 0.0,
        cell: 1.0,
        cols: 3,
        rows: 3,
    }
}

#[test]
fn an_iso_line_crosses_between_a_low_and_a_high_cell() {
    // A ramp down the rows: 0 on the first, 1 on the rest. The 0.5 crossing is the
    // horizontal line half a cell below the first row's centres, chained across both cells.
    let f = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let lines = iso_lines(&f, &lat(), 0.5);
    assert_eq!(lines.len(), 1, "the crossing is not one chained line");
    assert_eq!(lines[0].len(), 3, "the two cell segments did not chain");
    for p in &lines[0] {
        assert!((p[1] - 1.0).abs() < 1e-5, "a crossing at y={}", p[1]);
    }
}

#[test]
fn a_flat_field_has_no_crossing() {
    assert!(iso_lines(&[0.2; 9], &lat(), 0.5).is_empty());
}
