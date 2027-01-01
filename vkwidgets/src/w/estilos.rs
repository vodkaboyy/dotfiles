//! Variaciones de estilo y widgets nuevos.
use super::{Ctx, Widget, modern::local};
use crate::{draw::{Canvas, Rgb, mezcla}, util::{self, entre, rnd}};
use std::{f32::consts::{FRAC_PI_2, PI, TAU}, time::Instant};

const BLANCO: Rgb = [238, 238, 240];
const GRIS: Rgb = [140, 140, 148];
const HUECO: Rgb = [52, 52, 58];
const FONDO: Rgb = [0x17, 0x17, 0x1a];
const MES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const DIA: [&str; 7] = ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"];

/// punto de un círculo; frac 0..1 empezando arriba y en el sentido del reloj
fn giro(m: (f32, f32), frac: f32, r: f32) -> (f32, f32) {
    let a = frac * TAU - FRAC_PI_2;
    (m.0 + a.cos() * r, m.1 + a.sin() * r)
}
fn aro(c: &mut Canvas, m: (f32, f32), r: f32, grosor: f32, lleno: f32, col: Rgb) {
    let n = (r * 1.2) as i32 + 24;
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        c.linea(giro(m, a, r), giro(m, b, r), grosor, if a < lleno { col } else { HUECO });
    }
}

// ── reloj ────────────────────────────────────────────
pub struct Reloj(pub String);

const SEG: [u8; 10] = [0b1111110, 0b0110000, 0b1101101, 0b1111001, 0b0110011, 0b1011011, 0b1011111, 0b1110000, 0b1111111, 0b1111011];
fn siete(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, d: u32, col: Rgb) {
    let g = w * 0.16;
    let m = y + h / 2.0;
    let tramos = [((x + g, y), (x + w - g, y)), ((x + w, y + g), (x + w, m - g)), ((x + w, m + g), (x + w, y + h - g)), ((x + g, y + h), (x + w - g, y + h)), ((x, m + g), (x, y + h - g)), ((x, y + g), (x, m - g)), ((x + g, m), (x + w - g, m))];
    for (i, (a, b)) in tramos.iter().enumerate() {
        let on = SEG[d as usize % 10] >> (6 - i) & 1 == 1;
        c.linea(*a, *b, g * 0.85, if on { col } else { [36, 36, 42] });
    }
}

/// la hora dicha con palabras, de cinco en cinco minutos
fn en_palabras(h: i32, m: i32) -> Vec<String> {
    const N: [&str; 13] = ["doce", "una", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce"];
    let paso = (m + 2) / 5 * 5;
    let (h, paso, menos) = match paso {
        0..=30 => (h, paso, false),
        60 => (h + 1, 0, false),
        _ => (h + 1, 60 - paso, true),
    };
    let h = (h % 12) as usize;
    let cabeza = if h == 1 { "es la" } else { "son las" };
    let resto = match paso {
        0 => "en punto".to_string(),
        15 => format!("{} cuarto", if menos { "menos" } else { "y" }),
        30 => "y media".to_string(),
        p => format!("{} {}", if menos { "menos" } else { "y" }, match p { 5 => "cinco", 10 => "diez", 20 => "veinte", _ => "veinticinco" }),
    };
    vec![cabeza.to_string(), N[if h == 0 { 12 } else { h }].to_string(), resto]
}

impl Widget for Reloj {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let t = local();
        let (w, h) = (c.w as f32, c.h as f32);
        let ac = cx.pal.acc(0, 1.0);
        let fecha = format!("{} {} de {}", DIA[t.tm_wday as usize], t.tm_mday, MES[t.tm_mon as usize]);
        match self.0.as_str() {
            "digital" => {
                let dw = w * 0.15;
                let dh = h * 0.6;
                let y = h * 0.12;
                let hm = [t.tm_hour / 10, t.tm_hour % 10, t.tm_min / 10, t.tm_min % 10];
                for (i, d) in hm.iter().enumerate() {
                    let x = w * [0.07, 0.27, 0.58, 0.78][i];
                    siete(c, x, y, dw, dh, *d as u32, if i < 2 { BLANCO } else { ac });
                }
                if t.tm_sec % 2 == 0 {
                    for k in [0.34, 0.66] {
                        c.redondo(w * 0.5 - 6.0, y + dh * k - 6.0, 12.0, 12.0, 6.0, ac, 255);
                    }
                }
                c.centrado(w / 2.0, h * 0.82, &fecha, h * 0.09, GRIS, false);
            }
            "binario" => {
                let d = [t.tm_hour / 10, t.tm_hour % 10, t.tm_min / 10, t.tm_min % 10, t.tm_sec / 10, t.tm_sec % 10];
                let paso = (w / 7.0).min(h / 4.6);
                for (i, v) in d.iter().enumerate() {
                    let x = w / 2.0 + (i as f32 - 2.5) * paso * 1.05 + ((i / 2) as f32 - 1.0) * paso * 0.25;
                    for bit in 0..4 {
                        let y = h * 0.5 + (1.5 - bit as f32) * paso * 0.9 - paso * 0.15;
                        let on = v >> bit & 1 == 1;
                        c.redondo(x - paso * 0.34, y - paso * 0.34, paso * 0.68, paso * 0.68, paso * 0.34, if on { if i < 2 { BLANCO } else { ac } } else { HUECO }, 255);
                    }
                }
                c.centrado(w / 2.0, h - paso * 0.5, &format!("{:02}:{:02}:{:02}", t.tm_hour, t.tm_min, t.tm_sec), paso * 0.34, GRIS, false);
            }
            "palabras" => {
                let l = en_palabras(t.tm_hour, t.tm_min);
                c.letra(22.0, h * 0.08, &l[0], h * 0.14, GRIS, false);
                c.letra(22.0, h * 0.25, &l[1], h * 0.34, ac, true);
                c.letra(22.0, h * 0.64, &l[2], h * 0.17, BLANCO, false);
                c.letra(22.0, h * 0.86, &fecha, h * 0.08, GRIS, false);
            }
            // aros: horas, minutos y segundos
            _ => {
                let m = (w / 2.0, h / 2.0);
                let r = w.min(h) / 2.0 - 12.0;
                aro(c, m, r, r * 0.09, t.tm_sec as f32 / 60.0, GRIS);
                aro(c, m, r * 0.83, r * 0.1, (t.tm_min as f32 + t.tm_sec as f32 / 60.0) / 60.0, ac);
                aro(c, m, r * 0.66, r * 0.1, ((t.tm_hour % 12) as f32 + t.tm_min as f32 / 60.0) / 12.0, BLANCO);
                c.centrado(m.0, m.1 - r * 0.2, &format!("{:02}:{:02}", t.tm_hour, t.tm_min), r * 0.3, BLANCO, true);
                c.centrado(m.0, m.1 + r * 0.17, &format!("{} {}", &DIA[t.tm_wday as usize].chars().take(3).collect::<String>(), t.tm_mday), r * 0.14, GRIS, false);
            }
        }
        1.0
    }
}

