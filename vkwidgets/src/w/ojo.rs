//! El ojo: hecho de letras, mira, parpadea y deja un campo de signos alrededor.
use super::{Ctx, Widget};
use crate::{draw::{Canvas, mezcla}, util::{entre, rnd}};

#[derive(Default)]
pub struct Ojo {
    /// "ratón" sigue el cursor cuando pasa por encima, "sola" mira por su cuenta, "fija" al frente
    mira: String,
    pupila: String,
    campo: bool,
    parpadea: bool,
    gaze: (f32, f32),
    meta: (f32, f32),
    cambio: f32,
    parpadeo: f32,
    falta: f32,
    t: f32,
}

impl Ojo {
    pub fn new(mira: String, pupila: String, campo: bool, parpadea: bool) -> Self {
        Ojo { mira, pupila, campo, parpadea, falta: 2.0, ..Default::default() }
    }
}

/// número estable de 0 a 1 para una celda (y un momento)
fn azar(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (s as u32).wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) % 10000) as f32 / 10000.0
}
fn signo(juego: &[u8], k: f32) -> char {
    juego[((k * juego.len() as f32) as usize).min(juego.len() - 1)] as char
}

impl Widget for Ojo {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        self.parpadeo = 0.28;
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let dt = cx.dt.min(0.15);
        self.t += dt;
        let (w, h) = (c.w as f32, c.h as f32);
        let (ox, oy) = (w / 2.0, h / 2.0);
        // medio ancho y media altura del ojo, en píxeles
        let aw = (w * 0.34).min(h * 0.74);
        let ah = aw * 0.52;

        if self.mira == "ratón" && cx.k > 0.05 {
            self.meta = (((cx.mx - ox) / aw).clamp(-1.0, 1.0), ((cx.my - oy) / ah).clamp(-1.0, 1.0));
        } else if self.mira == "fija" {
            self.meta = (0.0, 0.0);
        } else {
            self.cambio -= dt;
            if self.cambio <= 0.0 {
                self.cambio = entre(0.6, 2.8);
                self.meta = if rnd() < 0.3 { (0.0, 0.0) } else { (entre(-0.9, 0.9), entre(-0.7, 0.7)) };
            }
        }
        let q = 1.0 - (-dt * 11.0).exp();
        self.gaze = (self.gaze.0 + (self.meta.0 - self.gaze.0) * q, self.gaze.1 + (self.meta.1 - self.gaze.1) * q);

        if self.parpadea {
            self.falta -= dt;
            if self.falta <= 0.0 {
                self.falta = entre(2.0, 6.5);
                self.parpadeo = 0.28;
            }
        }
        self.parpadeo = (self.parpadeo - dt).max(0.0);
        // 1 abierto, cerca de 0 cerrado
        let abierto = 1.0 - (std::f32::consts::PI * (1.0 - self.parpadeo / 0.28)).sin().max(0.0) * 0.96 * (self.parpadeo > 0.0) as i32 as f32;

        let ri = ah * 0.86; // iris
        let rp = ri * 0.40; // pupila
        let ix = ox + self.gaze.0 * (aw - ri) * 0.62;
        let iy = oy + self.gaze.1 * (ah - ri * 0.7) * 1.4;
        let lento = (self.t * 2.5) as i32;
        let acento = cx.pal.acc(0, 1.0);

