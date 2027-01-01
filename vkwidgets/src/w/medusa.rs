//! Medusa de puntos que se agarra con clic y se arrastra. Nada en coordenadas de pantalla.
use super::{Ctx, Widget};
use crate::draw::Canvas;
use std::f32::consts::{FRAC_PI_2, TAU};

const ANILLOS: [u32; 9] = [1, 7, 12, 17, 21, 25, 28, 30, 30];
const RADIO: f32 = 74.0;
const N: usize = 17;

struct Hilo {
    a: f32,
    r: f32,
    s: f32,
    f: f32,
    p: [(f32, f32); N],
}

pub struct Medusa {
    pts: Vec<(f32, f32)>,
    hilos: Vec<Hilo>,
    mx: f32,
    my: f32,
    x0: f32,
    y0: f32,
    vx: f32,
    vy: f32,
    ang: f32,
    fase: f32,
    t: f32,
    cogida: bool,
    off: (f32, f32),
    surf: (i32, i32),
}

impl Medusa {
    pub fn new(pos: (i32, i32)) -> Self {
        let (mx, my) = (pos.0 as f32, pos.1 as f32);
        let mut pts = vec![];
        for (i, &n) in ANILLOS.iter().enumerate() {
            for k in 0..n {
                pts.push((i as f32 / 8.0, k as f32 / n as f32 * TAU + i as f32 * 0.37));
            }
        }
        let hilos = (0..12)
            .map(|i| {
                let brazo = i >= 8;
                let s = if brazo { 7.5 } else { 13.0 + (i * 37 % 5) as f32 };
                Hilo { a: (i % 8) as f32 / 8.0 * TAU + if brazo { 0.4 } else { 0.0 }, r: if brazo { 0.3 } else { 0.93 }, s, f: i as f32 * 1.7, p: std::array::from_fn(|j| (mx, my + 200.0 + j as f32 * s)) }
            })
            .collect();
        Medusa { pts, hilos, mx, my, x0: mx, y0: my + 200.0, vx: 0.0, vy: 0.0, ang: 0.0, fase: 0.0, t: 0.0, cogida: false, off: (0.0, 0.0), surf: (mx as i32 - 260, my as i32 - 180) }
    }
    pub fn sitio(&self) -> (i32, i32) {
        (self.mx.round() as i32, self.my.round() as i32)
    }
}

