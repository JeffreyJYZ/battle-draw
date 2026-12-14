//! Canvas painting: the white field and every stroke on it.

use crate::data::BRUSHES;
use crate::sim::spawn;
use crate::sim::terrain;
use crate::types::{BrushId, Stroke};
use crate::ui::theme;
use crate::visuals;
use rune::{Color, Shape};
use std::cell::RefCell;

/// Cached canvas geometry and the key it was built for.
struct Cached {
    key: (usize, usize, u32, u32),
    shape: Shape,
}

thread_local! {
    /// Cached geometry for the committed strokes, keyed by their slice identity, length and
    /// viewport, so a frame that changes nothing rebuilds nothing.
    static COMMITTED: RefCell<Option<Cached>> = const { RefCell::new(None) };
}

/// The full-bleed canvas shape for a viewport: white, then the committed and in-progress
/// strokes in paint order.
pub fn canvas_shape(strokes: &[Stroke], current: Option<&Stroke>, w: f32, h: f32) -> Shape {
    let p = theme::palette();
    let key = (
        strokes.as_ptr() as usize,
        strokes.len(),
        w.to_bits(),
        h.to_bits(),
    );
    let committed = COMMITTED.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(cached) = c.as_ref()
            && cached.key == key
        {
            return cached.shape.clone();
        }
        let mut sh = Shape::new().view_box(w, h).rect([0.0, 0.0, w, h], p.canvas);
        for st in strokes {
            draw_stroke(&mut sh, st);
        }
        *c = Some(Cached {
            key,
            shape: sh.clone(),
        });
        sh
    });
    let mut sh = committed;
    if let Some(st) = current {
        draw_stroke(&mut sh, st);
    }
    sh
}

/// Build the snapshot row the field's terrain draw functions expect, for one
/// stamped prop in the editor. Mirrors `Snapshot::rebuild` for a single
/// terrain entry, minus the world-level water/ice fields the editor does not
/// carry; those fall back to the per-footprint path the field uses when no
/// neighbour exists.
fn snap_terrain(
    kind: terrain::TerrainKind,
    pos: crate::types::Vec2,
    radius: f32,
    _width: f32,
) -> crate::sim::snapshot::SnapTerrain {
    use crate::sim::snapshot::SnapTerrain;
    use crate::sim::terrain::Terrain;
    // Construct a sim Terrain to ask for its water cells / ice sheet, the same
    // way the snapshot rebuild does.
    let t = Terrain {
        kind,
        pos,
        radius,
        hp: terrain::max_hp(kind),
        shape: terrain::shape_for(kind, radius),
        afloat: false,
    };
    let (aspect, canopy) = match t.shape {
        crate::sim::terrain::Shape::Box { aspect } => (aspect, 0.0),
        crate::sim::terrain::Shape::Circle => (0.0, t.canopy_radius().unwrap_or(0.0)),
    };
    SnapTerrain {
        kind: match kind {
            terrain::TerrainKind::Wall => 0,
            terrain::TerrainKind::Water => 1,
            terrain::TerrainKind::Ice => 2,
            terrain::TerrainKind::Mines => 3,
            terrain::TerrainKind::Banana => 4,
            terrain::TerrainKind::Barrel => 5,
            terrain::TerrainKind::Tree => 6,
        },
        pos,
        radius,
        hp: t.hp,
        aspect,
        canopy,
        water: t.water_cells(),
        ice: t.ice_sheet(&[]),
        ice_cells: None,
    }
}

/// Terrain colour the field uses for a kind, as a Rune colour.
fn terrain_color_for(kind: terrain::TerrainKind) -> Color {
    let (r, g, b) = crate::battle::ground::terrain_color(kind);
    Color { r, g, b, a: 1.0 }
}

/// A stroke's colour: the brush's tint, or near-black when the id is unknown.
pub fn stroke_color(st: &Stroke) -> Color {
    let (r, g, b) = BRUSHES
        .get(st.brush as usize)
        .map(|br| br.color)
        .unwrap_or((0.12, 0.12, 0.14));
    Color { r, g, b, a: 1.0 }
}

/// The footprint radius a terrain stamp paints at for brush `width` and `kind`.
///
/// This is the radius the preview passes into the field's draw path and the
/// radius `spawn_terrain` publishes for the stamp that lands. The half-kind
/// floor is the port's own rule, shared by both. Mine and barrel art is capped
/// only in `terrain_stamps::{mine, barrel}`, which the preview now calls through
/// `terrain_layer::draw`, so there is one cap and the two cannot drift.
pub fn terrain_stamp_radius(kind: terrain::TerrainKind, width: f32) -> f32 {
    width.max(terrain::terrain_radius(kind) * 0.5)
}

/// How many sprites this stroke paints: the same stamp count the spawner produces.
#[cfg_attr(not(test), allow(dead_code))] // sprite counts are read by editor tests only
pub fn stroke_sprites(st: &Stroke) -> usize {
    stamp_count(st)
}

