//! Eye-close rendering helper: the bundle's shut eye (`beanFace`, `c3e6031.pretty.js:22213`).

use super::frame::Frame;
use crate::visuals::LayerDesc;
use rune::Color;
use rune::shape::{LineCap, Path};

/// Paint the horizontal ink segment for a closed eye layer and skip its fill.
pub(crate) fn shut_segments(shape: &mut rune::Shape, layer: &LayerDesc, f: &Frame) {
    let ink = super::shade::INK;
    let color = Color {
        r: ink.0,
        g: ink.1,
        b: ink.2,
        a: 1.0,
    };
    for l in layer.loops {
        if l.pts.is_empty() {
            continue;
        }
        let mut minx = f32::MAX;
        let mut maxx = f32::MIN;
        let mut miny = f32::MAX;
        let mut maxy = f32::MIN;
        for p in l.pts {
            minx = minx.min(p.0);
            maxx = maxx.max(p.0);
            miny = miny.min(p.1);
            maxy = maxy.max(p.1);
        }
        let cx = (minx + maxx) * 0.5;
        let cy = (miny + maxy) * 0.5;
        let half = (maxx - minx) * 0.5 * 0.9;
        let a = f.at(cx - half, cy);
        let b = f.at(cx + half, cy);
        let mut path = Path::new();
        path = path.polygon(vec![a, b]);
        *shape = std::mem::take(shape).stroke_path(
            &path,
            0.065 * f.body_radius(),
            LineCap::Round,
            color,
        );
    }
}
