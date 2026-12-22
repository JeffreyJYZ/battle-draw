use super::defs::{Flock, UNIT_DEFS};
use super::world::World;
use crate::{sim::fmath::Det, types::Vec2};

#[path = "formation_sync.rs"]
pub mod formation_sync;

fn brush_spacing(w: &World, members: &[usize]) -> f32 {
    UNIT_DEFS[w.units[members[0]].def].brush_spacing
}
pub fn layout_cohort(w: &mut World, g: usize, initial: bool) {
    let members: Vec<usize> = (0..w.units.len())
        .filter(|&i| w.units[i].alive && w.units[i].cohort == g as i32)
        .collect();
    let r = members.len();
    if let Some(c) = w.cohorts.get_mut(g) {
        c.laid_out = r as u32;
    }
    if r == 0 {
        return;
    }
    let c = 1.06 * brush_spacing(w, &members);
    let mut lx = 0.0f32;
    let mut hy = 0.0f32;
    for &i in &members {
        lx += w.units[i].pos.x;
        hy += w.units[i].pos.y;
    }
    lx /= r as f32;
    hy /= r as f32;
    if let Some(co) = w.cohorts.get_mut(g) {
        co.cx = lx;
        co.cy = hy;
    }
    if initial {
        let mut tsum = 0.0f32;
        let mut esum = 0.0f32;
        let mut dsum = 0.0f32;
        let mut fsum = 0.0f32;
        let mut msum = 0.0f32;
        for &i in &members {
            let n = w.units[i].pos.x - lx;
            let o = w.units[i].pos.y - hy;
            tsum += n * n;
            esum += o * o;
            dsum += n * o;
            fsum += w.units[i].facing.det_cos();
            msum += w.units[i].facing.det_sin();
        }
        let v = 0.5 * (2.0 * dsum).det_atan2(tsum - esum);
        let y = v.det_cos();
        let ww = v.det_sin();
        let mut mina = f32::INFINITY;
        let mut maxa = f32::NEG_INFINITY;
        let mut minb = f32::INFINITY;
        let mut maxb = f32::NEG_INFINITY;
        for &i in &members {
            let tx = w.units[i].pos.x - lx;
            let ey = w.units[i].pos.y - hy;
            let a = tx * y + ey * ww;
            let b = -tx * ww + ey * y;
            mina = mina.min(a);
            maxa = maxa.max(a);
            minb = minb.min(b);
            maxb = maxb.max(b);
        }
        let m_box = (maxa - mina) + c;
        let _box = (maxb - minb) + c;
        let mean_heading = msum.det_atan2(fsum);
        let spacing = brush_spacing(w, &members);
        if m_box >= 1.4 * _box {
            let a = v + std::f32::consts::PI / 2.0;
            let diff = (a - mean_heading + std::f32::consts::PI)
                .det_rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            let front = if diff.abs() <= std::f32::consts::PI / 2.0 {
                a
            } else {
                a + std::f32::consts::PI
            };
            let files = ((maxa - mina) / spacing).round() as i32 + 1;
            let files = files.max(1).min(r as i32) as u32;
            if let Some(co) = w.cohorts.get_mut(g) {
                co.front = front;
                co.files = files;
            }
        } else {
            if let Some(co) = w.cohorts.get_mut(g) {
                co.front = mean_heading;
                co.files = (r as f32).sqrt().ceil() as u32;
            }
        }
    }
    if let Some(co) = w.cohorts.get_mut(g) {
        if co.files == 0 {
            co.files = 1;
        }
        let d = co.files.max(1).min(r as u32);
        co.files = d;
    }
    let (front, files) = {
        let co = &w.cohorts[g];
        (co.front, co.files)
    };
    let d = files.max(1).min(r as u32);
    let f_rows = (r as u32).div_ceil(d);
    let mcos = front.det_cos();
    let msin = front.det_sin();
    let mut rot_x: Vec<(usize, f32)> = Vec::with_capacity(r);
    let mut rot_y_map: std::collections::HashMap<usize, f32> = std::collections::HashMap::new();
    for &i in &members {
        let tx = w.units[i].pos.x - lx;
        let ey = w.units[i].pos.y - hy;
        let rx = tx * mcos + ey * msin;
        let ry = -tx * msin + ey * mcos;
        rot_x.push((i, rx));
        rot_y_map.insert(i, ry);
    }
    rot_x.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let sorted_members: Vec<usize> = rot_x.iter().map(|x| x.0).collect();
    let mut xsum = 0.0f32;
    let mut ysum = 0.0f32;
    let mut assignments: Vec<(usize, f32, f32)> = Vec::with_capacity(r);
    for t in 0..f_rows {
        let start = (t * d) as usize;
        let end = ((t + 1) * d).min(r as u32) as usize;
        if start >= end {
            break;
        }
        let mut slice: Vec<usize> = sorted_members[start..end].to_vec();
        slice.sort_by(|a, b| {
            let ra = rot_y_map[a];
            let rb = rot_y_map[b];
            ra.partial_cmp(&rb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let slice_len = slice.len() as u32;
        for (n, &i) in slice.iter().enumerate() {
            let slot_x = ((f_rows as f32 - 1.0) / 2.0 - t as f32) * c;
            let slot_y = (n as f32 - (slice_len as f32 - 1.0) / 2.0) * c;
            assignments.push((i, slot_x, slot_y));
            xsum += slot_x;
            ysum += slot_y;
        }
    }
    let xr = xsum / r as f32;
    let yr = ysum / r as f32;
    for (i, sx, sy) in assignments {
        w.units[i].slot_x = sx - xr;
        w.units[i].slot_y = sy - yr;
    }
}
pub fn formation_delta(w: &World, i: usize, me: Vec2, cohort: i32, state: u8, f: &Flock) -> Vec2 {
    if cohort < 0 {
        return Vec2 { x: 0.0, y: 0.0 };
    }
    let charging = w
        .cohorts
        .get(cohort as usize)
        .map(|c| c.charging)
        .unwrap_or(false);
    let t = if charging {
        0.0
    } else {
        f.formation * f.formation_weight(state)
    };
    if t <= 0.0 {
        return Vec2 { x: 0.0, y: 0.0 };
    }
    let (e, nn) = if UNIT_DEFS[w.units[i].def].drilled {
        let co = &w.cohorts[cohort as usize];
        let o = co.front.det_cos();
        let s = co.front.det_sin();
        let r = w.units[i].slot_x;
        let cslot = w.units[i].slot_y;
        (
            (co.cx + o * r - s * cslot - me.x) * t,
            (co.cy + s * r + o * cslot - me.y) * t,
        )
    } else {
        let co = &w.cohorts[cohort as usize];
        (
            (w.units[i].home_x + co.off_x - me.x) * t,
            (w.units[i].home_y + co.off_y - me.y) * t,
        )
    };
    let len = (e * e + nn * nn).sqrt();
    let ws = UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0);
    if len > ws && len > 0.0 {
        Vec2 {
            x: e * ws / len,
            y: nn * ws / len,
        }
    } else {
        Vec2 { x: e, y: nn }
    }
}

#[cfg(test)]
#[path = "formation_tests.rs"]
mod tests;