#[cfg_attr(not(test), allow(dead_code))] // only stroke_sprites calls it, and only tests read that
fn stamp_count(st: &Stroke) -> usize {
    if let Some(kind) = terrain::kind_for_brush(st.brush) {
        let spacing = terrain::stamp_spacing(kind);
        let budget = spawn::stamp_budget(st, spacing);
        spawn::spacing_stamp_points(st, spacing, budget).len()
    } else {
        let def = crate::sim::defs::UNIT_DEFS.get(st.brush as usize);
        let spacing = def.map(|d| d.brush_spacing).unwrap_or(0.0);
        if spacing <= 0.0 {
            return 0;
        }
        let budget = spawn::stamp_budget(st, spacing);
        spawn::stamp_points(st, spacing, budget).len()
    }
}

/// Paints one stroke as the stamps the spawner would make: the brush's own sprite at each
/// stamp position, at the spacing and size the simulation uses. The stroke itself is unchanged.
pub fn draw_stroke(sh: &mut Shape, st: &Stroke) {
    let col = stroke_color(st);
    let brush_id = BrushId(st.brush);
    let brush = BRUSHES.get(st.brush as usize);
    if let Some(kind) = terrain::kind_for_brush(st.brush) {
        let spacing = terrain::stamp_spacing(kind);
        let budget = spawn::stamp_budget(st, spacing);
        // Match the field: the painted body is the drawn brush's own radius,
        // never smaller than half the kind's silhouette. Mine and barrel art is
        // capped by `terrain_stamps` through the field's draw path below.
        let radius = terrain_stamp_radius(kind, st.width);
        let scale = 6.0 * radius;
        let stamps = spawn::spacing_stamp_points(st, spacing, budget);
        match kind {
            terrain::TerrainKind::Wall
            | terrain::TerrainKind::Water
            | terrain::TerrainKind::Ice
            | terrain::TerrainKind::Mines
            | terrain::TerrainKind::Barrel => {
                // Use the field's own draw path (shaded wall, water union, ice sheet,
                // the capped mine and barrel stamps) via a snapshot of this stroke's
                // stamps, so the preview matches the stamp that lands.
                let mut snap = crate::sim::snapshot::Snapshot::default();
                for (pt, _) in &stamps {
                    snap.terrains
                        .push(snap_terrain(kind, *pt, radius, st.width));
                }
                crate::battle::terrain_layer::draw(sh, &snap, 0.0);
            }
            terrain::TerrainKind::Tree => {
                let bark = rune::Color {
                    r: 0.45,
                    g: 0.31,
                    b: 0.20,
                    a: 1.0,
                };
                let leaf = terrain_color_for(kind);
                for (pt, _) in &stamps {
                    visuals::draw_terrain(sh, brush_id, *pt, scale, bark);
                    let canopy = visuals::canopy_points(*pt, scale);
                    if canopy.len() >= 3 {
                        *sh = std::mem::take(sh).fill_path_with(
                            &rune::shape::Path::new().polygon(canopy),
                            rune::shape::FillRule::EvenOdd,
                            leaf,
                        );
                    }
                }
            }
            _ => {
                let color = terrain_color_for(kind);
                for (pt, _) in &stamps {
                    visuals::draw_terrain(sh, brush_id, *pt, scale, color);
                }
            }
        }
        let _ = (brush, col);
        return;
    }
    let Some(def) = crate::sim::defs::UNIT_DEFS.get(st.brush as usize) else {
        // Unknown brush: fall back to the old bar so the canvas is never empty.
        if st.points.len() < 2 {
            if let Some(p) = st.points.first() {
                *sh = sh.clone().rect(
                    [
                        p.x - st.width / 2.0,
                        p.y - st.width / 2.0,
                        st.width,
                        st.width,
                    ],
                    col,
                );
            }
        } else {
            for w in st.points.windows(2) {
                *sh = sh.clone().line(
                    [w[0].x, w[0].y],
                    [w[1].x, w[1].y],
                    st.width,
                    rune::LineCap::Round,
                    col,
                );
            }
        }
        return;
    };
    let spacing = def.brush_spacing;
    let budget = spawn::stamp_budget(st, spacing);
    let radius = def.radius;
    let scale = 6.0 * radius;
    let tint = (col.r, col.g, col.b);
    let _ = brush;
    // The preview has no field grid, so it keeps the plain jitter walk. A real
    // battle runs each stamp through `spawn_place::FieldPlacement`: it clamps
    // to the canvas, moves the stamp off a wall and off its nearest neighbour,
    // and drops a stamp whose every try lands inside a wall. The field can
    // therefore place fewer units than this preview draws, and never one
    // standing in a wall.
    for (pt, _) in spawn::stamp_points(st, spacing, budget) {
        visuals::draw_unit(sh, brush_id, pt, 0.0, scale, tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Vec2;

    fn stroke(points: Vec<Vec2>) -> Stroke {
        Stroke {
            points,
            width: 10.0,
            brush: 0,
        }
    }

    #[test]
    fn an_empty_canvas_is_still_a_shape() {
        let sh = canvas_shape(&[], None, 400.0, 300.0);
        assert!(!sh.is_empty());
    }

    #[test]
    fn drawing_does_not_panic_on_one_point_or_many() {
        let one = stroke(vec![Vec2 { x: 5.0, y: 5.0 }]);
        let many = stroke(vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 10.0, y: 0.0 },
            Vec2 { x: 10.0, y: 10.0 },
        ]);
        let _ = canvas_shape(&[many], Some(&one), 400.0, 300.0);
    }

    #[test]
    fn the_canvas_starts_white() {
        assert_eq!(theme::palette().canvas, Color::WHITE);
    }

    #[test]
    fn sprite_count_matches_spawned_units() {
        use crate::sim::spawn::spawn_units;
        use crate::types::{Drawing, Vec2};
        for (brush, width, len) in [
            (0u32, 8.0f32, 50.0f32),
            (0, 12.0, 400.0),
            (3, 18.0, 200.0),
            (8, 20.0, 200.0),
            (16, 30.0, 900.0),
        ] {
            let st = Stroke {
                points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: len, y: 0.0 }],
                width,
                brush,
            };
            let d = Drawing {
                strokes: vec![st.clone()],
            };
            let spawned = spawn_units(&d, 0).len();
            let drawn = stroke_sprites(&st);
            assert_eq!(
                drawn, spawned,
                "brush {brush} width {width} len {len}: drawn {drawn} spawned {spawned}"
            );
        }
    }

    #[test]
    #[ignore]
    fn canvas_bench() {
        use crate::types::Vec2;
        use std::time::Instant;

        fn make(n: usize, seed: usize) -> Vec<Stroke> {
            (0..n)
                .map(|i| Stroke {
                    points: vec![
                        Vec2 {
                            x: ((i + seed) as f32 * 7.0) % 1200.0,
                            y: ((i + seed) as f32 * 13.0) % 680.0,
                        },
                        Vec2 {
                            x: ((i + seed) as f32 * 7.0 + 80.0) % 1200.0,
                            y: ((i + seed) as f32 * 13.0 + 40.0) % 680.0,
                        },
                    ],
                    width: 12.0,
                    brush: ((i + seed) % 22) as u32,
                })
                .collect()
        }

        fn units(strokes: &[Stroke]) -> usize {
            strokes.iter().map(stroke_sprites).sum()
        }

        // 4000-stroke drawing: out of scope for 60 Hz, because it stamps roughly
        // fourteen thousand units, nearly three times the largest battle the field
        // is tested at, so no round from it can run at 60 Hz whatever the preview costs.
        let strokes4000 = make(4000, 0);
        for _ in 0..2 {
            let _ = canvas_shape(&strokes4000, None, 1280.0, 720.0);
        }
        let t = Instant::now();
        let frames = 5u32;
        for _ in 0..frames {
            let _ = canvas_shape(&strokes4000, None, 1280.0, 720.0);
        }
        let ms4000 = t.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
        println!(
            "CANVAS BENCH 4000 strokes ({} units): {ms4000:.2} ms/frame (out of scope)",
            units(&strokes4000)
        );

        // 200-stroke drawing: a player's real drawing.
        let strokes200 = make(200, 1);
        for _ in 0..2 {
            let _ = canvas_shape(&strokes200, None, 1280.0, 720.0);
        }
        let t = Instant::now();
        let frames = 20u32;
        for _ in 0..frames {
            let _ = canvas_shape(&strokes200, None, 1280.0, 720.0);
        }
        let ms200 = t.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
        println!(
            "CANVAS BENCH 200 strokes ({} units): {ms200:.2} ms/frame",
            units(&strokes200)
        );
        assert!(ms200 < 2.0, "200-stroke frame {ms200:.2} ms exceeds 2 ms");

        // Largest drawing the simulation can actually fight: keep the total unit
        // count inside the 5000 units the field is benched at.
        let strokes_big = make(500, 2);
        let big_units = units(&strokes_big);
        for _ in 0..2 {
            let _ = canvas_shape(&strokes_big, None, 1280.0, 720.0);
        }
        let t = Instant::now();
        let frames = 10u32;
        for _ in 0..frames {
            let _ = canvas_shape(&strokes_big, None, 1280.0, 720.0);
        }
        let ms_big = t.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
        println!(
            "CANVAS BENCH {} strokes ({} units): {ms_big:.2} ms/frame",
            strokes_big.len(),
            big_units
        );
        assert!(
            ms_big < 16.7,
            "{}-stroke frame {ms_big:.2} ms exceeds 16.7 ms",
            strokes_big.len()
        );
    }

    #[test]
    fn empty_drawing_has_no_sprites() {
        let st = Stroke {
            points: vec![],
            width: 10.0,
            brush: 0,
        };
        assert_eq!(stroke_sprites(&st), 0);
    }
}

#[cfg(test)]
#[path = "terrain_stamp_radius_tests.rs"]
mod stamp_radius_tests;
