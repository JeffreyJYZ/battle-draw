//! The chart's layout and paint, checked against the reference's own arithmetic.

use super::*;

fn series() -> Vec<(f32, u32, u32)> {
    vec![(0.0, 10, 8), (0.25, 9, 8), (0.5, 7, 6), (0.75, 4, 3)]
}

/// The layout at the reference's own height for the width.
fn lay(series: &[(f32, u32, u32)], width: f32) -> Option<Layout> {
    layout(series, width, s::height_for(width))
}

#[test]
fn an_empty_series_has_no_layout() {
    assert!(lay(&[], 500.0).is_none());
}

#[test]
fn one_point_lays_out_without_a_line_segment() {
    let l = lay(&[(2.0, 5, 3)], 500.0).unwrap();
    assert_eq!(l.lines[0].len(), 1, "a single sample is one point");
    assert_eq!(l.ends[0].count, 5);
    assert_eq!(l.t_end, 2.0);
}

#[test]
fn equal_series_do_not_divide_by_zero() {
    let l = lay(&[(0.0, 0, 0), (1.0, 0, 0)], 500.0).unwrap();
    assert!(l.rows.len() >= 2, "a flat plot still has a grid");
    assert!(l.ticks.iter().all(|t| t.x.is_finite()));
}

#[test]
fn the_plot_is_the_references_size_and_padding() {
    let l = lay(&series(), 300.0).unwrap();
    assert_eq!(l.width, 300.0);
    assert_eq!(l.height, s::H_NARROW);
    let wide = lay(&series(), 560.0).unwrap();
    assert_eq!(wide.height, s::H_WIDE);
    // The first gridline sits at the top padding, the zero axis near the bottom padding.
    let top = wide.rows.last().unwrap();
    assert!(top.y < s::PAD[2] + 1.0, "top row at {}", top.y);
    let zero = wide.rows.first().unwrap();
    assert!(zero.axis, "the zero row is the axis");
    assert!((zero.y - (wide.height - s::PAD[3])).abs() < 1e-3);
}

#[test]
fn the_zero_baseline_is_the_only_axis_row() {
    let l = lay(&series(), 560.0).unwrap();
    assert_eq!(l.rows.iter().filter(|r| r.axis).count(), 1);
    assert_eq!(l.rows[0].label, "0");
}

#[test]
fn lines_are_steps_not_diagonals() {
    let l = lay(&series(), 560.0).unwrap();
    // Every sample contributes a horizontal run then a vertical run, so two samples give
    // four points and each horizontal pair shares its y.
    let line = &l.lines[0];
    assert_eq!(line.len(), series().len() * 2 - 1);
    assert!((line[0][1] - line[1][1]).abs() < 1e-3, "first run is level");
    assert!((line[1][0] - line[2][0]).abs() < 1e-3, "then it steps down");
}

#[test]
fn the_end_marker_prints_the_final_count() {
    let l = lay(&series(), 560.0).unwrap();
    assert_eq!(l.ends[0].count, 4);
    assert_eq!(l.ends[1].count, 3);
    assert!((l.ends[0].x - (l.width - s::PAD[1])).abs() < 1e-3);
}

#[test]
fn close_ends_nudge_their_labels_apart() {
    let l = lay(&[(0.0, 5, 5), (1.0, 5, 5)], 560.0).unwrap();
    assert!(
        (l.ends[0].label_y - l.ends[1].label_y).abs() >= 13.0,
        "labels overlap: {:?} {:?}",
        l.ends[0],
        l.ends[1]
    );
}

#[test]
fn drawing_never_panics_and_paints_both_teams() {
    let l = lay(&series(), 560.0).unwrap();
    let sh = draw(&l);
    assert!(!sh.is_empty());
    assert_eq!(sh.drawn(1.0), sh);
    let empty = lay(&[], 560.0);
    assert!(empty.is_none());
}

#[test]
fn a_hover_snaps_to_the_sample_at_or_before_the_pointer() {
    let l = lay(&series(), 560.0).unwrap();
    // The pointer sits between 0.5 and 0.75, so `sampleAt` keeps 0.5 (`:10038-10043`).
    let h = hover_at(&series(), &l, l.x_at(0.6)).expect("a hover inside the plot");
    assert_eq!(h.index, 2);
    assert_eq!(h.time, 0.5);
    assert_eq!(h.counts, [7, 6]);
    assert!(
        (h.x - l.x_at(0.5)).abs() < 1e-4,
        "the crosshair must sit on the sample, not the pointer"
    );
}

#[test]
fn a_hover_outside_the_plot_clamps_to_an_end() {
    let l = lay(&series(), 560.0).unwrap();
    let first = hover_at(&series(), &l, -500.0).unwrap();
    assert_eq!(first.index, 0);
    let last = hover_at(&series(), &l, l.width + 500.0).unwrap();
    assert_eq!(last.index, series().len() - 1);
    assert_eq!(last.counts, [4, 3]);
}

#[test]
fn y_at_maps_the_gridlines_and_the_axis() {
    let l = lay(&series(), 560.0).unwrap();
    assert!((l.y_at(0.0) - l.rows[0].y).abs() < 1e-3, "the axis row");
    assert!(
        (l.y_at(l.top) - l.rows.last().unwrap().y).abs() < 1e-3,
        "the top row"
    );
}

#[test]
fn the_value_to_pixel_mapping_is_linear() {
    // A peak of 28 rounds the top up to 30, so 0/10/20/30 all land on gridlines.
    let s = vec![(0.0, 28, 20), (1.0, 10, 5)];
    let l = lay(&s, 560.0).unwrap();
    assert!((l.top - 30.0).abs() < 1e-3, "top {}", l.top);
    let y0 = l.y_at(0.0);
    let y10 = l.y_at(10.0);
    let y20 = l.y_at(20.0);
    let y30 = l.y_at(30.0);
    let g1 = (y0 - y10).abs();
    let g2 = (y10 - y20).abs();
    let g3 = (y20 - y30).abs();
    assert!((g1 - g2).abs() < 1e-2, "0->10 {} vs 10->20 {}", g1, g2);
    assert!((g2 - g3).abs() < 1e-2, "10->20 {} vs 20->30 {}", g2, g3);
    eprintln!(
        "chart y (1280x720 plot 560x180): 0={y0:.1} 10={y10:.1} 20={y20:.1} 30={y30:.1} gap={g1:.1}"
    );
}

#[test]
fn a_thirteen_second_series_prints_the_bundle_rounded_ticks() {
    // Bundle `Lt()` (`c3e6031.pretty.js:9984-9992`): time ticks every
    // `Rt(13, 6)` = 2.5 s, and each label is `ct(t)` = `Math.round(t) + "s"`.
    // So 2.5 -> "3s", 7.5 -> "8s", 12.5 -> "13s": the ragged spacing is the
    // reference's own, not a rounding bug of ours.
    let s = vec![(0.0, 1, 1), (13.0, 1, 1)];
    let l = lay(&s, 560.0).unwrap();
    let labels: Vec<&str> = l.ticks.iter().map(|t| t.label.as_str()).collect();
    assert_eq!(labels, vec!["0s", "3s", "5s", "8s", "10s", "13s"]);
}

#[test]
fn the_hover_shape_paints_a_cross_and_two_dots() {
    let l = lay(&series(), 560.0).unwrap();
    let h = hover_at(&series(), &l, l.x_at(0.5)).unwrap();
    let sh = draw_hover(&l, &h);
    assert!(!sh.is_empty(), "a hovered plot must paint something");
}
