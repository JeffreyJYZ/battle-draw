//! Bottom-pills tests, split by subject: stepper geometry and painting, stepper press and
//! clamping, and the team toggle's own cases. The shared harness lives here.

use super::*;
use crate::app::AppState;
use crate::ui::dump::{rect_of, row_with_key};
use rune::{ElementInfo, Env, Runtime};

const REF: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);
const SIZES: [(f32, f32); 3] = [REF, (1024.0, 640.0), (1600.0, 900.0)];

fn rect_in(rows: &[String], key: &str) -> layout::Rect {
    rect_of(row_with_key(rows, key).unwrap_or_else(|| panic!("no {key}")))
}
fn overlaps(a: layout::Rect, b: layout::Rect) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.06
}
fn info(rt: &Runtime<AppState>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no {key}"))
}
fn runtime(size: f32) -> Runtime<AppState> {
    let mut s = AppState::headless();
    s.editor.brush_size = size;
    let mut rt = Runtime::new(s, crate::app::view, REF, Env::default());
    rt.frame(0.0);
    rt
}
fn click_key(rt: &mut Runtime<AppState>, key: &str) {
    let r = info(rt, key).rect;
    rt.pointer_down(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_up(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

#[path = "pills_stepper_geometry_tests.rs"]
mod stepper_geometry;
#[path = "pills_stepper_press_tests.rs"]
mod stepper_press;
#[path = "pills_stepper_truth_tests.rs"]
mod stepper_truth;
#[path = "pills_toggle_tests.rs"]
mod toggle;