// ── calendario ───────────────────────────────────────
pub struct Agenda(pub String);
fn dias_mes(anio: i32, mes: usize) -> i32 {
    let bis = anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0);
    [31, if bis { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][mes]
}
/// día de la semana del 1 de ese mes (lunes = 0)
fn primero(anio: i32, mes: usize) -> i32 {
    let y = if mes < 2 { anio - 1 } else { anio };
    ((y + y / 4 - y / 100 + y / 400 + [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][mes] + 1) % 7 + 6) % 7
}
impl Widget for Agenda {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let t = local();
        let (w, h) = (c.w as f32, c.h as f32);
        let (anio, mes) = (t.tm_year + 1900, t.tm_mon as usize);
        let ac = cx.pal.acc(0, 1.0);
        match self.0.as_str() {
            "semana" => {
                let lunes = t.tm_mday - (t.tm_wday + 6) % 7;
                c.letra(w * 0.05, h * 0.1, &format!("{} {anio}", MES[mes]), h * 0.13, GRIS, false);
                for i in 0..7 {
                    let mut d = lunes + i;
                    if d < 1 {
                        d += dias_mes(if mes == 0 { anio - 1 } else { anio }, (mes + 11) % 12);
                    } else if d > dias_mes(anio, mes) {
                        d -= dias_mes(anio, mes);
                    }
                    let x = w * (0.05 + 0.9 * (i as f32 + 0.5) / 7.0);
                    let hoy = d == t.tm_mday;
                    if hoy {
                        c.redondo(x - w * 0.055, h * 0.32, w * 0.11, h * 0.58, w * 0.03, ac, 255);
                    }
                    c.centrado(x, h * 0.41, ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"][i as usize], h * 0.11, if hoy { FONDO } else { GRIS }, false);
                    c.centrado(x, h * 0.6, &d.to_string(), h * 0.2, if hoy { FONDO } else { BLANCO }, true);
                }
            }
            "hoy" => {
                c.redondo(w * 0.08, h * 0.07, w * 0.84, h * 0.2, 12.0, ac, 255);
                c.centrado(w / 2.0, h * 0.115, MES[mes], h * 0.09, FONDO, true);
                c.centrado(w / 2.0, h * 0.31, &t.tm_mday.to_string(), h * 0.38, BLANCO, true);
                c.centrado(w / 2.0, h * 0.75, DIA[t.tm_wday as usize], h * 0.09, ac, false);
                c.centrado(w / 2.0, h * 0.87, &format!("día {} de {anio}", t.tm_yday + 1), h * 0.055, GRIS, false);
            }
            // el año entero
            _ => {
                c.centrado(w / 2.0, h * 0.025, &anio.to_string(), h * 0.055, ac, true);
                for m in 0..12 {
                    let (bx, by) = (w * 0.025 + (m % 4) as f32 * w * 0.24, h * 0.12 + (m / 4) as f32 * h * 0.29);
                    let paso = w * 0.23 / 7.0;
                    c.letra(bx, by, MES[m], h * 0.032, if m == mes { ac } else { BLANCO }, true);
                    for d in 1..=dias_mes(anio, m) {
                        let p = primero(anio, m) + d - 1;
                        let (x, y) = (bx + (p % 7) as f32 * paso + paso / 2.0, by + h * 0.048 + (p / 7) as f32 * h * 0.038);
                        let hoy = m == mes && d == t.tm_mday;
                        if hoy {
                            c.redondo(x - paso * 0.5, y - 1.0, paso, h * 0.034, 5.0, ac, 255);
                        }
                        c.centrado(x, y, &d.to_string(), h * 0.024, if hoy { FONDO } else if p % 7 > 4 { GRIS } else { [200; 3] }, hoy);
                    }
                }
            }
        }
        10.0
    }
}