        for j in 0..c.rows() {
            for i in 0..c.cols() {
                let px = (i * c.cw) as f32 + c.cw as f32 / 2.0;
                let py = (j * c.ch) as f32 + c.ch as f32 / 2.0;
                let u = (px - ox) / aw;
                let dy = py - oy;
                let curva = (1.0 - u * u).max(0.0).powf(0.85);
                let arriba = -ah * curva * (abierto * 1.04 - 0.04);
                let abajo = ah * curva * (0.86 * abierto + 0.04);
                let ruido = azar(i, j, 0);
                let vivo = azar(i, j, lento + (ruido * 7.0) as i32);

                if u.abs() < 1.0 && dy >= arriba && dy <= abajo {
                    // cerca del borde: el párpado
                    let borde = (dy - arriba).min(abajo - dy);
                    let (dx, dyi) = (px - ix, py - iy);
                    let d = dx.hypot(dyi);
                    let pupila = match self.pupila.as_str() {
                        "gato" => (dx / (rp * 0.42)).powi(2) + (dyi / (ri * 0.82)).powi(2) < 1.0,
                        "anillo" => d < rp && d > rp * 0.55,
                        _ => d < rp,
                    };
                    let brillo = (dx + ri * 0.34).hypot(dyi + ri * 0.34) < ri * 0.16;
                    if borde < c.ch as f32 * 0.75 {
                        c.cell(i, j, signo(b"#%@&8", ruido), cx.pal.tint(225), true);
                    } else if brillo {
                        c.cell(i, j, signo(b"@#W", ruido), [255; 3], true);
                    } else if pupila {
                        if ruido < 0.18 {
                            c.cell(i, j, '.', cx.pal.acc(0, 0.35), false);
                        }
                    } else if d < ri {
                        // rayos del iris: el signo y la luz cambian según el ángulo
                        let ang = dyi.atan2(dx);
                        let rayo = azar((ang * 26.0) as i32, 3, 0);
                        let r = d / ri;
                        let luz = 0.55 + rayo * 0.75 + (1.0 - (r - 0.68).abs() * 3.0).max(0.0) * 0.45;
                        let col = if r > 0.88 { cx.pal.tint(235) } else { cx.pal.acc(0, luz.min(1.7)) };
                        c.cell(i, j, signo(b"$&8B0OQ#", vivo * 0.4 + rayo * 0.6), col, true);
                    } else {
                        // blanco del ojo, más oscuro hacia las esquinas y bajo el párpado
                        let sombra = (u.abs() * 0.55 + (1.0 - ((dy - arriba) / (ah * 0.7)).min(1.0)) * 0.4).min(0.85);
                        let v = (215.0 * (1.0 - sombra)) as i32 + 25;
                        let vena = u.abs() > 0.45 && azar((dy / (3.0 + u.abs() * 5.0)) as i32, (u * 4.0) as i32, 9) > 0.8 && ruido > 0.45;
                        let col = if vena { mezcla(acento, cx.pal.tint(v), 0.3) } else { cx.pal.tint(v) };
                        c.cell(i, j, signo(b":;=+oaxkhbd", (1.0 - sombra) * 0.75 + ruido * 0.25), col, false);
                    }
                } else if self.campo {
                    // campo de signos: vetas que salen del ojo y se apagan lejos
                    let ex = (px - ox) / (w / 2.0);
                    let ey = dy / (h / 2.0);
                    let lejos = ex.hypot(ey);
                    let ang = (dy * 1.9).atan2(px - ox);
                    let veta = azar((ang * 14.0 + (lejos * 5.0).sin() * 1.5) as i32, 7, 0);
                    // cuenca oscura alrededor del ojo
                    let cerca = (u * u + (dy / ah).powi(2)).sqrt();
                    let hueco = ((cerca - 1.0) / 0.4).clamp(0.0, 1.0);
                    let fuerza = (1.2 - lejos).max(0.0) * hueco * (0.4 + veta * veta * 1.2);
                    if ruido < fuerza * 2.4 {
                        let onda = 0.5 + 0.5 * (lejos * 14.0 - self.t * 2.0 + veta * 6.0).sin();
                        let col = cx.pal.acc(0, (0.22 + fuerza * 0.5 + onda * 0.25).min(1.1));
                        let juego: &[u8] = if veta > 0.72 { b"MWNHm#" } else { b".,:-~*wv^" };
                        c.cell(i, j, signo(juego, vivo), col, veta > 0.72);
                    }
                }
            }
        }
        0.045
    }
}
