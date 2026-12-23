//! The Snake body registry (`c3e6031.pretty.js:21256-21309`) and the
//! snake-segment repulsion helper `N` (`:21065-21091`).
//!
//! One [`SnakeBody`] per unit slot in slot order, plus the 32-entry dead FIFO
//! the renderer reads. Slot order stands in for the bundle Map's insertion
//! order; only order-independent sums consume [`SnakeBodies::living`].

use super::snake_body::{MAX_DEAD, MEALS, SPACING, SnakeBody};
use super::unit::Unit;
use super::world::World;

/// One dead-snake snapshot (`:21294-21304`): a copied trail plus the pose and
/// role colour at death.
#[derive(Clone, Default)]
pub struct DeadSnake {
    pub body: SnakeBody,
    pub x: f32,
    pub y: f32,
    pub girth: f32,
    pub role: u8,
    pub time: f32,
}

/// The registry (`class v`, `:21256-21309`).
#[derive(Default)]
pub struct SnakeBodies {
    bodies: Vec<Option<SnakeBody>>,
    dead: Vec<DeadSnake>,
}

impl SnakeBodies {
    /// Extracted `of(u,i)` (`:21260-21274`): get or make the slot's body and
    /// reset it when the unit generation changed.
    pub fn of(&mut self, generation: u32, i: usize) -> &mut SnakeBody {
        if i >= self.bodies.len() {
            self.bodies.resize_with(i + 1, || None);
        }
        let b = self.bodies[i].get_or_insert_with(SnakeBody::default);
        if b.generation_mark != generation as i32 {
            b.generation_mark = generation as i32;
            b.count = 0;
            b.length = 0.0;
            b.meal_at = [-1.0; MEALS];
            b.travelled = 0.0;
            b.weave = 0.0;
            b.sidle = 1.0;
        }
        b
    }

    /// Extracted `peek(u,i)` (`:21275-21278`): the current, non-empty body.
    pub fn peek(&self, generation: u32, i: usize) -> Option<&SnakeBody> {
        let b = self.bodies.get(i)?.as_ref()?;
        (b.generation_mark == generation as i32 && b.count > 0).then_some(b)
    }

    /// Extracted `living(u,t)` (`:21279-21290`): fill `out` with every live,
    /// positive-HP unit whose body is current and non-empty.
    pub fn living(&self, units: &[Unit], out: &mut [usize]) -> usize {
        let mut e = 0;
        for (i, slot) in self.bodies.iter().enumerate() {
            if e >= out.len() {
                break;
            }
            let Some(b) = slot else { continue };
            let Some(u) = units.get(i) else { continue };
            if b.generation_mark == u.generation as i32 && b.count > 0 && u.alive && u.hp > 0.0 {
                out[e] = i;
                e += 1;
            }
        }
        e
    }

    /// Extracted `died(u,i,time)` (`:21291-21305`): snapshot the current body
    /// into the FIFO, dropping the oldest past 32. `pose` is `(x, y, girth,
    /// role)` as the bundle reads them at death.
    pub fn died(&mut self, generation: u32, i: usize, pose: (f32, f32, f32, u8), time: f32) {
        if self.peek(generation, i).is_none() {
            return;
        }
        let mut snap = if self.dead.len() >= MAX_DEAD {
            self.dead.remove(0)
        } else {
            DeadSnake::default()
        };
        if let Some(b) = self.peek(generation, i) {
            snap.body.copy_from(b);
        }
        snap.x = pose.0;
        snap.y = pose.1;
        snap.girth = pose.2;
        snap.role = pose.3;
        snap.time = time;
        self.dead.push(snap);
    }

    /// Extracted `clear()` (`:21306-21308`).
    pub fn clear(&mut self) {
        self.bodies.clear();
        self.dead.clear();
    }

    /// The dead FIFO, oldest first.
    pub fn dead(&self) -> &[DeadSnake] {
        &self.dead
    }
}

/// Extracted `N(t,e,n,o,r)` (`:21065-21091`): the snake-segment repulsion sum at
/// a point, writing `(sumX, sumY)` into `out` and returning the body count.
/// No production consumer exists yet; the body renderer lane uses it.
pub fn repel(w: &World, x: f32, y: f32, reach: f32, out: &mut [f32; 2]) -> u32 {
    let mut ids = [0usize; 256];
    let n = w.snakes.living(&w.units, &mut ids);
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    let mut hits = 0u32;
    for &c in &ids[..n] {
        let Some(body) = w.snakes.peek(w.units[c].generation, c) else {
            continue;
        };
        let v = reach + w.units[c].radius;
        let mut best = (x - w.units[c].pos.x).hypot(y - w.units[c].pos.y);
        if best > v + body.length {
            continue;
        }
        let (mut bx, mut by) = (w.units[c].pos.x, w.units[c].pos.y);
        let k = body.count.min((body.length / SPACING).ceil() as usize + 1);
        for q in (0..k).step_by(3) {
            let (px, py) = (body.point_x(q), body.point_y(q));
            let d = (x - px).hypot(y - py);
            if d < best {
                best = d;
                bx = px;
                by = py;
            }
        }
        if best > v {
            continue;
        }
        let a = best.max(0.001);
        sx += (x - bx) / (a * a);
        sy += (y - by) / (a * a);
        hits += 1;
    }
    *out = [sx, sy];
    hits
}
