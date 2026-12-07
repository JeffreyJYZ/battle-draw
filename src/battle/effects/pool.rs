//! Fixed-capacity pools for presentation effects: no `Vec`, no growth, hard caps.
//!
//! Every pool is one const-sized array with a live count, so a burst can neither allocate
//! nor exceed the cap. A push past the cap is refused rather than overwriting a live effect.
//! The reference keeps a 1024-slot ring (`c3e6031.pretty.js:11764-11808`); the caps here
//! are smaller and documented beside each pool.

use super::kinds::{Mark, Pop, TrailSample};

/// Live particles; the reference's ring holds 1024 slots.
pub const PARTICLES: usize = 512;
/// Projectile trail samples.
pub const TRAILS: usize = 256;
/// Impact marks.
pub const MARKS: usize = 64;
/// Dying-unit pops.
pub const POPS: usize = 64;

/// Downward pull on particles, px/s².
pub const GRAVITY: f32 = 220.0;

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

/// One age-tracked pool: length, iteration and one-step expiry, so each type stays small.
macro_rules! aged_pool {
    ($name:ident, $item:ty, $cap:expr, $doc:literal) => {
        #[doc = $doc]
        pub struct $name(Pool<$item, $cap>);

        impl $name {
            pub fn new() -> Self {
                Self(Pool::new())
            }

            #[cfg(test)]
            pub fn len(&self) -> usize {
                self.0.len
            }

            pub fn iter(&self) -> impl Iterator<Item = &$item> {
                self.0.iter()
            }

            /// Advance every entry and drop whichever reached its `ttl`.
            pub fn step(&mut self, dt: f32) {
                self.0.step(dt, |i, dt| i.age += dt, |i| i.age >= i.ttl);
            }

            /// Add one entry; refused at the cap.
            pub fn push(&mut self, item: $item) {
                let _ = self.0.push(item);
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

aged_pool!(Trails, TrailSample, TRAILS, "Projectile trail samples.");
aged_pool!(
    Marks,
    Mark,
    MARKS,
    "Impact marks, one per projectile that stopped."
);
aged_pool!(
    Pops,
    Pop,
    POPS,
    "Dying-unit pops, over an already-dead unit."
);

impl Trails {
    pub fn spawn(&mut self, x: f32, y: f32, ttl: f32, kind: u8) {
        self.push(TrailSample {
            x,
            y,
            age: 0.0,
            ttl,
            kind,
        });
    }
}

impl Marks {
    pub fn spawn(&mut self, x: f32, y: f32, ttl: f32, kind: u8) {
        self.push(Mark {
            x,
            y,
            age: 0.0,
            ttl,
            kind,
        });
    }
}

impl Pops {
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        x: f32,
        y: f32,
        facing: f32,
        scale: f32,
        brush: u32,
        team: u8,
        ttl: f32,
    ) {
        self.push(Pop {
            x,
            y,
            facing,
            scale,
            brush,
            team,
            age: 0.0,
            ttl,
        });
    }
}
