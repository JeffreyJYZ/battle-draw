//! Result chart: the reference's plot (`c3e6031.pretty.js:9970-10036`).
//!
//! [`layout`] does the arithmetic the bundle's `Lt()` does and [`draw`] paints the grid, the
//! two step lines and their end markers. `Shape` carries no glyphs, so the caller places the
//! tick labels that [`layout`] sizes and positions.

use crate::ui::chart_scale as s;
use crate::ui::result_theme as rt;
use rune::{Color, LineCap, Shape};

/// One horizontal gridline: its y in the plot and its printed label.
#[derive(Clone, Debug, PartialEq)]
pub struct GridRow {
    pub y: f32,
    pub label: String,
    /// The zero row is the axis, drawn darker (`:9988`).
    pub axis: bool,
}

/// One time tick along the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeTick {
    pub x: f32,
    pub label: String,
}

/// The last sample's marker: a dot, and the count printed beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndMark {
    pub x: f32,
    pub y: f32,
    /// Nudged 7 pt up or down where the two ends would overlap (`:10009-10021`).
    pub label_y: f32,
    pub count: u32,
}

/// Everything the plot needs, in the plot's own points.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub rows: Vec<GridRow>,
    pub ticks: Vec<TimeTick>,
    /// The two step-shaped polylines, red then blue.
    pub lines: [Vec<[f32; 2]>; 2],
    pub ends: [EndMark; 2],
    /// The battle's length in seconds, the plot's `tEnd`.
    pub t_end: f32,
    /// The top gridline's value, `Lt()`'s `top`: the peak rounded up to one step.
    pub top: f32,
}

impl Layout {
    /// The x a time lands on: `sx(v)` (`c3e6031.pretty.js:9976`).
    pub fn x_at(&self, t: f32) -> f32 {
        let [l, r, _, _] = s::PAD;
        l + (t / self.t_end.max(1e-6)) * (self.width - l - r)
    }

    /// The y a value lands on: `sy(v)` (`:9977`).
    pub fn y_at(&self, v: f32) -> f32 {
        let [_, _, t, b] = s::PAD;
        t + (1.0 - v / self.top.max(1e-6)) * (self.height - t - b)
    }
}

/// One hovered sample: the snapped crosshair x, the sample's time, and both teams' counts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hover {
    pub x: f32,
    pub time: f32,
    pub counts: [u32; 2],
    pub index: usize,
}

/// The nearest sample at `pointer_x`, as the reference's `onHover` does (`1ba73cf.js` module
/// 2201): the pointer's x becomes a time, `sampleAt` picks the last sample at or before it,
/// and the crosshair sits on that sample's own x so the readout and the marker agree.
pub fn hover_at(series: &[(f32, u32, u32)], layout: &Layout, pointer_x: f32) -> Option<Hover> {
    let [l, r, _, _] = s::PAD;
    let span = (layout.width - l - r).max(1e-3);
    let t = ((pointer_x - l) / span * layout.t_end).clamp(0.0, layout.t_end);
    let index = s::sample_at(series, t);
    let (time, red, blue) = *series.get(index)?;
    Some(Hover {
        x: layout.x_at(time),
        time,
        counts: [red, blue],
        index,
    })
}

