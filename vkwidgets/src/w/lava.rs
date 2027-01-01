//! Lámpara de lava: gotas que se funden dentro de un vidrio, con su tapa y su base.
use super::{Ctx, Widget};
use crate::{draw::{Canvas, Rgb, mezcla}, util::entre};

struct Gota {
    x: f32,
    y: f32,
    r: f32,
    vx: f32,
    vy: f32,
}

pub struct Lava {
    g: Vec<Gota>,
    estilo: String,
}

impl Lava {
    pub fn new(estilo: String) -> Self {
        let g = if con_vidrio(&estilo) {
            (0..7).map(|_| Gota { x: entre(0.3, 0.7), y: entre(0.1, 0.9), r: entre(0.09, 0.17), vx: entre(-0.04, 0.04), vy: entre(-0.08, 0.08) }).collect()
        } else {
            (0..7).map(|_| Gota { x: entre(0.15, 0.85), y: entre(0.15, 0.85), r: entre(0.06, 0.12), vx: entre(-0.045, 0.045), vy: entre(-0.09, 0.09) }).collect()
        };
        Lava { g, estilo }
    }
}

fn con_vidrio(estilo: &str) -> bool {
    matches!(estilo, "lámpara" | "tubo")
}

impl Widget for Lava {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        self.mover(c.w as f32, c.h as f32, cx);
        match self.estilo.as_str() {
            "lámpara" => self.vidrio(c, cx, false),
            "tubo" => self.vidrio(c, cx, true),
            "letras" => self.suelta(c, cx, true),
            _ => self.suelta(c, cx, false),
        }
        0.045
    }
}

impl Lava {
    fn mover(&mut self, w: f32, h: f32, cx: &Ctx) {
        let dt = cx.dt.min(0.1);
        // dentro del vidrio tienen menos sitio
        let (x0, y0) = if con_vidrio(&self.estilo) { (0.25, 0.08) } else { (0.1, 0.07) };
        for o in &mut self.g {
            if cx.k > 0.0 {
                // la lava se deja atraer por el cursor
                o.vx += ((cx.mx / w).clamp(0.2, 0.8) - o.x) * cx.k * dt * 1.3;
                o.vy += ((cx.my / h).clamp(0.1, 0.9) - o.y) * cx.k * dt * 1.3;
            }
            let v = o.vx.hypot(o.vy);
            let tope = 0.09 + 0.4 * cx.k;
            if v > tope {
                let f = 1.0 - (dt * 3.0).min(1.0) * (1.0 - tope / v.max(1e-6));
                o.vx *= f;
                o.vy *= f;
            }
            o.x += o.vx * dt;
            o.y += o.vy * dt;
            if o.x < x0 { o.vx = o.vx.abs() } else if o.x > 1.0 - x0 { o.vx = -o.vx.abs() }
            if o.y < y0 { o.vy = o.vy.abs() } else if o.y > 1.0 - y0 { o.vy = -o.vy.abs() }
        }
    }