impl Widget for Medusa {
    fn lugar(&mut self) -> Option<((i32, i32), (i32, i32, i32, i32))> {
        let (cx, cy) = (self.x0 as i32 - self.surf.0, self.y0 as i32 - self.surf.1);
        // la superficie solo se mueve cuando la medusa se aleja de su centro
        if self.cogida || (cx - 260).abs() > 60 || (cy - 180).abs() > 60 {
            self.surf = (self.x0 as i32 - 260, self.y0 as i32 - 180);
        }
        let (x, y) = (self.x0 as i32 - self.surf.0 - 100, self.y0 as i32 - self.surf.1 - 95);
        Some((self.surf, if self.cogida { (0, 0, 520, 640) } else { (x, y, 200, 260) }))
    }

    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let dt = cx.dt.min(0.05);
        let (sx, sy) = (self.surf.0 as f32, self.surf.1 as f32);
        let (gx, gy) = (cx.mx + sx, cx.my + sy);
        if cx.pressed {
            if !self.cogida {
                self.cogida = true;
                self.off = (self.x0 - gx, self.y0 - gy);
            }
            self.mx = gx + self.off.0;
            self.my = gy + self.off.1;
        } else if self.cogida {
            self.cogida = false;
            let (sw, sh) = crate::pantalla();
            self.mx = (self.x0 + self.vx * 0.12).clamp(110.0, sw as f32 - 110.0);
            self.my = (self.y0 + self.vy * 0.12).clamp(140.0, sh as f32 - 200.0);
            crate::guardar_medusa(self.sitio());
        }
        self.t += dt;
        let t = self.t;
        let tx = self.mx + if self.cogida { 0.0 } else { (t * 0.37).sin() * 16.0 };
        let ty = self.my + if self.cogida { 0.0 } else { (t * 0.53).sin() * 14.0 };
        let (dx, dy) = (tx - self.x0, ty - self.y0);
        let d = dx.hypot(dy) + 0.001;
        self.fase += dt * if self.cogida { 0.95 } else { 0.4 + (d / 500.0).min(0.6) };
        let f = self.fase % 1.0;
        let pulso = if f < 0.28 { (f / 0.28 * FRAC_PI_2).sin() } else { ((f - 0.28) / 0.72 * FRAC_PI_2).cos().max(0.0).powf(1.6) };
        if self.cogida {
            let k = 1.0 - (-dt * 22.0).exp();
            let (ax, ay) = (self.x0, self.y0);
            self.x0 += dx * k;
            self.y0 += dy * k;
            let s = (dt * 14.0).min(1.0);
            self.vx += ((self.x0 - ax) / dt.max(0.001) - self.vx) * s;
            self.vy += ((self.y0 - ay) / dt.max(0.001) - self.vy) * s;
        } else {
            let fuerza = if f < 0.3 { 1.6 } else { 0.5 } * d.min(420.0) * 1.5;
            self.vx += dx / d * fuerza * dt;
            self.vy += dy / d * fuerza * dt;
            let roce = (-dt * 2.0).exp();
            self.vx *= roce;
            self.vy *= roce;
            self.x0 += self.vx * dt;
            self.y0 += self.vy * dt;
        }
        let vel = self.vx.hypot(self.vy);
        let mut meta = if vel > 22.0 { self.vx.atan2(-self.vy) * (vel / 380.0).min(1.0) } else { 0.0 };
        meta = meta.clamp(-2.1, 2.1) + (t * 0.8).sin() * 0.07;
        self.ang += (meta - self.ang) * (dt * if self.cogida { 7.0 } else { 2.4 }).min(1.0);
        let (sa, ca) = self.ang.sin_cos();
        let giro = t * 0.22;
        let p = cx.pal;
        let (x0, y0) = (self.x0, self.y0);
        let (ox, oy) = (x0 - sx, y0 - sy);
        c.sombra(ox, oy + 30.0, 376.0, 400.0, 0.9);
        let signo = |c: &mut Canvas, x: f32, y: f32, ch: char, px: f32, col: [u8; 3], a: f32| {
            c.glyph((x - sx) as i32 - 4, (y - sy) as i32 - 9, ch, px, col, (a.clamp(0.0, 1.0) * 255.0) as u32, true);
        };
        for (h, q) in self.hilos.iter_mut().enumerate() {
            let az = q.a + giro;
            let px = RADIO * q.r * (1.0 - pulso * 0.3 * q.r) * az.cos();
            let py = RADIO * 0.12 + RADIO * q.r * az.sin() * 0.2;
            q.p[0] = (x0 + px * ca - py * sa, y0 + px * sa + py * ca);
            for j in 1..N {
                let w = (t * 1.9 - j as f32 * 0.48 + q.f).sin() * (0.25 + j as f32 * 0.06);
                let ax = q.p[j].0 + w * 16.0 * dt * 3.0 - sa * 34.0 * dt;
                let ay = q.p[j].1 + ca * 34.0 * dt + 10.0 * dt;
                let (ex, ey) = (ax - q.p[j - 1].0, ay - q.p[j - 1].1);
                let l = ex.hypot(ey).max(0.001);
                q.p[j] = (q.p[j - 1].0 + ex / l * q.s, q.p[j - 1].1 + ey / l * q.s);
                let brazo = h >= 8;
                let ch = if brazo { ['§', '&', '%', '$', 'S'][j % 5] } else if j < 5 { '|' } else if j < 10 { ':' } else { '·' };
                let alfa = (1.0 - j as f32 / N as f32).max(0.0) * if az.sin() > 0.0 { 1.0 } else { 0.65 };
                signo(c, q.p[j].0, q.p[j].1, ch, if brazo { 13.0 } else { 15.0 }, p.acc(if brazo { 1 } else { 0 }, 1.0), alfa);
            }
        }
        for (i, &(u, a)) in self.pts.iter().enumerate() {
            let az = a + giro;
            let abre = 1.0 - pulso * 0.34 * u * u;
            let th = u * 1.72;
            let r = RADIO * th.min(1.62).sin() * abre * 1.12;
            let onda = if u > 0.9 { (az * 6.0 + t * 3.0).sin() * 3.5 } else { 0.0 };
            let (px, z) = (r * az.cos(), az.sin());
            let py = -RADIO * th.cos() * (1.0 + pulso * 0.16) + r * z * 0.2 + onda;
            let ch = if u > 0.95 { '~' } else if u > 0.8 { 'o' } else if u > 0.55 { ['+', '*', 'x'][i % 3] } else if u > 0.3 { ['*', '·', ':'][i % 3] } else { ['@', '%', '#'][i % 3] };
            let alfa = if z > 0.0 { 0.78 } else { 0.3 } + if u > 0.9 { 0.3 } else { 0.0 } + pulso * 0.12 * (1.0 - u);
            signo(c, x0 + px * ca - py * sa, y0 + px * sa + py * ca, ch, 14.0, p.acc(if u > 0.95 || u < 0.3 { 1 } else { 0 }, 1.0), alfa);
        }
        1.0 / 30.0
    }
}
