use rune::{Color, Tx, oklch};

pub struct Unit {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub color: Color,
}

pub struct App {
    pub n: usize,
    pub units: Vec<Unit>,
    pub w: f32,
    pub h: f32,
    pub last_t: f64,
    pub fps: f64,
    pub frames: u32,
    pub fps_start: f64,
    pub ready: bool,
}

impl App {
    pub fn new() -> Self {
        let n = std::env::var("BATTLE_DRAW_UNITS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2000usize);
        let w = 1280.0f32;
        let h = 720.0f32;
        let mut units = Vec::with_capacity(n);
        let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
        for _ in 0..n {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let x = (seed % 1000) as f32 / 1000.0 * (w - 4.0);
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let y = (seed % 1000) as f32 / 1000.0 * (h - 4.0);
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let vx = ((seed % 200) as f32 - 100.0) * 0.02;
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let vy = ((seed % 200) as f32 - 100.0) * 0.02;
            let hue = (seed % 360) as f32;
            units.push(Unit {
                x,
                y,
                vx,
                vy,
                color: oklch(0.75, 0.18, hue),
            });
        }
        App {
            n,
            units,
            w,
            h,
            last_t: 0.0,
            fps: 0.0,
            frames: 0,
            fps_start: 0.0,
            ready: false,
        }
    }
}

pub fn poll(s: &mut App, t: f64, tx: &mut Tx) -> bool {
    tx.request_poll();
    if !s.ready {
        s.ready = true;
        s.last_t = t;
        s.fps_start = t;
        return true;
    }
    let dt = (t - s.last_t).max(0.0).min(0.05) as f32;
    s.last_t = t;
    let w = s.w;
    let h = s.h;
    for u in &mut s.units {
        u.x += u.vx * dt * 60.0;
        u.y += u.vy * dt * 60.0;
        if u.x < 0.0 {
            u.x = 0.0;
            u.vx = u.vx.abs();
        }
        if u.x > w - 2.0 {
            u.x = w - 2.0;
            u.vx = -u.vx.abs();
        }
        if u.y < 0.0 {
            u.y = 0.0;
            u.vy = u.vy.abs();
        }
        if u.y > h - 2.0 {
            u.y = h - 2.0;
            u.vy = -u.vy.abs();
        }
    }
    s.frames += 1;
    if s.frames <= 5 || s.frames % 60 == 0 {
        eprintln!("poll t={:.3} frames={} fps={:.1}", t, s.frames, s.fps);
    }
    if t - s.fps_start >= 1.0 {
        let span = (t - s.fps_start).max(1e-9);
        s.fps = s.frames as f64 / span;
        eprintln!("fps={:.1} n={}", s.fps, s.n);
        s.frames = 0;
        s.fps_start = t;
    }
    true
}