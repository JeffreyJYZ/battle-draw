//! The ice sheen: the crossed-sine gloss lands where the shader's field is bright.

use super::*;
use rune::shape::Op;

/// Every filled cell's centre and colour.
fn fills(sh: &Shape) -> Vec<([f32; 2], rune::Color)> {
    let mut out = Vec::new();
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
        {
            for c in contours {
                let n = c.len() as f32;
                let x = c.iter().map(|p| p[0]).sum::<f32>() / n;
                let y = c.iter().map(|p| p[1]).sum::<f32>() / n;
                out.push(([x, y], *color));
            }
        }
    }
    out
}

#[test]
fn the_sheen_cells_sit_where_the_field_is_bright() {
    let loops = vec![vec![[0.0, 0.0], [128.0, 0.0], [128.0, 128.0], [0.0, 128.0]]];
    let mut sh = Shape::new();
    draw(&mut sh, &loops, (0.0, 0.0, 128.0, 128.0));
    let f = fills(&sh);
    assert!(!f.is_empty(), "a crossed-sine field drew no sheen");
    let mut crosses = 0;
    for (p, c) in f {
        let s = sheen(p[0], p[1]);
        assert!(
            s > 0.5,
            "a sheen cell at field {s:.3} is not a bright cross"
        );
        assert!(
            c.a > 0.0 && c.a <= 0.35,
            "sheen alpha {:.3} out of range",
            c.a
        );
        crosses += 1;
    }
    // More than one bright cross of the field, not one band.
    assert!(crosses > 1, "the sheen is one band: {crosses}");
}

#[test]
fn the_sheen_mix_is_the_shaders_ramp() {
    // `mix(c, white, 0.35 * smoothstep(0.55, 0.9, sheen))`.
    for (x, y) in [(0.0, 0.0), (37.0, 81.0), (100.0, 12.0)] {
        let m = sheen_mix(x, y);
        let want = 0.35 * smoothstep(0.55, 0.9, sheen(x, y));
        assert!((m - want).abs() < 1e-6);
    }
}
