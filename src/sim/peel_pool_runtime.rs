impl PeelPool {
    pub fn fling_all(&mut self, center: Vec2, radius: f32, w: &mut World) {
        let reach = radius * FLING_REACH;
        for o in 0..self.high {
            if self.alive[o] == 0 {
                continue;
            }
            let dx = self.x[o] - center.x;
            let dy = self.y[o] - center.y;
            let d = dx.hypot(dy);
            if d >= reach {
                continue;
            }
            let (mut l, mut h) = (dx, dy);
            if d < 0.001 {
                let a = w.rng.next_f32() * std::f32::consts::TAU;
                l = a.cos();
                h = a.sin();
            } else {
                l /= d;
                h /= d;
            }
            self.fling(o, l, h, FLING_SPEED * (1.0 - d / reach));
        }
    }
    pub fn step(
        &mut self,
        dt: f32,
        width: f32,
        height: f32,
        radius: f32,
        solid: impl Fn(f32, f32) -> bool,
    ) {
        let dry = (1.0 - 4.0 * dt).max(0.0);
        let wet = (1.0 - 12.0 * dt).max(0.0);
        for l in 0..self.high {
            if self.alive[l] == 0 {
                continue;
            }
            if self.cool[l] > 0.0 {
                self.cool[l] -= dt;
            }
            if self.vx[l] == 0.0 && self.vy[l] == 0.0 {
                continue;
            }
            let h = (self.x[l] + self.vx[l] * dt).clamp(radius, width - radius);
            let d = (self.y[l] + self.vy[l] * dt).clamp(radius, height - radius);
            if solid(h, d) {
                self.vx[l] = 0.0;
                self.vy[l] = 0.0;
                continue;
            }
            self.angle[l] += (self.vx[l].hypot(self.vy[l]) / 170.0) * 12.0 * dt;
            self.x[l] = h;
            self.y[l] = d;
            let f = if self.afloat[l] == 1 { wet } else { dry };
            self.vx[l] *= f;
            self.vy[l] *= f;
            if self.vx[l] * self.vx[l] + self.vy[l] * self.vy[l] < 25.0 {
                self.vx[l] = 0.0;
                self.vy[l] = 0.0;
            }
        }
    }
    pub fn update_afloat_quiet(&mut self, w: &World) {
        for i in 0..self.high {
            if self.alive[i] == 0 {
                continue;
            }
            let floating = w.depth_at(Vec2 {
                x: self.x[i],
                y: self.y[i],
            }) >= DEEP_LEVEL
                && !w.ice.frozen_at(
                    Vec2 {
                        x: self.x[i],
                        y: self.y[i],
                    },
                    &w.water,
                );
            self.afloat[i] = if floating { 1 } else { 0 };
        }
    }
    pub fn apply_with(&mut self, w: &mut World) {
        let n = w.water.cells() > 0;
        for o in 0..self.high {
            if self.alive[o] == 0 {
                continue;
            }
            // afloat transition
            let floating = n
                && w.depth_at(Vec2 {
                    x: self.x[o],
                    y: self.y[o],
                }) >= DEEP_LEVEL
                && !w.ice.frozen_at(
                    Vec2 {
                        x: self.x[o],
                        y: self.y[o],
                    },
                    &w.water,
                );
            if floating && self.afloat[o] == 0 {
                splash_puff(
                    w,
                    Vec2 {
                        x: self.x[o],
                        y: self.y[o],
                    },
                    -FRAC_PI_2,
                    PEEL_SPLASH_SIZE,
                );
                w.sounds
                    .emit_at(Sfx::Splash, PEEL_SPLASH_SIZE, self.x[o], w.w);
            }
            self.afloat[o] = if floating { 1 } else { 0 };
            if floating || self.cool[o] > 0.0 {
                continue;
            }
            let x = self.x[o];
            let k = self.y[o];
            // query units within 6+radius (unit radius unknown; use peel? use 6 + 0? spec 6+radius unit). We'll check all units with dist <= 6+unit.radius
            let mut hit = false;
            for r in 0..w.units.len() {
                if !w.units[r].alive
                    || w.units[r].hp <= 0.0
                    || w.units[r].z > 0.0
                    || w.units[r].vz > 0.0
                    || w.units[r].slime.leaping
                    || w.units[r].dragon.leaping
                    || w.units[r].stance.climb > 0.0
                {
                    continue;
                }
                if w.units[r].is_prop() {
                    continue;
                }
                let aquatic = crate::sim::defs_table::swims_for(
                    &crate::sim::defs::UNIT_DEFS[w.units[r].def].name,
                );
                if aquatic && n && w.depth_at(w.units[r].pos) >= DEEP_LEVEL {
                    continue;
                }
                let speed = (w.units[r].vel.x * w.units[r].vel.x
                    + w.units[r].vel.y * w.units[r].vel.y)
                    .sqrt();
                if speed < SPEED_GATE {
                    continue;
                }
                let wq = 6.0 + w.units[r].radius;
                let ddx = w.units[r].pos.x - x;
                let ddy = w.units[r].pos.y - k;
                if ddx * ddx + ddy * ddy > wq * wq {
                    continue;
                }
                // kick
                let h = speed;
                let ux = w.units[r].vel.x / h;
                let uy = w.units[r].vel.y / h;
                // peel kick
                self.kick(o, ux, uy, KICK_COOL, KICK_ANGLE * w.rng.signed());
                // toss (bundle T: w=70, x=260)
                crate::sim::toss::toss(w, r, ux, uy, 70.0, 260.0);
                // stun
                if w.units[r].stun < STUN {
                    w.units[r].stun = STUN;
                }
                // voice/sound
                let who = crate::sim::voices::who(&w.units[r]);
                let _ = who;
                w.sounds
                    .emit_source(Sfx::Slip, 1.0, x, w.w, crate::audio::Who::NONE);
                hit = true;
                break;
            }
            let _ = hit;
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = usize> {
        (0..self.high).filter(|&i| self.alive[i] == 1)
    }
}
