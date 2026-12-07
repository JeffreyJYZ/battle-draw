//! Wire format for a saved drawing: `{"v":1,"strokes":[...]}`.

use crate::persist::VERSION;
use crate::types::{Drawing, Stroke, Vec2};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct SerPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct SerStroke {
    pub points: Vec<SerPoint>,
    pub width: f32,
    pub brush: u32,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct SerDrawing {
    pub v: u32,
    pub strokes: Vec<SerStroke>,
}

pub(super) fn to_ser(d: &Drawing) -> SerDrawing {
    SerDrawing {
        v: VERSION,
        strokes: d
            .strokes
            .iter()
            .map(|s| SerStroke {
                points: s
                    .points
                    .iter()
                    .map(|p| SerPoint { x: p.x, y: p.y })
                    .collect(),
                width: s.width,
                brush: s.brush,
            })
            .collect(),
    }
}

pub(super) fn from_ser(s: SerDrawing) -> Drawing {
    Drawing {
        strokes: s
            .strokes
            .into_iter()
            .map(|st| Stroke {
                points: st
                    .points
                    .into_iter()
                    .map(|p| Vec2 { x: p.x, y: p.y })
                    .collect(),
                width: st.width,
                brush: st.brush,
            })
            .collect(),
    }
}