// ── cronómetro y pomodoro ────────────────────────────
pub struct Cronometro {
    pomodoro: bool,
    acumulado: f32,
    corre: Option<Instant>,
    descanso: bool,
    vueltas: u32,
}
impl Cronometro {
    pub fn new(pomodoro: bool) -> Self {
        Cronometro { pomodoro, acumulado: 0.0, corre: None, descanso: false, vueltas: 0 }
    }
    fn lleva(&self) -> f32 {
        self.acumulado + self.corre.map(|t| t.elapsed().as_secs_f32()).unwrap_or(0.0)
    }
}
impl Widget for Cronometro {
    fn click(&mut self, _: f32, _: f32, _: f32, derecho: bool) {
        if derecho {
            *self = Cronometro::new(self.pomodoro);
        } else if self.corre.is_some() {
            self.acumulado = self.lleva();
            self.corre = None;
        } else {
            self.corre = Some(Instant::now());
        }
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.w as f32, c.h as f32);
        let m = (w / 2.0, h / 2.0);
        let r = w.min(h) / 2.0 - 20.0;
        let ac = cx.pal.acc(0, 1.0);
        let mut s = self.lleva();
        let (lleno, titulo) = if self.pomodoro {
            let tope = if !self.descanso { 25.0 * 60.0 } else if self.vueltas % 4 == 0 { 15.0 * 60.0 } else { 5.0 * 60.0 };
            if s >= tope {
                crate::lanzar("notify-send", &["Pomodoro", if self.descanso { "Se acabó el descanso" } else { "Toca descansar" }]);
                if !self.descanso {
                    self.vueltas += 1;
                }
                self.descanso = !self.descanso;
                self.acumulado = 0.0;
                self.corre = None;
                s = 0.0;
            }
            let lleno = 1.0 - s / tope;
            s = (tope - s).max(0.0);
            (lleno, format!("{} · {}", if self.descanso { "descanso" } else { "concentración" }, self.vueltas))
        } else {
            ((s % 60.0) / 60.0, "cronómetro".to_string())
        };
        aro(c, m, r, 10.0, lleno, if self.descanso { BLANCO } else { ac });
        let texto = if s >= 3600.0 { format!("{}:{:02}:{:02}", s as u32 / 3600, s as u32 / 60 % 60, s as u32 % 60) } else { format!("{:02}:{:02}", s as u32 / 60, s as u32 % 60) };
        c.centrado(m.0, m.1 - r * 0.28, &texto, r * 0.38, BLANCO, true);
        c.centrado(m.0, m.1 + r * 0.16, &titulo, r * 0.12, GRIS, false);
        c.centrado(m.0, m.1 + r * 0.4, if self.corre.is_some() { "clic: pausar" } else { "clic: empezar" }, r * 0.11, ac, false);
        if self.corre.is_some() { 0.2 } else { 1.0 }
    }
}

