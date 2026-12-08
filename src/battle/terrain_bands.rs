//! Cell fills batched into one compound path per alpha band.
//!
//! A shader feature that varies per pixel (the water's lit crest, the ice's sheen) is rebuilt
//! here as cell fills: each cell takes its value at its centre, is sorted into an alpha band,
//! and every cell of one band becomes a single nonzero fill. A smooth field then costs a
//! handful of ops instead of one per cell.

use rune::shape::{FillRule, Path};

/// One compound path per band, with how many cells each holds.
pub struct Bands {
    paths: Vec<Path>,
    counts: Vec<usize>,
}

impl Bands {
    pub fn new(bands: usize) -> Self {
        let n = bands.max(1);
        Self {
            paths: (0..n).map(|_| Path::new()).collect(),
            counts: vec![0; n],
        }
    }

    /// Add the rectangle `[x0, y0, x1, y1]` to `band`, clamped into range.
    pub fn add(&mut self, band: usize, rect: [f32; 4]) {
        let k = band.min(self.paths.len() - 1);
        let [x0, y0, x1, y1] = rect;
        self.paths[k] = std::mem::take(&mut self.paths[k]).polygon(vec![
            [x0, y0],
            [x1, y0],
            [x1, y1],
            [x0, y1],
        ]);
        self.counts[k] += 1;
    }

    /// The band a 0..max value falls in, `bands` steps up, 0-based.
    pub fn band(value: f32, max: f32, bands: usize) -> usize {
        let n = bands.max(1);
        (((value.max(0.0) / max.max(1e-6)) * n as f32).ceil() as usize).clamp(1, n) - 1
    }

    /// Fill every non-empty band, its colour from `colour(band)`.
    pub fn draw(self, sh: &mut rune::Shape, colour: impl Fn(usize) -> rune::Color) {
        for (k, p) in self.paths.into_iter().enumerate() {
            if self.counts[k] == 0 {
                continue;
            }
            *sh = std::mem::take(sh).fill_path_with(&p, FillRule::NonZero, colour(k));
        }
    }
}
