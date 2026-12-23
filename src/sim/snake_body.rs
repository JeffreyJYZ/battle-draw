//! The Snake's trail body (`c3e6031.pretty.js:21121-21255`, module 620).
//!
//! [`SnakeBody`] is the ring of path points `xs`/`ys` with `head`/`count`, the
//! laid-out `length`, four meal slots and the weave state `travelled`/`weave`/
//! `sidle`. The registry that owns one per unit slot, with the dead FIFO and
//! the repulsion helper, is [`super::snake_bodies`].
//!
//! The state is exposed for a later body renderer: read a path point with
//! [`SnakeBody::point_x`]/[`SnakeBody::point_y`], walk the path at a step with
//! [`SnakeBody::sample`], and read the meal bulges from `meal_at`/`meal_size`.
//! No render geometry is invented here.

/// Extracted `r = 3` (`:21134`, `:21063`): the point spacing.
pub const SPACING: f32 = 3.0;
/// Extracted `c = 640` (`:21135`): the length cap.
pub const MAX_LENGTH: f32 = 640.0;
/// Extracted `l = Math.ceil(c / r) + 4` (`:21136`): ring capacity.
pub const CAPACITY: usize = 218;
/// Extracted `f = 4` (`:21139`): meal slots.
pub const MEALS: usize = 4;
/// Extracted `32` (`:21295`): the dead FIFO cap.
pub const MAX_DEAD: usize = 32;

/// One unit's trail (`class m`, `:21140-21255`).
#[derive(Clone)]
pub struct SnakeBody {
    /// `gen`: the unit generation this ring belongs to, -1 before any `of`.
    pub generation_mark: i32,
    pub xs: [f32; CAPACITY],
    pub ys: [f32; CAPACITY],
    pub head: usize,
    pub count: usize,
    pub length: f32,
    pub meal_at: [f32; MEALS],
    pub meal_size: [f32; MEALS],
    pub travelled: f32,
    pub weave: f32,
    pub sidle: f32,
}

impl Default for SnakeBody {
    fn default() -> Self {
        Self {
            generation_mark: -1,
            xs: [0.0; CAPACITY],
            ys: [0.0; CAPACITY],
            head: 0,
            count: 0,
            length: 0.0,
            meal_at: [-1.0; MEALS],
            meal_size: [0.0; MEALS],
            travelled: 0.0,
            weave: 0.0,
            sidle: 1.0,
        }
    }
}

impl SnakeBody {
    /// Extracted `layOut(t,e,n,o,c,f=1,m=20)` (`:21154-21180`): walk backwards
    /// from the head in `SPACING` steps, bending by the wave, then push the
    /// scratch path tail-first so `head` ends on the head point.
    pub fn lay_out(&mut self, x: f32, y: f32, heading: f32, length: f32, wave: f32, wave_len: f32) {
        self.length = length;
        self.count = 0;
        self.head = 0;
        let n = ((length / SPACING).ceil() as usize + 2).min(CAPACITY);
        let turn = std::f32::consts::TAU * wave / length.max(1.0);
        let bend = wave_len * turn;
        let mut sx = x;
        let mut sy = y;
        let mut px = [0.0f32; CAPACITY];
        let mut py = [0.0f32; CAPACITY];
        px[0] = sx;
        py[0] = sy;
        for q in 1..n {
            let s = (q as f32 - 0.5) * SPACING;
            let t = (s / wave_len.max(0.001)).min(1.0);
            let a = heading + bend * (turn * s).cos() * t * t * (3.0 - 2.0 * t);
            sx -= a.cos() * SPACING;
            sy -= a.sin() * SPACING;
            px[q] = sx;
            py[q] = sy;
        }
        for q in (0..n).rev() {
            self.push(px[q], py[q]);
        }
    }

    /// Extracted `push(t,e)` (`:21181-21186`): advance the head ring and write,
    /// keeping `count` at the capacity.
    pub fn push(&mut self, x: f32, y: f32) {
        self.head = (self.head + 1) % CAPACITY;
        self.xs[self.head] = x;
        self.ys[self.head] = y;
        if self.count < CAPACITY {
            self.count += 1;
        }
    }

    /// Extracted `track(t,e,n)` (`:21187-21200`): re-lay on a jump over 40 px,
    /// else push one `SPACING` point per 3 px the head moved.
    pub fn track(&mut self, x: f32, y: f32, heading: f32) {
        if self.count == 0 {
            self.lay_out(x, y, heading, self.length, 0.0, 20.0);
            return;
        }
        let mut ox = self.xs[self.head];
        let mut oy = self.ys[self.head];
        let mut d = (x - ox).hypot(y - oy);
        if d > 40.0 {
            self.lay_out(x, y, heading, self.length, 0.0, 20.0);
            return;
        }
        while d >= SPACING {
            ox += ((x - ox) / d) * SPACING;
            oy += ((y - oy) / d) * SPACING;
            self.push(ox, oy);
            d -= SPACING;
        }
    }

    /// Extracted `pointX(t)` (`:21201-21203`): ring index from the head back.
    pub fn point_x(&self, t: usize) -> f32 {
        self.xs[(self.head + 2 * CAPACITY - t) % CAPACITY]
    }

    /// Extracted `pointY(t)` (`:21204-21206`).
    pub fn point_y(&self, t: usize) -> f32 {
        self.ys[(self.head + 2 * CAPACITY - t) % CAPACITY]
    }

    /// Extracted `sample(t,e,n,o,r,c)` (`:21207-21239`): walk the path from
    /// `(x,y)`, writing one point every `step` px up to `length`. Returns the
    /// number written, 1 (the start) at minimum.
    pub fn sample(
        &self,
        x: f32,
        y: f32,
        step: f32,
        ox: &mut [f32],
        oy: &mut [f32],
        od: &mut [f32],
    ) -> usize {
        let length = self.length;
        ox[0] = x;
        oy[0] = y;
        od[0] = 0.0;
        let mut h = 1;
        let (mut dx, mut dy) = (x, y);
        let mut walked = 0.0;
        let mut next = length.min(step);
        let mut done = false;
        for t in 0..self.count {
            if h >= ox.len() || done {
                break;
            }
            let px = self.point_x(t);
            let py = self.point_y(t);
            let seg = (px - dx).hypot(py - dy);
            if seg <= 1e-4 {
                continue;
            }
            while walked + seg >= next && h < ox.len() {
                let f = (next - walked) / seg;
                ox[h] = dx + (px - dx) * f;
                oy[h] = dy + (py - dy) * f;
                od[h] = next;
                h += 1;
                if next >= length {
                    done = true;
                    break;
                }
                next = length.min(next + step);
            }
            walked += seg;
            dx = px;
            dy = py;
        }
        h
    }
}

#[path = "snake_body_meal.rs"]
mod meal;
