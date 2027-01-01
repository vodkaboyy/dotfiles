use super::{Ctx, Widget};
use crate::{draw::Canvas, util::{entre, pick, rnd}};
use std::f32::consts::TAU;

const CRECE: f32 = 45.0;
const VIVE: f32 = 240.0;
const CAE: f32 = 10.0;

#[derive(Clone, Copy)]
struct P {
    t: f32,
    x: i32,
    y: i32,
    s: char,
    tipo: u8, // 0 tronco, 1 rama, 2 hoja
    q: f32,
    ido: bool,
}

pub struct Bonsai {
    c: Vec<P>,
    petalos: Vec<(f32, f32, f32)>,
    s: f32,
    size: (i32, i32),
}

struct Arbol {
    w: i32,
    base: i32,
    cx: i32,
    c: Vec<P>,
}

impl Arbol {
    fn hojas(&mut self, x: i32, y: i32, t: f32, n: u32) {
        for _ in 0..n {
            let gauss = |s: f32| (-2.0 * rnd().max(1e-6).ln()).sqrt() * (TAU * rnd()).cos() * s;
        for _ in 0..2 {
            let a = (x as f32 + gauss(3.2)).round() as i32;
            let b = (y as f32 + gauss(1.15)).round() as i32;
            if a >= 0 && a < self.w && b >= 0 && b < self.base - 2 {
                self.c.push(P { t: t + entre(0.02, 0.16), x: a, y: b, s: pick("&&&%@@#*"), tipo: 2, q: rnd(), ido: false });
            }
        }
        }
    }
    fn rama(&mut self, mut x: i32, mut y: i32, dx: i32, mut vida: i32, mut t: f32, dt: f32, k: u8) {
        while vida > 0 {
            vida -= 1;
            t += dt;
            let (mx, my);
            if k == 0 {
                mx = if y < self.base - 3 { [-1, 0, 0, 1][(rnd() * 4.0) as usize % 4] } else { 0 };
                my = if rnd() < 0.62 { -1 } else { 0 };
            } else {
                mx = dx * if rnd() < 0.33 { 2 } else { 1 };
                my = if vida > 2 { if rnd() < 0.4 { -1 } else { 0 } } else if rnd() < 0.33 { 1 } else { 0 };
            }
            x += mx;
            y = (y + my).min(self.base - 2);
            if k == 0 {
                x = x.clamp(self.cx - 6, self.cx + 6);
            }
            if !(x >= 2 && x < self.w - 2 && y >= 2) {
                break;
            }
            let s = if k == 0 || my != 0 { if mx == 0 { '|' } else if mx > 0 { '/' } else { '\\' } } else { '~' };
            self.c.push(P { t, x, y, s, tipo: if k == 0 { 0 } else { 1 }, q: 0.5 + 0.5 * rnd(), ido: false });
            if k == 0 {
                self.c.push(P { t: t + 0.05, x: x - 1, y, s: pick("|/┃"), tipo: 0, q: 0.4, ido: false });
                self.c.push(P { t: t + 0.08, x: x + 1, y, s: pick("|\\┃"), tipo: 0, q: 0.8, ido: false });
                if y as f32 > self.base as f32 * 0.55 {
                    self.c.push(P { t: t + 0.15, x: x + 1, y, s: pick("|\\"), tipo: 0, q: 0.6, ido: false });
                }
                if vida % 3 == 1 && y < self.base - 4 {
                    let lado = if rnd() < 0.5 { -1 } else { 1 };
                    self.rama(x, y, lado, 5 + (rnd() * 8.0) as i32, t, 0.011, 1);
                }
            } else if vida % 4 == 0 {
                self.hojas(x, y, t, 5);
            }
        }
        self.hojas(x, y, t, if k != 0 { 17 } else { 22 });
    }
}

