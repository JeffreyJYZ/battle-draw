//! Unit and terrain visual library.

use crate::types::{BrushId, Stroke, Vec2};
use rune::Color;
use serde::Deserialize;
use std::sync::OnceLock;

mod palette;
pub use palette::*;

#[derive(Deserialize)]
struct GeoEntry {
    strokes: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    aspect: f32,
    #[serde(default)]
    width: Option<f32>,
    #[serde(default)]
    widths: Option<Vec<f32>>,
    #[serde(default)]
    kit: bool,
}

#[derive(Clone, Copy)]
pub struct StrokeDesc {
    pub pts: &'static [(f32, f32)],
    pub width: f32,
}

#[derive(Clone, Copy)]
pub struct SilDesc {
    pub strokes: &'static [StrokeDesc],
    pub aspect: f32,
}

pub const VERTEX_BUDGET: usize = 64;
pub const BEAN_BRUSHES: &[usize] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 27, 28,
];
pub const SPECIAL_BRUSHES: &[usize] = &[14, 25, 26];
pub const KIT_BRUSHES: &[usize] = &[0, 3, 4, 6, 7, 8, 10, 11, 21];

static RAW: &str = include_str!("../../assets/data/unit-geometry.json");
static SILHOUETTES: OnceLock<[&'static [Stroke]; 29]> = OnceLock::new();

fn empty_slice() -> &'static [Stroke] {
    &[]
}

fn leak(desc: &SilDesc, brush: u32) -> &'static [Stroke] {
    let strokes: Vec<Stroke> = desc
        .strokes
        .iter()
        .map(|sd| Stroke {
            points: sd.pts.iter().map(|(x, y)| Vec2 { x: *x, y: *y }).collect(),
            width: sd.width,
            brush,
        })
        .collect();
    Box::leak(strokes.into_boxed_slice())
}

fn parse() -> Vec<GeoEntry> {
    serde_json::from_str(RAW).expect("unit-geometry.json")
}

fn build_descs() -> Vec<SilDesc> {
    let entries = parse();
    let mut descs = Vec::with_capacity(entries.len());
    for e in entries {
        let default_w = e.width.unwrap_or(0.05);
        let widths = e.widths.clone();
        let mut stroke_descs: Vec<StrokeDesc> = Vec::with_capacity(e.strokes.len());
        for (i, poly) in e.strokes.iter().enumerate() {
            let pts: Vec<(f32, f32)> = poly.iter().map(|p| (p[0], p[1])).collect();
            let pts_static = Box::leak(pts.into_boxed_slice());
            let w = widths
                .as_ref()
                .and_then(|ws| ws.get(i).copied())
                .unwrap_or(default_w);
            stroke_descs.push(StrokeDesc {
                pts: pts_static,
                width: w,
            });
        }
        let strokes_static = Box::leak(stroke_descs.into_boxed_slice());
        let aspect = if e.aspect == 0.0 { 1.0 } else { e.aspect };
        descs.push(SilDesc {
            strokes: strokes_static,
            aspect,
        });
    }
    descs
}

fn build() -> [&'static [Stroke]; 29] {
    let descs = build_descs();
    let mut out = [empty_slice(); 29];
    for (i, desc) in descs.iter().enumerate() {
        if i < out.len() {
            out[i] = leak(desc, i as u32);
        }
    }
    out
}

pub fn silhouette(brush: BrushId) -> &'static [Stroke] {
    let arr = SILHOUETTES.get_or_init(build);
    let i = brush.0 as usize;
    if i < arr.len() { arr[i] } else { empty_slice() }
}

pub fn silhouette_by_index(i: usize) -> &'static [Stroke] {
    silhouette(BrushId(i as u32))
}

pub fn draw_unit(
    shape: &mut rune::Shape,
    brush: BrushId,
    pos: Vec2,
    facing: f32,
    scale: f32,
    tint: (f32, f32, f32),
) {
    let sil = silhouette(brush);
    let color = Color {
        r: tint.0,
        g: tint.1,
        b: tint.2,
        a: 1.0,
    };
    let (cf, sf) = (facing.cos(), facing.sin());
    for st in sil {
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(st.points.len());
        for p in &st.points {
            let x = (p.x - 0.5) * scale;
            let y = (p.y - 0.5) * scale;
            let rx = x * cf - y * sf;
            let ry = x * sf + y * cf;
            pts.push([pos.x + rx, pos.y + ry]);
        }
        let w = (st.width * scale).max(0.5);
        *shape = std::mem::take(shape).stroke(pts, w, color);
    }
}

pub fn draw_terrain(shape: &mut rune::Shape, brush: BrushId, pos: Vec2, scale: f32) {
    let sil = silhouette(brush);
    let color = Color {
        r: 0.5,
        g: 0.5,
        b: 0.5,
        a: 1.0,
    };
    for st in sil {
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(st.points.len());
        for p in &st.points {
            pts.push([pos.x + p.x * scale, pos.y + p.y * scale]);
        }
        let w = (st.width * scale).max(0.5);
        *shape = std::mem::take(shape).stroke(pts, w, color);
    }
}

#[cfg(test)]
mod tests;
