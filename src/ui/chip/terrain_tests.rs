//! Terrain chips, first five kinds: each paints recognisably its own object, measured from
//! the painted shape ops (raster helpers in `terrain_raster.rs`).

use super::raster::*;
use crate::data::BRUSHES;
use crate::types::Brush;
use crate::ui::chip::chip_shape;

fn terrain(name: &str) -> &'static Brush {
    BRUSHES
        .iter()
        .find(|b| b.name == name)
        .unwrap_or_else(|| panic!("no brush {name}"))
}

fn chip_grid(name: &str) -> Vec<Option<Rgb>> {
    raster(
        &chip_shape(terrain(name), TILE),
        TILE.0 as usize,
        TILE.1 as usize,
        true,
    )
}

fn count(grid: &[Option<Rgb>], pred: impl Fn(Rgb) -> bool) -> usize {
    grid.iter()
        .filter(|c| c.map(|c| pred(c)).unwrap_or(false))
        .count()
}

fn row_width(grid: &[Option<Rgb>], w: usize, y: usize) -> usize {
    grid[y * w..(y + 1) * w]
        .iter()
        .filter(|c| c.is_some())
        .count()
}
#[test]
fn wall_is_a_grey_slab() {
    let sh = chip_shape(terrain("Wall"), TILE);
    let (_, c, _) = fills(&sh)[0];
    let spread = c.0.max(c.1).max(c.2) - c.0.min(c.1).min(c.2);
    assert!(spread < 0.08, "wall fill {c:?} is not grey");
    let (_, _, bw, bh) = bbox(&chip_grid("Wall"), TILE.0 as usize, TILE.1 as usize);
    assert!(bw > 2.0 * bh, "wall slab {bw}x{bh} is not a wide slab");
}

#[test]
fn water_is_a_blue_droplet_narrow_at_the_top() {
    let sh = chip_shape(terrain("Water"), TILE);
    let (_, c, _) = fills(&sh)[0];
    assert!(
        c.2 > c.0 + 0.12 && c.2 > c.1,
        "droplet fill {c:?} is not blue"
    );
    let g = chip_grid("Water");
    let (_, y0, _, bh) = bbox(&g, TILE.0 as usize, TILE.1 as usize);
    let top = row_width(&g, TILE.0 as usize, y0 as usize + 3);
    let low = row_width(&g, TILE.0 as usize, y0 as usize + (bh * 0.65) as usize);
    assert!(
        top < low,
        "droplet top width {top} not narrower than lower {low}"
    );
}

#[test]
fn ice_is_a_pale_cube_with_three_faces() {
    let sh = chip_shape(terrain("Ice"), TILE);
    let pale = fills(&sh)
        .iter()
        .filter(|(_, c, _)| c.0 > 0.6 && c.1 > 0.8 && c.2 > 0.85)
        .count();
    assert!(pale >= 3, "ice has only {pale} pale faces");
}

#[test]
fn mines_is_an_olive_disc_with_a_red_centre() {
    let sh = chip_shape(terrain("Mines"), TILE);
    let (_, c, _) = fills(&sh)[0];
    assert!(
        c.1 >= c.0 - 0.03 && c.0 > c.2,
        "mine body {c:?} is not olive"
    );
    let centre = [(TILE.0 * 0.5), (TILE.1 * 0.5)];
    let red = fills(&sh).iter().any(|(_, c, ct)| {
        c.0 > c.1 + 0.3 && (ct[0] - centre[0]).abs() < 7.0 && (ct[1] - centre[1]).abs() < 7.0
    });
    assert!(red, "no red centre fill near the middle of the mine");
}

/// Height/width of the reference peel's ink bbox in `ref-04-terrain.png`:
/// 125 px tall (stem top to fallen-flap bottom) by 150 px wide (leftmost
/// fallen tip to rightmost fallen tip), pale ground shadow excluded.
const REF_PEEL_HW: f32 = 125.0 / 150.0;

/// Edge-connected (4-neighbour) painted components in a raster grid.
/// 4-connectivity, not 8: a corner-only touch is not a visible join at
/// chip size, so one body must connect edge to edge.
fn components(grid: &[Option<Rgb>], w: usize, h: usize) -> usize {
    let mut seen = vec![false; w * h];
    let mut n = 0;
    for start in 0..w * h {
        if grid[start].is_none() || seen[start] {
            continue;
        }
        n += 1;
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            for (nx, ny) in [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if nx < w && ny < h {
                    let j = ny * w + nx;
                    if grid[j].is_some() && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
    }
    n
}

#[test]
fn banana_is_one_yellow_body_at_the_reference_ratio() {
    let g = chip_grid("Banana Peel");
    let (_, _, bw, bh) = bbox(&g, TILE.0 as usize, TILE.1 as usize);
    let ratio = bh / bw;
    assert!(
        (ratio - REF_PEEL_HW).abs() < 0.12,
        "peel {bw}x{bh} h/w {ratio:.3} is not the reference {REF_PEEL_HW:.3}"
    );
    let bodies = components(&g, TILE.0 as usize, TILE.1 as usize);
    assert_eq!(bodies, 1, "peel paints {bodies} disconnected bodies");
    let yellow = count(&g, |c| c.0 > 0.8 && c.1 > 0.65 && c.2 < 0.45);
    assert!(yellow > 60, "peel has only {yellow} yellow pixels");
}