impl Bonsai {
    pub fn new() -> Self {
        Bonsai { c: vec![], petalos: vec![], s: 0.0, size: (0, 0) }
    }
    fn plantar(&mut self, w: i32, h: i32) {
        let base = h - 4;
        let mut a = Arbol { w, base, cx: w / 2, c: vec![] };
        let l = (h as f32 * 1.1) as i32;
        a.rama(a.cx, base - 1, 0, l, 0.0, 0.80 / l.max(1) as f32, 0);
        let m = a.c.iter().map(|p| p.t).fold(0.001, f32::max);
        for p in &mut a.c {
            p.t /= m;
        }
        a.c.sort_by(|a, b| a.t.total_cmp(&b.t));
        self.c = a.c;
        self.petalos.clear();
        self.s = 0.0;
        self.size = (w, h);
    }
}

impl Widget for Bonsai {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.cols(), c.rows());
        if self.size != (w, h) || self.s > CRECE + VIVE + CAE {
            self.plantar(w, h);
        }
        self.s += cx.dt;
        let (base, centro) = (h - 4, w / 2);
        let p = cx.pal;
        let hasta = (self.s / CRECE).powf(0.85).min(1.0);
        if self.s > CRECE + VIVE {
            // se deshoja poco a poco
            let n = self.c.len();
            for _ in 0..(n as f32 * cx.dt / CAE * 2.0) as usize + 1 {
                let i = (rnd() * n as f32) as usize % n.max(1);
                self.c[i].ido = true;
            }
        }
        let (mx, my) = (cx.mx / c.cw as f32, cx.my / c.ch as f32);
        let visto = self.c.partition_point(|q| q.t <= hasta);
        let mut toca = vec![];
        for q in &self.c[..visto] {
            if q.ido {
                continue;
            }
            let (mut col, mut s, mut b) = match q.tipo {
                2 => (if q.q > 0.72 { p.acc(1, 1.0) } else if q.q > 0.3 { p.acc(0, 1.0) } else { p.acc(3, 1.0) }, q.s, false),
                0 => (p.tint(165 + (40.0 * q.q) as i32), q.s, false),
                _ => (p.tint(125 + (40.0 * q.q) as i32), q.s, false),
            };
            if q.tipo == 2 {
                if cx.k > 0.2 && (q.x as f32 - mx).hypot((q.y as f32 - my) * 2.0) < 8.0 {
                    toca.push((q.x as f32, q.y as f32));
                    col = p.acc(0, 1.45);
                    b = true;
                    if rnd() < 0.3 {
                        s = pick("&%@*");
                    }
                } else if rnd() < 0.002 {
                    col = p.acc(1, 1.0);
                    s = pick("&%@*");
                }
            }
            c.cell(q.x, q.y, s, col, b);
        }
        // maceta con tierra y musgo
        let tierra = "▁▂▃▂▁▂▄▅▆▅▄▂▁▂▃▂▁▂▁";
        c.text(centro - 9, base - 1, tierra, p.acc(3, 1.0), false);
        for (i, l) in ["▛▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▜", " ▜▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▛ ", "  ▝▀▜▛▀▀▀▀▀▀▀▀▀▀▀▜▛▀▘  "].iter().enumerate() {
            c.text(centro - 12, base + i as i32, l, p.tint(if i == 1 { 105 } else { 175 }), false);
        }
        // pétalos que caen meciéndose
        if !toca.is_empty() && self.petalos.len() < 14 && rnd() < 0.3 {
            let (x, y) = toca[(rnd() * toca.len() as f32) as usize % toca.len()];
            self.petalos.push((x, y + 1.0, rnd() * 6.0));
        }
        if visto > 60 && rnd() < 0.035 {
            let q = self.c[(rnd() * visto as f32) as usize % visto];
            if q.tipo == 2 {
                self.petalos.push((q.x as f32, q.y as f32 + 1.0, rnd() * 6.0));
            }
        }
        let paso = (cx.dt * 12.0).min(2.0);
        for q in &mut self.petalos {
            q.1 += 0.16 * paso;
            q.2 += 0.22 * paso;
            let x = (q.0 + q.2.sin() * 2.0) as i32;
            if (q.1 as i32) < base {
                c.cell(x, q.1 as i32, '*', p.acc(1, 1.0), false);
            }
        }
        self.petalos.retain(|q| (q.1 as i32) < base);
        1.0 / 12.0
    }
}