// ── equipo: anillos y gráfica ────────────────────────
#[derive(Default)]
pub struct Equipo {
    grafica: bool,
    cpu0: (u64, u64),
    red0: u64,
    v: [f32; 3],
    suave: [f32; 3],
    hist: Vec<(f32, f32)>,
    red: f32,
    espera: f32,
}
impl Equipo {
    pub fn new(grafica: bool) -> Self {
        Equipo { grafica, ..Default::default() }
    }
}
impl Widget for Equipo {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        crate::lanzar(&crate::home(".local/bin/btop-grande").display().to_string(), &[]);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let dt = cx.dt.min(2.0);
        self.espera -= dt;
        if self.espera <= 0.0 {
            self.espera = 1.0;
            let st = util::rd("/proc/stat");
            let n: Vec<u64> = st.lines().next().unwrap_or("").split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
            let a = (n.iter().sum::<u64>(), n.get(3).unwrap_or(&0) + n.get(4).unwrap_or(&0));
            self.v[0] = 1.0 - a.1.saturating_sub(self.cpu0.1) as f32 / a.0.saturating_sub(self.cpu0.0).max(1) as f32;
            self.cpu0 = a;
            (self.v[1], self.v[2]) = util::ram_disco();
            let total: u64 = util::rd("/proc/net/dev").lines().skip(2).filter_map(|l| l.split_once(':')).filter(|(n, _)| std::path::Path::new(&format!("/sys/class/net/{}/device", n.trim())).exists()).filter_map(|(_, x)| x.split_whitespace().next()?.parse::<u64>().ok()).sum();
            self.red = if self.red0 > 0 { total.saturating_sub(self.red0) as f32 } else { 0.0 };
            self.red0 = total;
            self.hist.push((self.v[0], self.v[1]));
            if self.hist.len() > 60 {
                self.hist.remove(0);
            }
        }
        for i in 0..3 {
            self.suave[i] += (self.v[i] - self.suave[i]) * (1.0 - (-dt * 6.0).exp());
        }
        let (w, h) = (c.w as f32, c.h as f32);
        let ac = cx.pal.acc(0, 1.0);
        if self.grafica {
            c.letra(20.0, 14.0, "procesador", 14.0, ac, true);
            c.letra(130.0, 14.0, "memoria", 14.0, BLANCO, true);
            let mb = self.red / 1_048_576.0;
            c.letra(w - 130.0, 14.0, &format!("↓ {mb:.1} MB/s"), 13.0, GRIS, false);
            let (x0, y0, aw, ah) = (20.0, 44.0, w - 40.0, h - 62.0);
            for k in 0..=4 {
                c.rect(x0 as i32, (y0 + ah * k as f32 / 4.0) as i32, aw as i32, 1, HUECO, 200);
            }
            let punto = |i: usize, v: f32| (x0 + aw - (self.hist.len() - 1 - i) as f32 * aw / 59.0, y0 + ah * (1.0 - v.clamp(0.0, 1.0)));
            for i in 1..self.hist.len() {
                c.linea(punto(i - 1, self.hist[i - 1].1), punto(i, self.hist[i].1), 2.0, [180; 3]);
                c.linea(punto(i - 1, self.hist[i - 1].0), punto(i, self.hist[i].0), 2.5, ac);
            }
            return 1.0;
        }
        let r = (w / 3.0).min(h) / 2.0 - 16.0;
        for (i, n) in ["cpu", "ram", "disco"].iter().enumerate() {
            let m = (w * (i as f32 + 0.5) / 3.0, h / 2.0 - 8.0);
            aro(c, m, r, r * 0.17, self.suave[i], ac);
            c.centrado(m.0, m.1 - r * 0.2, &format!("{:.0}%", self.suave[i] * 100.0), r * 0.34, BLANCO, true);
            c.centrado(m.0, m.1 + r + 10.0, n, 13.0, GRIS, false);
        }
        0.1
    }
}

// ── clima: compacto y dibujo ─────────────────────────
pub fn dibujo_cielo(cielo: &str) -> [&'static str; 5] {
    let c = cielo.to_lowercase();
    if c.contains("torment") || c.contains("eléctr") {
        ["     .--.    ", "  .-(    ).  ", " (___.__)__) ", "    /_  /_   ", "     /   /   "]
    } else if c.contains("lluvi") || c.contains("llovizn") || c.contains("chubas") {
        ["     .--.    ", "  .-(    ).  ", " (___.__)__) ", "   ' ' ' '   ", "  ' ' ' '    "]
    } else if c.contains("niev") || c.contains("nev") {
        ["     .--.    ", "  .-(    ).  ", " (___.__)__) ", "   *  *  *   ", "  *  *  *    "]
    } else if c.contains("nub") || c.contains("cubierto") || c.contains("niebla") || c.contains("neblina") {
        ["             ", "     .--.    ", "  .-(    ).  ", " (___.__)__) ", "             "]
    } else {
        ["    \\   /    ", "     .-.     ", "  ‒ (   ) ‒  ", "     `-’     ", "    /   \\    "]
    }
}

