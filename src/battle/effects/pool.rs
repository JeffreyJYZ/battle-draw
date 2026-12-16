//! Fixed-capacity pools for presentation effects: no `Vec`, no growth, hard caps.
//!
//! Every pool is one const-sized array with a live count, so a burst can neither allocate
//! nor exceed the cap. A push past the cap is refused rather than overwriting a live effect.

use super::kinds::Pop;

/// Live particles.
///
/// Extracted: the bundle's puff ring is `1024` slots (`c3e6031.pretty.js:11649`, `:11767-11769`),
/// one ring for every kind.
pub const PARTICLES: usize = 1024;
/// Dying bodies.
///
/// Extracted: the bundle's ghost ring is sized `4000` (`:25058`, used at `:25838`); this app
/// keeps a smaller fixed slab. A ghost's own window runs to `1.55 s` (`:27220-27222`), so the
/// slab's `ttl` is that span, not the body's `1.1 s` (`:25037`).
pub const POPS: usize = 512;

/// A fixed array with a live count. A push at the cap is refused, never reallocated.
pub struct Pool<T: Copy, const N: usize> {
    pub items: [T; N],
    pub len: usize,
}

impl<T: Copy + Default, const N: usize> Default for Pool<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const N: usize> Pool<T, N> {
    pub fn new() -> Self {
        Self {
            items: [T::default(); N],
            len: 0,
        }
    }

    /// Add one entry; `false` when the pool is full.
    pub fn push(&mut self, item: T) -> bool {
        if self.len >= N {
            return false;
        }
        self.items[self.len] = item;
        self.len += 1;
        true
    }

    /// Advance and expire: whatever `expired` says goes, swap-removed so nothing shifts.
    pub fn step(
        &mut self,
        dt: f32,
        mut advance: impl FnMut(&mut T, f32),
        expired: impl Fn(&T) -> bool,
    ) {
        let mut i = 0;
        while i < self.len {
            advance(&mut self.items[i], dt);
            if expired(&self.items[i]) {
                self.items.swap(i, self.len - 1);
                self.len -= 1;
            } else {
                i += 1;
            }
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items[..self.len].iter()
    }
}

/// An age-tracked pool of dying bodies.
pub struct Pops(Pool<Pop, POPS>);

impl Pops {
    pub fn new() -> Self {
        Self(Pool::new())
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.0.len
    }

    pub fn iter(&self) -> impl Iterator<Item = &Pop> {
        self.0.iter()
    }

    /// Refresh live entries, so a corpse's remaining meat follows its sim state within a frame.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Pop> {
        self.0.items[..self.0.len].iter_mut()
    }

    /// Advance every entry and drop whichever reached its `ttl`.
    pub fn step(&mut self, dt: f32) {
        self.0.step(dt, |i, dt| i.age += dt, |i| i.age >= i.ttl);
    }

    /// Add one entry; refused at the cap. A test push with no sim corpse behind it is a fresh,
    /// uneaten body (`H = 1`).
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        x: f32,
        y: f32,
        facing: f32,
        scale: f32,
        color: (f32, f32, f32),
        phase: f32,
        brush: u32,
        burning: bool,
        hatless: bool,
    ) {
        self.spawn_death(
            x, y, facing, scale, color, phase, brush, burning, hatless, 1.0, None,
        );
    }

    /// Add one death, with the meat fraction and sim slot it must track (`c3:27633`).
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_death(
        &mut self,
        x: f32,
        y: f32,
        facing: f32,
        scale: f32,
        color: (f32, f32, f32),
        phase: f32,
        brush: u32,
        burning: bool,
        hatless: bool,
        meat: f32,
        corpse: Option<usize>,
    ) {
        let _ = self.0.push(Pop {
            x,
            y,
            facing,
            scale,
            color,
            phase,
            age: 0.0,
            // The ghost outlives the body: its own window is `0.35 + 1.2 = 1.55 s`
            // (`:27220-27222`), and the body's `1.1 s` (`:25037`) is only its handoff.
            ttl: super::GHOST_DELAY + super::GHOST_SPAN,
            brush,
            burning,
            hatless,
            meat,
            corpse,
        });
    }
}

impl Default for Pops {
    fn default() -> Self {
        Self::new()
    }
}