/// The plot at `width` points and `height`: `Lt()` (`:9970-10036`). None for an empty series.
///
/// The height is the caller's, so the result card can pass a fit-capped value while
/// [`s::height_for`] keeps the reference's own choice for tests and other screens.
pub fn layout(series: &[(f32, u32, u32)], width: f32, height: f32) -> Option<Layout> {
    let last = *series.last()?;
    let w = width.max(s::MIN_W);
    let h = height;
    let [l, r, t, b] = s::PAD;
    let t_end = last.0.max(1.0);
    let mut peak = 1u32;
    for (_, red, blue) in series {
        peak = peak.max(*red).max(*blue);
    }
    let dv = s::nice_step(peak as f32, s::VALUE_LINES);
    let top = (peak as f32 / dv).ceil() * dv;
    let dt = s::nice_step(
        t_end,
        if w < 420.0 {
            s::TIME_TICKS_NARROW
        } else {
            s::TIME_TICKS_WIDE
        },
    );
    let sx = |v: f32| l + (v / t_end) * (w - l - r);
    let sy = |v: f32| t + (1.0 - v / top) * (h - t - b);

    let mut rows = Vec::new();
    let mut v = 0.0f32;
    while v <= top + 1e-6 {
        rows.push(GridRow {
            y: sy(v),
            label: s::value_label(v),
            axis: v == 0.0,
        });
        v += dv;
    }
    let mut ticks = Vec::new();
    let mut at = 0.0f32;
    while at <= t_end + 1e-6 {
        ticks.push(TimeTick {
            x: sx(at),
            label: s::clock_label(at),
        });
        at += dt;
    }

    // `M x,y H x' V y'` per sample (`:9993-10004`): a step, not a diagonal.
    let mut lines: [Vec<[f32; 2]>; 2] = [Vec::with_capacity(series.len() * 2), Vec::new()];
    for (side, line) in lines.iter_mut().enumerate() {
        let mut prev_y = 0.0;
        for (i, smp) in series.iter().enumerate() {
            let x = sx(smp.0);
            let y = sy(if side == 0 { smp.1 } else { smp.2 } as f32);
            if i > 0 {
                line.push([x, prev_y]);
            }
            line.push([x, y]);
            prev_y = y;
        }
    }

    let last = series[series.len() - 1];
    let counts = [last.1, last.2];
    let ys = [sy(counts[0] as f32), sy(counts[1] as f32)];
    let crowded = (ys[0] - ys[1]).abs() < 14.0;
    let ends = [0, 1].map(|side| {
        let nudge = if !crowded {
            0.0
        } else if counts[side] >= counts[1 - side] {
            if side == 0 { -7.0 } else { 7.0 }
        } else if side == 0 {
            7.0
        } else {
            -7.0
        };
        EndMark {
            x: sx(t_end),
            y: ys[side],
            label_y: ys[side] + 4.0 + nudge,
            count: counts[side],
        }
    });

    Some(Layout {
        width: w,
        height: h,
        rows,
        ticks,
        lines,
        ends,
        t_end,
        top,
    })
}

/// Paint the grid, the zero axis, both step lines and their end dots.
pub fn draw(layout: &Layout) -> Shape {
    let mut sh = Shape::new().view_box(layout.width, layout.height);
    let [l, r, _, _] = s::PAD;
    let right = layout.width - r;
    for row in &layout.rows {
        let color = if row.axis { rt::axis() } else { rt::grid() };
        sh = sh.line([l, row.y], [right, row.y], 1.0, LineCap::Butt, color);
    }
    for (side, line) in layout.lines.iter().enumerate() {
        let color = rt::team(side);
        sh = sh.stroke(line.clone(), 2.0, color);
        let end = layout.ends[side];
        sh = dot(sh, end.x, end.y, color);
    }
    sh
}

/// The hover crosshair: a vertical line at the sample, and one ringed dot per team.
///
/// The reference draws `line.cross` from `pad.t` to `sy(0)` and a `circle` with a white
/// 2 pt stroke at each team's count (`1ba73cf.js` module 2201's `hover` block, `.report-plot
/// .cross{stroke:#bdbdbd}`).
pub fn draw_hover(layout: &Layout, hover: &Hover) -> Shape {
    let mut sh = Shape::new().view_box(layout.width, layout.height);
    sh = sh.line(
        [hover.x, s::PAD[2]],
        [hover.x, layout.y_at(0.0)],
        1.0,
        LineCap::Butt,
        rt::cross(),
    );
    for (side, count) in hover.counts.iter().enumerate() {
        sh = dot(sh, hover.x, layout.y_at(*count as f32), rt::team(side));
    }
    sh
}

/// A filled dot inside a 2 pt ring, as the reference draws its end marker (`:10012-10013`).
fn dot(sh: Shape, x: f32, y: f32, color: Color) -> Shape {
    let ring: Vec<[f32; 2]> = (0..16)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 16.0;
            [x + a.cos() * 4.0, y + a.sin() * 4.0]
        })
        .collect();
    let sh = sh.fill(ring.clone(), color);
    sh.stroke_with(ring, true, 2.0, LineCap::Round, rt::card())
}

#[cfg(test)]
#[path = "chart_tests.rs"]
mod tests;
