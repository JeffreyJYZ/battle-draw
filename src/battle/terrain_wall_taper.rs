//! The squared-pier end taper of a wall run: triangle cuts on the outer corners of a mask.
//!
//! Split from [`super::terrain_wall`] by responsibility: the mask's own 0.1-unit corner round is
//! too small to read at a stamp's size, so a run's true ends get a wider cut, and interior stamps
//! lose the same corner to the identical fill of the stamp behind them.

use super::terrain_detail::{Poly, bbox};

/// How much of the ridge height the end taper cuts from each outer corner, as a fraction.
pub(crate) const END_TAPER_FRAC: f32 = 0.18;

/// Triangle cuts for one pair of outer corners of the mask shifted down `dy`: the top pair when
/// `top`, the foot pair otherwise. Each triangle reaches 1 px past the bbox so the even-odd cut
/// takes the whole corner.
pub(crate) fn corner_cuts(loops: &[Poly], dy: f32, top: bool) -> Vec<Poly> {
    let (x0, y0, x1, y1) = bbox(loops);
    let t = (y1 - y0) * END_TAPER_FRAC;
    let (y0, y1) = (y0 + dy, y1 + dy);
    if top {
        vec![
            vec![[x0 - 1.0, y0 - 1.0], [x0 + t, y0 - 1.0], [x0 - 1.0, y0 + t]],
            vec![[x1 + 1.0, y0 - 1.0], [x1 - t, y0 - 1.0], [x1 + 1.0, y0 + t]],
        ]
    } else {
        vec![
            vec![[x0 - 1.0, y1 + 1.0], [x0 + t, y1 + 1.0], [x0 - 1.0, y1 - t]],
            vec![[x1 + 1.0, y1 + 1.0], [x1 - t, y1 + 1.0], [x1 + 1.0, y1 - t]],
        ]
    }
}