// ── visualizador: onda, puntos y círculo ─────────────
// (usa las barras de cava, ver efectos.rs)
pub fn visual(c: &mut Canvas, cx: &Ctx, estilo: &str, v: &[f32], giro_t: f32) {
    let (w, h) = (c.w as f32, c.h as f32);
    let n = v.len().max(2);
    let paso = (w - 24.0) / n as f32;
    let col = |k: f32| cx.pal.acc(0, 0.55 + 0.8 * k);
    match estilo {
        "onda" => {
            let y = |i: usize, s: f32| h / 2.0 - s * (v[i] * (h / 2.0 - 12.0) + 2.0);
            for i in 1..n {
                let (a, b) = (12.0 + (i as f32 - 0.5) * paso, 12.0 + (i as f32 + 0.5) * paso);
                c.linea((a, y(i - 1, 1.0)), (b, y(i, 1.0)), 3.0, col(v[i]));
                c.linea((a, y(i - 1, -0.6)), (b, y(i, -0.6)), 2.0, cx.pal.acc(0, 0.45));
            }
        }
        "puntos" => {
            let alto = ((h - 20.0) / 11.0) as i32;
            for i in 0..n {
                let on = (v[i] * alto as f32).round() as i32;
                for k in 0..alto {
                    let (x, y) = (12.0 + i as f32 * paso + paso / 2.0 - 4.0, h - 14.0 - k as f32 * 11.0 - 4.0);
                    let lit = k <= on;
                    c.redondo(x, y, 8.0, 8.0, 4.0, if lit { col(k as f32 / alto as f32) } else { HUECO }, if lit { 255 } else { 90 });
                }
            }
        }
        // círculo
        _ => {
            let m = (w / 2.0, h / 2.0);
            let r = w.min(h) * 0.26;
            let largo = w.min(h) / 2.0 - r - 8.0;
            let total = n * 2;
            for i in 0..total {
                let s = v[if i < n { i } else { total - 1 - i }];
                let f = i as f32 / total as f32 + giro_t;
                c.linea(giro(m, f, r), giro(m, f, r + 4.0 + s * largo), (r * TAU / total as f32 * 0.55).max(2.0), col(s));
            }
            let medio = v.iter().sum::<f32>() / n as f32;
            let rr = r * (0.55 + medio * 0.35);
            c.redondo(m.0 - rr, m.1 - rr, rr * 2.0, rr * 2.0, rr, cx.pal.acc(0, 0.5), 160);
        }
    }
}

// ── lluvia de agua y nieve ───────────────────────────
pub struct Cielo {
    nieve: bool,
    g: Vec<(f32, f32, f32)>,
    t: f32,
}
impl Cielo {
    pub fn new(nieve: bool) -> Self {
        Cielo { nieve, g: vec![], t: 0.0 }
    }
}
impl Widget for Cielo {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.w as f32, c.h as f32);
        let dt = cx.dt.min(0.1);
        self.t += dt;
        if self.g.is_empty() {
            self.g = (0..(w * h / 1600.0) as usize).map(|_| (entre(0.0, w), entre(-h, h), entre(0.4, 1.0))).collect();
        }
        for g in &mut self.g {
            // el cursor aparta las gotas
            let (dx, dy) = (g.0 - cx.mx, g.1 - cx.my);
            let d = dx.hypot(dy);
            if cx.k > 0.0 && d < 60.0 {
                g.0 += dx / d.max(1.0) * (60.0 - d) * 0.2 * cx.k;
            }
            if self.nieve {
                g.1 += (25.0 + g.2 * 55.0) * dt;
                g.0 += (self.t * 1.5 + g.2 * 20.0).sin() * 14.0 * dt;
            } else {
                g.1 += (260.0 + g.2 * 380.0) * dt;
                g.0 += 45.0 * g.2 * dt;
            }
            if g.1 > h || g.0 > w + 10.0 {
                *g = (entre(-20.0, w), entre(-h * 0.3, 0.0), entre(0.4, 1.0));
            }
            let col = mezcla([40; 3], cx.pal.acc(1, 1.2), g.2);
            if self.nieve {
                let r = 1.0 + g.2 * 2.6;
                c.redondo(g.0 - r, g.1 - r, r * 2.0, r * 2.0, r, col, 255);
            } else {
                c.linea((g.0, g.1), (g.0 + 2.0 * g.2, g.1 + 8.0 + 12.0 * g.2), 0.8 + g.2, col);
            }
        }
        0.033
    }
}

