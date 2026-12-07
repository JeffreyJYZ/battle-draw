//! Result chart: alive unit counts per team over time.

use crate::ui::theme as t;
use rune::Shape;

/// Compute axis bounds: (t_min, t_max, max_count). None for empty series.
pub fn bounds(series: &[(f32, u32, u32)]) -> Option<(f32, f32, u32)> {
    if series.is_empty() {
        return None;
    }
    let mut t_min = series[0].0;
    let mut t_max = series[0].0;
    let mut maxc = 0u32;
    for (tt, a, b) in series {
        if *tt < t_min {
            t_min = *tt;
        }
        if *tt > t_max {
            t_max = *tt;
        }
        maxc = maxc.max(*a).max(*b);
    }
    if t_max <= t_min {
        t_max = t_min + 1.0;
    }
    if maxc == 0 {
        maxc = 1;
    }
    Some((t_min, t_max, maxc))
}

/// Draw the result chart into `sh` within `rect` = [x, y, w, h].
pub fn draw_chart(sh: &mut Shape, series: &[(f32, u32, u32)], rect: [f32; 4]) {
    let [rx, ry, rw, rh] = rect;
    let axis = t::color(t::CHART_AXIS);
    let bg = t::color(t::CHART_BG);
    *sh = sh.clone().rect(rect, bg);
    // axes
    *sh = sh.clone().line(
        [rx, ry + rh],
        [rx + rw, ry + rh],
        1.0,
        rune::LineCap::Butt,
        axis,
    );
    *sh = sh
        .clone()
        .line([rx, ry], [rx, ry + rh], 1.0, rune::LineCap::Butt, axis);
    let Some((t_min, t_max, maxc)) = bounds(series) else {
        return;
    };
    let tr = t_max - t_min;
    let yr = maxc as f32;
    // red team (a)
    let red = t::color(t::TEAM_RED);
    let blue = t::color(t::TEAM_BLUE);
    let mut prev: Option<[f32; 2]> = None;
    for (tt, a, _) in series {
        let x = rx + (tt - t_min) / tr * rw;
        let y = ry + rh - (*a as f32) / yr * rh;
        if let Some(p) = prev {
            *sh = sh.clone().line(p, [x, y], 2.0, rune::LineCap::Round, red);
        }
        prev = Some([x, y]);
    }
    let mut prev: Option<[f32; 2]> = None;
    for (tt, _, b) in series {
        let x = rx + (tt - t_min) / tr * rw;
        let y = ry + rh - (*b as f32) / yr * rh;
        if let Some(p) = prev {
            *sh = sh.clone().line(p, [x, y], 2.0, rune::LineCap::Round, blue);
        }
        prev = Some([x, y]);
    }
    // suppress unused
    let _ = (red, blue);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_series_bounds_none() {
        assert!(bounds(&[]).is_none());
    }

    #[test]
    fn one_point_bounds() {
        let b = bounds(&[(2.0, 5, 3)]).unwrap();
        assert_eq!(b.0, 2.0);
        assert_eq!(b.1, 3.0); // extended
        assert_eq!(b.2, 5);
    }

    #[test]
    fn equal_series_extends_t() {
        let b = bounds(&[(1.0, 2, 2)]).unwrap();
        assert!(b.1 > b.0);
    }

    #[test]
    fn empty_draw_no_panic() {
        let mut sh = Shape::new().view_box(100.0, 100.0);
        draw_chart(&mut sh, &[], [0.0, 0.0, 100.0, 100.0]);
    }

    #[test]
    fn equal_series_draw() {
        let s = vec![(0.0, 4, 4), (1.0, 2, 2)];
        let mut sh = Shape::new().view_box(100.0, 100.0);
        draw_chart(&mut sh, &s, [0.0, 0.0, 100.0, 100.0]);
    }
}
