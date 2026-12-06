//! Battle Draw: minimal Rune canvas perf probe.

use rune::{AppSpec, Cx, El, Shape, TextStyle, canvas, col, oklch, text};

mod model;
use model::{App, poll};

const W: f32 = 1280.0;
const H: f32 = 720.0;

fn view(s: &App, _cx: &mut Cx<App>) -> El {
    let mut sh = Shape::new().view_box(W, H);
    sh = sh.rect([0.0, 0.0, W, H], oklch(0.08, 0.02, 272.0));
    for u in &s.units {
        sh = sh.rect([u.x, u.y, 2.0, 2.0], u.color);
    }
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(canvas(sh).key("canvas").w_full().h_full().absolute(0.0, 0.0))
        .child(
            text(format!("fps {:.1}   n {}", s.fps, s.n))
                .key("hud")
                .font(TextStyle::new(14.0, 600.0).mono())
                .color(oklch(0.95, 0.0, 0.0))
                .absolute(10.0, 10.0),
        )
}

fn main() {
    rune::run(AppSpec::<App> {
        poll: Some(poll),
        ..AppSpec::new("Battle Draw", (W, H), App::new, view)
    });
}