// ── figuras 3D de letras: cubo y esfera ──────────────
pub struct Figura {
    cubo: bool,
    a: f32,
    b: f32,
}
impl Figura {
    pub fn new(cubo: bool) -> Self {
        Figura { cubo, a: 0.6, b: 0.4 }
    }
}
impl Widget for Figura {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        const L: &[u8] = b".,-~:;=!*#$@";
        let (w, h) = (c.cols(), c.rows());
        let dt = cx.dt.min(0.1);
        self.a += dt * (0.8 + cx.k * 2.0);
        self.b += dt * 0.55;
        let mut z = vec![0.0f32; (w * h).max(0) as usize];
        let mut g = vec![usize::MAX; z.len()];
        let (sa, ca) = self.a.sin_cos();
        let (sb, cb) = self.b.sin_cos();
        let rota = |p: [f32; 3]| {
            let [x, y, z] = p;
            let (y, z) = (y * ca - z * sa, y * sa + z * ca);
            [x * cb + z * sb, y, -x * sb + z * cb]
        };
        let esc = (w as f32).min(h as f32 * 2.0) * if self.cubo { 0.95 } else { 1.25 };
        let mut punto = |p: [f32; 3], n: [f32; 3]| {
            let (p, n) = (rota(p), rota(n));
            let ooz = 1.0 / (p[2] + 4.0);
            let x = (w as f32 / 2.0 + esc * ooz * p[0]) as i32;
            let y = (h as f32 / 2.0 - esc * 0.5 * ooz * p[1]) as i32;
            let luz = (n[1] * 0.6 - n[2] * 0.7 - n[0] * 0.3).clamp(0.0, 1.0);
            if x >= 0 && x < w && y >= 0 && y < h {
                let o = (y * w + x) as usize;
                if ooz > z[o] {
                    z[o] = ooz;
                    g[o] = (luz * 11.0) as usize;
                }
            }
        };
        if self.cubo {
            for i in 0..60 {
                for j in 0..60 {
                    let (u, v) = (i as f32 / 29.5 - 1.0, j as f32 / 29.5 - 1.0);
                    for s in [-1.0, 1.0] {
                        punto([u, v, s], [0.0, 0.0, s]);
                        punto([u, s, v], [0.0, s, 0.0]);
                        punto([s, u, v], [s, 0.0, 0.0]);
                    }
                }
            }
        } else {
            for i in 0..90 {
                let (st, ct) = (i as f32 / 89.0 * PI).sin_cos();
                for j in 0..180 {
                    let (sp, cp) = (j as f32 / 180.0 * TAU).sin_cos();
                    let n = [st * cp, ct, st * sp];
                    // franjas, para que se note el giro
                    let r = if (i / 9 + j / 15) % 2 == 0 { 1.3 } else { 1.22 };
                    punto([n[0] * r, n[1] * r, n[2] * r], n);
                }
            }
        }
        for (o, &n) in g.iter().enumerate() {
            if n != usize::MAX {
                c.cell(o as i32 % w, o as i32 / w, L[n.min(11)] as char, cx.pal.acc(0, 0.45 + n as f32 * 0.11), true);
            }
        }
        0.05
    }
}

// ── constelación y estrellas fugaces ─────────────────
pub struct Firmamento {
    fugaces: bool,
    p: Vec<(f32, f32, f32, f32)>,
    f: Vec<(f32, f32, f32)>,
}
impl Firmamento {
    pub fn new(fugaces: bool, n: usize) -> Self {
        Firmamento { fugaces, p: Vec::with_capacity(n), f: vec![] }
    }
}
impl Widget for Firmamento {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.w as f32, c.h as f32);
        let dt = cx.dt.min(0.1);
        if self.p.is_empty() {
            let n = self.p.capacity().max(20);
            self.p = (0..n).map(|_| (entre(0.0, w), entre(0.0, h), entre(-12.0, 12.0), entre(-12.0, 12.0))).collect();
        }
        if self.fugaces {
            for (i, s) in self.p.iter().enumerate() {
                let brillo = 0.5 + 0.5 * (s.2 + i as f32 + self.p[0].3 * 0.1).sin();
                c.redondo(s.0, s.1, 2.0 + brillo, 2.0 + brillo, 2.0, mezcla([40; 3], BLANCO, brillo), 255);
            }
            let i = (rnd() * self.p.len() as f32) as usize % self.p.len();
            self.p[i].2 += dt * 20.0;
            if self.f.len() < 3 && rnd() < dt * 0.9 {
                self.f.push((entre(0.0, w * 0.8), entre(0.0, h * 0.4), 1.0));
            }
            for f in &mut self.f {
                f.0 += 260.0 * dt;
                f.1 += 130.0 * dt;
                f.2 -= dt * 0.9;
                for k in 0..12 {
                    let t = k as f32 * 5.0;
                    c.linea((f.0 - t, f.1 - t * 0.5), (f.0 - t - 5.0, f.1 - t * 0.5 - 2.5), 2.5 - k as f32 * 0.17, mezcla([23; 3], cx.pal.acc(1, 1.3), f.2.max(0.0) * (1.0 - k as f32 / 12.0)));
                }
            }
            self.f.retain(|f| f.2 > 0.0);
            return 0.033;
        }
        for s in &mut self.p {
            s.0 = (s.0 + s.2 * dt).rem_euclid(w);
            s.1 = (s.1 + s.3 * dt).rem_euclid(h);
        }
        let alcance = 90.0;
        let mut todos: Vec<(f32, f32)> = self.p.iter().map(|s| (s.0, s.1)).collect();
        if cx.k > 0.1 {
            todos.push((cx.mx, cx.my));
        }
        for i in 0..todos.len() {
            for j in i + 1..todos.len() {
                let d = (todos[i].0 - todos[j].0).hypot(todos[i].1 - todos[j].1);
                if d < alcance {
                    c.linea(todos[i], todos[j], 1.0, mezcla([23; 3], cx.pal.acc(0, 1.0), 1.0 - d / alcance));
                }
            }
        }
        for s in &self.p {
            c.redondo(s.0 - 2.5, s.1 - 2.5, 5.0, 5.0, 2.5, cx.pal.acc(1, 1.2), 255);
        }
        0.04
    }
}