    /// la lámpara con vidrio, tapa y base; `tubo` = lados rectos
    fn vidrio(&self, c: &mut Canvas, cx: &Ctx, tubo: bool) {
        let (w, h) = (c.w as f32, c.h as f32);
        let p = cx.pal;
        // el vidrio: más estrecho arriba que abajo
        let (arriba, abajo) = (h * 0.11, h * 0.83);
        let medio = |y: f32| w * if tubo { 0.3 } else { 0.2 + 0.23 * ((y - arriba) / (abajo - arriba)) };
        let paso = 3;
        let mut y = arriba as i32;
        while y < abajo as i32 {
            let v = (y as f32 - arriba) / (abajo - arriba);
            let m = medio(y as f32);
            let mut x = (w / 2.0 - m) as i32;
            while x < (w / 2.0 + m) as i32 {
                let u = x as f32 / w;
                let mut s: f32 = self.g.iter().map(|o| (o.r * o.r) / (((u - o.x) * w / h * 2.4).powi(2) + (v - o.y).powi(2) + 1e-4)).sum::<f32>() * 0.5;
                // siempre queda lava en el fondo y arriba
                s += ((v - 0.86) * 9.0).max(0.0) + ((0.07 - v) * 9.0).max(0.0);
                let borde = 1.0 - ((x as f32 - w / 2.0).abs() / m).powi(3) * 0.55;
                let liquido = mezcla([24, 23, 30], p.acc(0, 0.28), v * v);
                let col = if s > 1.0 {
                    mezcla(p.acc(0, 0.75), p.acc(0, 1.55), (s - 1.0) * 0.5).map(|k| (k as f32 * borde) as u8)
                } else {
                    mezcla(liquido, p.acc(0, 0.75), ((s - 0.8) * 5.0).max(0.0))
                };
                c.rect(x, y, paso, paso, col, 255);
                x += paso;
            }
            // brillo del vidrio
            c.rect((w / 2.0 - m * 0.72) as i32, y, 3, paso, [255; 3], 38);
            c.rect((w / 2.0 - m) as i32 - 1, y, 2, paso, p.tint(140), 200);
            c.rect((w / 2.0 + m) as i32 - 1, y, 2, paso, p.tint(140), 200);
            y += paso;
        }
        // tapa y base de metal
        let pieza = |c: &mut Canvas, y0: f32, y1: f32, a: f32, b: f32| {
            for y in y0 as i32..y1 as i32 {
                let t = (y as f32 - y0) / (y1 - y0);
                let m = a + (b - a) * t;
                for x in (w / 2.0 - m) as i32..(w / 2.0 + m) as i32 {
                    let l = 1.0 - ((x as f32 - (w / 2.0 - m * 0.35)).abs() / (m * 1.3)).min(1.0);
                    c.blend(x, y, mezcla([45, 45, 52], [205, 205, 214], l * l), 255);
                }
            }
        };
        pieza(c, h * 0.045, arriba, w * 0.11, medio(arriba) + 2.0);
        pieza(c, abajo, h * 0.89, medio(abajo) + 2.0, w * 0.24);
        pieza(c, h * 0.89, h * 0.985, w * 0.24, w * 0.46);
    }

    /// el diseño de antes: gotas sueltas sin vidrio; `letras` = hechas de caracteres
    fn suelta(&self, c: &mut Canvas, cx: &Ctx, letras: bool) {
        let (w, h) = (c.cols(), c.rows());
        let asp = w as f32 / (h as f32 * 2.0);
        let p = cx.pal;
        let col: [Rgb; 6] = [[12, 12, 15], p.acc(0, 0.32), p.acc(0, 0.5), p.acc(0, 0.7), p.acc(0, 0.9), p.acc(0, 1.1)];
        const X: [f32; 6] = [0.82, 1.0, 1.35, 1.9, 2.8, 4.5];
        let hh = c.ch / 2;
        for y in 0..h * 2 {
            let by = (y.min(2 * h - 1 - y) as f32 / (h as f32 * 0.2)).clamp(0.0, 1.0).powf(0.6);
            for x in 0..w {
                let bx = (x.min(w - 1 - x) as f32 / (w as f32 * 0.16)).clamp(0.0, 1.0).powf(0.6);
                let (u, v) = (x as f32 / w as f32, y as f32 / (2 * h) as f32);
                let s: f32 = self.g.iter().map(|o| o.r * o.r / (((u - o.x) * asp).powi(2) + (v - o.y).powi(2) + 1e-4)).sum();
                let val = s * bx * by;
                if val <= 0.84 {
                    continue;
                }
                let i = X.iter().rposition(|&a| val >= a).unwrap_or(0).min(4);
                let rgb = mezcla(col[i], col[i + 1], (val - X[i]) / (X[i + 1] - X[i]));
                if !letras {
                    c.rect(x * c.cw, y * hh, c.cw, hh, rgb, 255);
                } else if y % 2 == 0 {
                    c.cell(x, y / 2, ['.', ':', '*', '#', '@'][i], p.acc(0, 0.6 + i as f32 * 0.18), i > 2);
                }
            }
        }
    }
}
