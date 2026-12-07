//! The result chart's scale maths, exactly as the reference's `Lt()` sizes it
//! (`c3e6031.pretty.js:9964-9980`).
//!
//! Split from [`super::chart`] so the axis arithmetic can be tested without a layout.

/// The reference's plot padding, `{ l: 34, r: 34, t: 10, b: 26 }` (`:9973`).
pub const PAD: [f32; 4] = [34.0, 34.0, 10.0, 26.0];
/// Plot height: `n < 420 ? 160 : 180` (`:9972`), and the narrowest plot it will draw
/// (`Math.max(260, e)`, `:9971`).
pub const H_NARROW: f32 = 160.0;
pub const H_WIDE: f32 = 180.0;
pub const MIN_W: f32 = 260.0;
/// `Rt(h, 4)` value lines, and `Rt(l, n < 420 ? 4 : 6)` time ticks (`:9978-9980`).
pub const VALUE_LINES: f32 = 4.0;
pub const TIME_TICKS_NARROW: f32 = 4.0;
pub const TIME_TICKS_WIDE: f32 = 6.0;

/// The plot's height at `width`: `Math.max(260, e) < 420 ? 160 : 180`.
pub fn height_for(width: f32) -> f32 {
    if width.max(MIN_W) < 420.0 {
        H_NARROW
    } else {
        H_WIDE
    }
}

/// `Rt(t, e)` (`:9964-9969`): the round step nearest `max(t,1)/e`, from 1, 2, 2.5, 5 or 10
/// times a power of ten.
pub fn nice_step(t: f32, e: f32) -> f32 {
    let n = t.max(1.0) / e.max(1.0);
    let o = 10f32.powf(n.log10().floor());
    let r = n / o;
    let m = if r <= 1.0 {
        1.0
    } else if r <= 2.0 {
        2.0
    } else if r <= 2.5 {
        2.5
    } else if r <= 5.0 {
        5.0
    } else {
        10.0
    };
    m * o
}

/// `lt(t)` (`:8953-8955`): `String(Math.round(10*t)/10)`, so a whole number prints bare.
pub fn value_label(t: f32) -> String {
    let r = (t * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r}")
    }
}

/// `ct(s)` (`:8947-8952`): `"45s"` under a minute, else `"2:05"`.
pub fn clock_label(s: f32) -> String {
    if s < 60.0 {
        return format!("{}s", s.round());
    }
    let m = (s / 60.0).floor();
    let sec = (s % 60.0).round();
    format!("{m}:{sec:02}")
}

/// The reference's `sampleAt` index for a time (`:10038-10043`).
pub fn sample_at(series: &[(f32, u32, u32)], t: f32) -> usize {
    let mut i = 0;
    while i + 1 < series.len() && series[i + 1].0 <= t {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_the_references_round_numbers() {
        // `Rt(1, 4)` is 0.25: n = 0.25, o = 0.1, r = 2.5, so 2.5 x 0.1.
        assert_eq!(nice_step(1.0, 4.0), 0.25);
        assert_eq!(nice_step(8.0, 4.0), 2.0);
        assert_eq!(nice_step(10.0, 4.0), 2.5);
        assert_eq!(nice_step(40.0, 4.0), 10.0);
        // A peak of one clips to `max(t, 1)`, so the step is never zero.
        assert_eq!(nice_step(0.0, 4.0), nice_step(1.0, 4.0));
    }

    #[test]
    fn the_axis_top_is_the_peak_rounded_up_to_a_step() {
        let peak = 13.0f32;
        let dv = nice_step(peak, VALUE_LINES);
        let top = (peak / dv).ceil() * dv;
        assert!(top >= peak, "top {top} under the peak");
        assert!(top - dv < peak, "top {top} wastes more than one step");
    }

    #[test]
    fn values_print_without_a_trailing_point_zero() {
        assert_eq!(value_label(0.0), "0");
        assert_eq!(value_label(2.0), "2");
        assert_eq!(value_label(2.5), "2.5");
        assert_eq!(value_label(10.0), "10");
    }

    #[test]
    fn clocks_switch_to_minutes_at_sixty_seconds() {
        assert_eq!(clock_label(0.0), "0s");
        assert_eq!(clock_label(45.4), "45s");
        assert_eq!(clock_label(59.4), "59s");
        assert_eq!(clock_label(60.0), "1:00");
        assert_eq!(clock_label(125.0), "2:05");
        // Bundle quirk, kept: `ct` rounds after testing `< 60`, so 59.6 s prints `60s`.
        assert_eq!(clock_label(59.6), "60s");
    }

    #[test]
    fn the_plot_is_160_tall_narrow_and_180_wide() {
        assert_eq!(height_for(300.0), H_NARROW);
        assert_eq!(height_for(420.0), H_WIDE);
        assert_eq!(height_for(10.0), H_NARROW, "a tiny width clamps to 260");
    }

    #[test]
    fn a_hover_time_picks_the_last_sample_at_or_before_it() {
        let s = [(0.0, 3, 3), (0.25, 2, 3), (0.5, 1, 3)];
        assert_eq!(sample_at(&s, 0.0), 0);
        assert_eq!(sample_at(&s, 0.3), 1);
        assert_eq!(sample_at(&s, 9.0), 2);
        assert_eq!(sample_at(&[], 1.0), 0);
    }
}