// ── fuegos artificiales ──────────────────────────────
#[derive(Default)]
pub struct Cohetes {
    suben: Vec<(f32, f32, f32, usize)>,
    chispas: Vec<(f32, f32, f32, f32, f32, usize)>,
    falta: f32,
}
impl Cohetes {
    fn estalla(&mut self, x: f32, y: f32, tono: usize) {
        for i in 0..70 {
            let a = i as f32 / 70.0 * TAU + entre(-0.05, 0.05);
            let v = entre(35.0, 150.0);
            self.chispas.push((x, y, a.cos() * v, a.sin() * v, entre(0.8, 1.5), tono));
        }
    }
}
impl Widget for Cohetes {
    fn click(&mut self, x: f32, y: f32, _: f32, _: bool) {
        self.estalla(x, y, (rnd() * 3.0) as usize);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.w as f32, c.h as f32);
        let dt = cx.dt.min(0.1);
        self.falta -= dt;
        if self.falta <= 0.0 {
            self.falta = entre(0.5, 1.6);
            self.suben.push((entre(w * 0.15, w * 0.85), h, entre(h * 0.12, h * 0.5), (rnd() * 3.0) as usize));
        }
        let colores = [cx.pal.acc(0, 1.0), BLANCO, cx.pal.acc(1, 1.3)];
        let mut listos = vec![];
        self.suben.retain_mut(|s| {
            s.1 -= 240.0 * dt;
            c.linea((s.0, s.1), (s.0, s.1 + 12.0), 2.0, [170; 3]);
            if s.1 <= s.2 {
                listos.push((s.0, s.1, s.3));
                false
            } else {
                true
            }
        });
        for (x, y, t) in listos {
            self.estalla(x, y, t);
        }
        for p in &mut self.chispas {
            let antes = (p.0, p.1);
            p.0 += p.2 * dt;
            p.1 += p.3 * dt;
            p.2 *= 1.0 - dt * 0.9;
            p.3 = p.3 * (1.0 - dt * 0.9) + 55.0 * dt;
            p.4 -= dt;
            let col = colores[p.5 % 3];
            let l = p.4.clamp(0.0, 1.0);
            c.linea((antes.0 - p.2 * 0.08, antes.1 - p.3 * 0.08), (p.0, p.1), 1.6, mezcla([23; 3], col, l * 0.55));
            c.redondo(p.0 - 6.0, p.1 - 6.0, 12.0, 12.0, 6.0, col, (l * 38.0) as u32);
            c.redondo(p.0 - 2.2, p.1 - 2.2, 4.4, 4.4, 2.2, mezcla(col, [255; 3], l * 0.5), (l * 255.0) as u32);
        }
        self.chispas.retain(|p| p.4 > 0.0);
        0.033
    }
}

// ── tren ─────────────────────────────────────────────
const TREN: [&str; 6] = [
    "      (  )                                   ",
    "     ____      ______________   ______________",
    " _n_|[]|_n__  |[] [] [] [] [] | |[] [] [] [] []|",
    "(___________)-|______________|-|______________|",
    " /O-O-O\\ o     oo       oo       oo       oo  ",
    "=============================================",
];
#[derive(Default)]
pub struct Tren {
    x: f32,
    t: f32,
    humo: Vec<(f32, f32, f32)>,
}
impl Widget for Tren {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.cols(), c.rows());
        let dt = cx.dt.min(0.2);
        self.t += dt;
        self.x -= 9.0 * dt * (1.0 + cx.k * 2.0);
        let largo = TREN[2].chars().count() as f32;
        if self.x < -largo || self.x == 0.0 {
            self.x = w as f32;
        }
        let base = h - 7;
        let x = self.x as i32;
        for (i, l) in TREN.iter().enumerate().skip(1).take(4) {
            for (j, ch) in l.chars().enumerate() {
                if ch != ' ' {
                    let col = if i == 4 { cx.pal.tint(150) } else if j < 13 { cx.pal.acc(0, 1.0) } else { cx.pal.tint(220) };
                    c.cell(x + j as i32, base + i as i32, ch, col, true);
                }
            }
        }
        for i in 0..w {
            c.cell(i, base + 5, '═', cx.pal.tint(80), false);
        }
        if rnd() < dt * 6.0 {
            self.humo.push((self.x + 5.0, (base) as f32 + 0.8, 1.0));
        }
        for p in &mut self.humo {
            p.0 += 1.5 * dt;
            p.1 -= 1.4 * dt;
            p.2 -= 0.28 * dt;
            c.cell(p.0 as i32, p.1 as i32, if p.2 > 0.65 { '@' } else if p.2 > 0.35 { 'o' } else { '.' }, mezcla([30; 3], [200; 3], p.2), false);
        }
        self.humo.retain(|p| p.2 > 0.0 && p.1 > 0.0);
        0.08
    }
}

// ── tareas ───────────────────────────────────────────
fn ruta_tareas() -> std::path::PathBuf {
    let p = crate::home(".config/vkwidgets/tareas.txt");
    if !p.exists() {
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        let _ = std::fs::write(&p, "Clic para marcar\nEl título abre el archivo\nUna tarea por línea\n");
    }
    p
}
pub struct Tareas;
impl Widget for Tareas {
    fn click(&mut self, _: f32, y: f32, w: f32, _: bool) {
        let s = w / 320.0;
        let texto = util::rd(&ruta_tareas().display().to_string());
        if y < 48.0 * s {
            crate::lanzar("gnome-text-editor", &[&ruta_tareas().display().to_string()]);
            return;
        }
        let i = ((y - 52.0 * s) / (28.0 * s)) as usize;
        let mut lineas: Vec<String> = texto.lines().filter(|l| !l.trim().is_empty()).map(String::from).collect();
        if let Some(l) = lineas.get_mut(i) {
            *l = match l.strip_prefix("[x] ") {
                Some(r) => r.to_string(),
                None => format!("[x] {l}"),
            };
            let _ = std::fs::write(ruta_tareas(), lineas.join("\n") + "\n");
        }
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = c.w as f32 / 320.0;
        let ac = cx.pal.acc(0, 1.0);
        let texto = util::rd(&ruta_tareas().display().to_string());
        let lineas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
        let hechas = lineas.iter().filter(|l| l.starts_with("[x] ")).count();
        c.letra(22.0 * s, 18.0 * s, "tareas", 18.0 * s, ac, true);
        c.letra(246.0 * s, 20.0 * s, &format!("{hechas}/{}", lineas.len()), 14.0 * s, GRIS, false);
        for (i, l) in lineas.iter().enumerate() {
            let y = (52.0 + i as f32 * 28.0) * s;
            if y > c.h as f32 - 26.0 * s {
                break;
            }
            let (hecha, t) = match l.strip_prefix("[x] ") {
                Some(r) => (true, r),
                None => (false, *l),
            };
            c.redondo(22.0 * s, y + 2.0 * s, 16.0 * s, 16.0 * s, 5.0 * s, if hecha { ac } else { HUECO }, 255);
            if hecha {
                c.linea((26.0 * s, y + 10.0 * s), (29.0 * s, y + 13.0 * s), 2.0 * s, FONDO);
                c.linea((29.0 * s, y + 13.0 * s), (34.0 * s, y + 6.0 * s), 2.0 * s, FONDO);
            }
            let corto: String = t.chars().take(30).collect();
            let ancho = c.letra(48.0 * s, y + 2.0 * s, &corto, 14.0 * s, if hecha { GRIS } else { BLANCO }, false);
            if hecha {
                c.linea((48.0 * s, y + 11.0 * s), (48.0 * s + ancho, y + 11.0 * s), 1.2 * s, GRIS);
            }
        }
        if cx.k > 0.0 { 0.2 } else { 2.0 }
    }
}

// ── frase del día ────────────────────────────────────
const FRASES: [&str; 20] = [
    "Poco a poco se llega lejos.", "Hoy es un buen día para empezar.", "Lo hecho es mejor que lo perfecto.", "Respira. Una cosa a la vez.",
    "El que persevera alcanza.", "Descansar también es avanzar.", "Aprender es no dejar de probar.", "Más vale tarde que nunca.",
    "La práctica hace al maestro.", "Cada error enseña algo.", "Haz una cosa pequeña ahora.", "No hay atajo para lo que vale la pena.",
    "Quien pregunta no se equivoca.", "Con calma también se gana.", "Lo simple suele funcionar.", "Guarda tu partida.",
    "Bebe un vaso de agua.", "Estira la espalda.", "Lo difícil de hoy será fácil mañana.", "Disfruta el camino.",
];
pub struct Frase {
    propia: String,
    salto: usize,
}
impl Frase {
    pub fn new(propia: String) -> Self {
        Frase { propia, salto: 0 }
    }
}
impl Widget for Frase {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        self.salto += 1;
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.w as f32, c.h as f32);
        let f = if self.propia.is_empty() { FRASES[(local().tm_yday as usize + self.salto) % FRASES.len()] } else { &self.propia };
        let px = h * 0.17;
        let mut lineas = vec![String::new()];
        for p in f.split_whitespace() {
            let prueba = format!("{} {p}", lineas.last().unwrap()).trim().to_string();
            if c.medir(&prueba, px, false) > w - 60.0 && !lineas.last().unwrap().is_empty() {
                lineas.push(p.to_string());
            } else {
                *lineas.last_mut().unwrap() = prueba;
            }
        }
        c.letra(16.0, 6.0, "“", h * 0.4, cx.pal.acc(0, 1.0), true);
        let alto = lineas.len() as f32 * px * 1.35;
        for (i, l) in lineas.iter().enumerate() {
            c.centrado(w / 2.0, (h - alto) / 2.0 + i as f32 * px * 1.35 + 6.0, l, px, BLANCO, false);
        }
        if cx.k > 0.0 { 0.2 } else { 10.0 }
    }
}
