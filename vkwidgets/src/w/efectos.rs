//! Los clásicos de terminal: cava (el de verdad), fuego tipo aafire, tuberías tipo pipes.sh,
//! lluvia tipo cmatrix, acuario, estrellas, dona giratoria y el juego de la vida.
use super::{Ctx, Widget};
use crate::{draw::{Canvas, mezcla}, util::{entre, pick, rnd}};
use std::{io::{BufRead, BufReader}, process::{Command, Stdio}, sync::{Arc, Mutex, Weak}, time::{Duration, Instant}};

// ── cava ─────────────────────────────────────────────
struct Sonido {
    barras: Vec<f32>,
    pedido: Instant,
}

#[derive(Default)]
pub struct Cava {
    d: Option<Arc<Mutex<Sonido>>>,
    picos: Vec<f32>,
    n: usize,
    ancho: i32,
    estilo: String,
    giro: f32,
}
impl Cava {
    pub fn new(barras: String, estilo: String) -> Self {
        let ancho = match barras.as_str() { "finas" => 9, "gruesas" => 26, _ => 14 };
        Cava { ancho, estilo, ..Default::default() }
    }
}

/// Arranca cava y lee sus barras; se cierra solo cuando el widget deja de verse.
fn cava(n: usize, d: Weak<Mutex<Sonido>>) {
    let conf = crate::home(".cache/vkwidgets/cava.conf");
    let _ = std::fs::create_dir_all(conf.parent().unwrap());
    let _ = std::fs::write(&conf, format!("[general]\nbars={n}\nframerate=30\n[input]\nmethod=pipewire\nsource=auto\n[output]\nchannels=mono\nmethod=raw\nraw_target=/dev/stdout\ndata_format=ascii\nascii_max_range=1000\n"));
    std::thread::spawn(move || {
        let Ok(mut hijo) = Command::new("cava").arg("-p").arg(&conf).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return };
        if let Some(salida) = hijo.stdout.take() {
            for l in BufReader::new(salida).lines().map_while(Result::ok) {
                let Some(d) = d.upgrade() else { break };
                let mut d = d.lock().unwrap();
                if d.pedido.elapsed() > Duration::from_secs(3) {
                    break;
                }
                d.barras = l.split(';').filter_map(|x| x.parse::<f32>().ok()).map(|x| x / 1000.0).collect();
            }
        }
        let _ = hijo.kill();
        let _ = hijo.wait();
    });
}

impl Widget for Cava {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let n = (c.w / self.ancho.max(6)).clamp(10, 100) as usize;
        let parado = self.d.as_ref().is_none_or(|d| d.lock().unwrap().pedido.elapsed() > Duration::from_secs(3));
        if parado || self.n != n {
            let d = Arc::new(Mutex::new(Sonido { barras: vec![0.0; n], pedido: Instant::now() }));
            cava(n, Arc::downgrade(&d));
            self.d = Some(d);
            self.picos = vec![0.0; n];
            self.n = n;
        }
        let barras = {
            let mut d = self.d.as_ref().unwrap().lock().unwrap();
            d.pedido = Instant::now();
            d.barras.clone()
        };
        let (w, h) = (c.w as f32, c.h as f32);
        if matches!(self.estilo.as_str(), "onda" | "puntos" | "círculo") {
            self.giro += cx.dt * 0.02;
            crate::w::estilos::visual(c, cx, &self.estilo, &barras, self.giro);
            return 1.0 / 30.0;
        }
        let espejo = self.estilo == "espejo";
        let paso = (w - 24.0) / n as f32;
        let alto = h - 24.0;
        for (i, v) in barras.iter().take(n).enumerate() {
            let x = 12.0 + i as f32 * paso;
            let bh = (v * alto).max(3.0);
            self.picos[i] = (self.picos[i] - cx.dt * 0.35).max(*v);
            // degradado de abajo (oscuro) hacia arriba (claro), en tramos
            let tramos = (bh / 6.0).ceil() as i32;
            for k in 0..tramos {
                let y0 = k as f32 * 6.0;
                let col = cx.pal.acc(0, 0.55 + 0.8 * (y0 / alto));
                let (parte, alto_t) = ((y0 + 6.0).min(bh), (bh - y0).min(6.0));
                if espejo {
                    c.redondo(x + 1.5, h / 2.0 - parte / 2.0, paso - 3.0, alto_t / 2.0, 2.0, col, 255);
                    c.redondo(x + 1.5, h / 2.0 + (parte - alto_t) / 2.0, paso - 3.0, alto_t / 2.0, 2.0, col, 255);
                } else {
                    c.redondo(x + 1.5, h - 12.0 - parte, paso - 3.0, alto_t, 2.0, col, 255);
                }
            }
            let py = h - 12.0 - self.picos[i] * alto - 5.0;
            if espejo {
                continue;
            }
            c.redondo(x + 1.5, py, paso - 3.0, 2.5, 1.0, cx.pal.acc(1, 1.0), 220);
        }
        1.0 / 30.0
    }
}

// ── fuego (aafire) ───────────────────────────────────
#[derive(Default)]
pub struct Fuego {
    f: Vec<f32>,
    size: (usize, usize),
    suave: bool,
    chispas: Vec<(f32, f32, f32, f32)>,
}
impl Fuego {
    pub fn new(suave: bool) -> Self {
        Fuego { suave, ..Default::default() }
    }
}
impl Widget for Fuego {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        const CH: [char; 10] = [' ', '.', ':', '*', 's', 'S', '#', '%', '&', '@'];
        let (w, h) = (c.cols().max(2) as usize, c.rows().max(2) as usize);
        if self.size != (w, h) {
            self.size = (w, h);
            self.f = vec![0.0; w * (h + 2)];
        }
        let mx = cx.mx / c.cw as f32;
        for x in 0..w {
            let soplo = cx.k * (-((x as f32 - mx) / 5.0).powi(2)).exp();
            for y in h..h + 2 {
                // más calor en el centro: así toma forma de llama
                let centro = (1.0 - ((x as f32 / (w - 1) as f32) * 2.0 - 1.0).abs().powf(1.7)).max(0.0);
                self.f[y * w + x] = if rnd() < 0.25 + centro * 0.45 + soplo * 0.4 { entre(0.9, 1.7 + soplo) * (0.35 + centro * 0.8) } else { 0.05 };
            }
        }
        let frio = 0.75 / h as f32;
        for y in 0..h {
            for x in 0..w {
                let b = |dx: usize, dy: usize| self.f[(y + dy).min(h + 1) * w + (x + w + dx - 1) % w];
                self.f[y * w + x] = ((b(0, 1) + b(1, 1) + b(2, 1) + b(1, 2)) / 4.0 - frio * entre(0.3, 1.6)).max(0.0);
            }
        }
        for y in 0..h {
            for x in 0..w {
                let v = self.f[y * w + x].min(1.0);
                let i = (v * 9.99) as usize;
                if i > 0 {
                    let col = if v < 0.5 { cx.pal.acc(0, 0.25 + v) } else { mezcla(cx.pal.acc(0, 0.8), [255; 3], (v - 0.5) * 1.7) };
                    if self.suave {
                        let (cw, ch) = (c.cw as f32, c.ch as f32);
                        c.redondo(x as f32 * cw - 1.0, y as f32 * ch - 1.0, cw + 2.0, ch + 2.0, cw * 0.6, col, (v * 330.0).min(255.0) as u32);
                    } else {
                        c.cell(x as i32, y as i32, CH[i], col, true);
                    }
                }
            }
        }
        // chispas que suben
        let (pw, ph) = (c.w as f32, c.h as f32);
        if rnd() < 0.35 + cx.k * 0.5 {
            self.chispas.push((entre(pw * 0.25, pw * 0.75), ph * 0.75, entre(-18.0, 18.0), 1.0));
        }
        for s in &mut self.chispas {
            s.0 += s.2 * cx.dt.min(0.1);
            s.1 -= 90.0 * cx.dt.min(0.1);
            s.3 -= cx.dt.min(0.1) * 0.7;
            c.redondo(s.0, s.1, 2.5, 2.5, 1.2, mezcla(cx.pal.acc(0, 1.0), [255; 3], s.3), (s.3.clamp(0.0, 1.0) * 255.0) as u32);
        }
        self.chispas.retain(|s| s.3 > 0.0);
        0.05
    }
}

// ── tuberías (pipes.sh) ──────────────────────────────
const T: i32 = 16;
struct Tubo {
    x: i32,
    y: i32,
    d: usize,
    tono: usize,
}
#[derive(Default)]
pub struct Tuberias {
    celdas: Vec<(u8, usize)>,
    tubos: Vec<Tubo>,
    size: (i32, i32),
    pasos: i32,
    n: usize,
    trazo: String,
}
impl Tuberias {
    pub fn new(n: usize, trazo: String) -> Self {
        Tuberias { n, trazo, ..Default::default() }
    }
}
impl Widget for Tuberias {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        self.size = (0, 0);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = ((c.w / T).max(2), (c.h / T).max(2));
        if self.size != (w, h) || self.pasos > w * h / 4 {
            self.size = (w, h);
            self.pasos = 0;
            self.celdas = vec![(0, 0); (w * h) as usize];
            self.tubos = (0..self.n).map(|i| Tubo { x: (rnd() * w as f32) as i32 % w, y: (rnd() * h as f32) as i32 % h, d: (rnd() * 4.0) as usize % 4, tono: i }).collect();
        }
        self.pasos += 1;
        for t in &mut self.tubos {
            let nd = if rnd() < 0.82 { t.d } else { (t.d + if rnd() < 0.5 { 1 } else { 3 }) % 4 };
            // 0 arriba, 1 derecha, 2 abajo, 3 izquierda
            // lados que toca la celda: por dónde entra y por dónde sale
            self.celdas[(t.y * w + t.x) as usize] = (1 << ((t.d + 2) % 4) | 1 << nd, t.tono);
            t.d = nd;
            t.x = (t.x + [0, 1, 0, -1][nd]).rem_euclid(w);
            t.y = (t.y + [-1, 0, 1, 0][nd]).rem_euclid(h);
        }
        let (grueso, doble) = match self.trazo.as_str() {
            "finas" => (2.0, false),
            "dobles" => (7.0, true),
            _ => (6.0, false),
        };
        // celdas cuadradas de 16 puntos
        for (i, &(lados, tono)) in self.celdas.iter().enumerate() {
            if lados == 0 {
                continue;
            }
            let (x, y) = ((i as i32 % w * T) as f32 + 8.0, (i as i32 / w * T) as f32 + 8.0);
            let col = [cx.pal.acc(0, 1.0), cx.pal.acc(1, 1.1), cx.pal.acc(3, 1.0), cx.pal.tint(200)][tono % 4];
            let fin = [(x, y - 8.0), (x + 8.0, y), (x, y + 8.0), (x - 8.0, y)];
            let dos: Vec<(f32, f32)> = (0..4).filter(|l| lados >> l & 1 == 1).map(|l| fin[l]).collect();
            for &e in &dos {
                c.linea((x, y), e, grueso, col);
                if doble {
                    c.linea((x, y), e, 2.5, [0x17, 0x17, 0x1a]);
                }
            }
        }
        0.05
    }
}

// ── lluvia de letras (cmatrix) ───────────────────────
#[derive(Default)]
pub struct Matrix {
    col: Vec<(f32, f32, f32)>,
    letras: Vec<char>,
    size: (i32, i32),
    juego: &'static str,
}
impl Matrix {
    pub fn new(letras: String) -> Self {
        let juego = match letras.as_str() { "números" => "0123456789", "binario" => "01", _ => KANA };
        Matrix { juego, ..Default::default() }
    }
}
const KANA: &str = "ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉ0123456789<>*+=#$%&";
impl Widget for Matrix {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.cols(), c.rows());
        let nueva = |h: i32, primera: bool| (if primera { entre(-1.6, 0.0) } else { entre(-0.6, -0.05) } * h as f32, entre(0.45, 1.1) * h as f32, entre(5.0, 11.0));
        if self.size != (w, h) {
            self.size = (w, h);
            self.col = (0..w / 2).map(|_| nueva(h, true)).collect();
            self.letras = (0..(w * h).max(1)).map(|_| pick(self.juego)).collect();
        }
        for _ in 0..3 {
            let i = (rnd() * self.letras.len() as f32) as usize % self.letras.len();
            self.letras[i] = pick(self.juego);
        }
        for (i, col) in self.col.iter_mut().enumerate() {
            col.0 += col.2 * cx.dt.min(0.1);
            if col.0 - col.1 > h as f32 {
                *col = nueva(h, false);
            }
            let x = i as i32 * 2;
            for y in (col.0 - col.1).max(0.0) as i32..h.min(col.0 as i32 + 1) {
                let d = col.0 - y as f32;
                if d < 0.0 || d > col.1 {
                    continue;
                }
                let q = (1.0 - d / col.1).powf(1.4);
                let color = if d < 1.0 { cx.pal.acc(0, 1.75) } else { mezcla([12; 3], cx.pal.acc(0, 1.0), q * 0.9) };
                c.cell(x, y, self.letras[(y * w + x) as usize], color, false);
            }
        }
        0.05
    }
}

// ── acuario ──────────────────────────────────────────
// dibujos propios: (mirando a la derecha, mirando a la izquierda)
const PECES: [(&[&str], &[&str]); 5] = [
    (&["><(((('>"], &["<'))))><"]),
    (&["   __", "><(o )>", "   ‾‾"], &["  __", "<( o)><", "  ‾‾"]),
    (&["  _\\_", "><(__'>", "   /"], &[" _/_", "<'__)><", "  \\"]),
    (&["><>"], &["<><"]),
    (&["      .--.", "|\\__/    o\\", "|/  \\_____/"], &["  .--.", " /o    \\__/|", " \\_____/  \\|"]),
];
struct Pez {
    x: f32,
    y: f32,
    v: f32,
    tipo: usize,
}
#[derive(Default)]
pub struct Acuario {
    peces: Vec<Pez>,
    burbujas: Vec<(f32, f32)>,
    t: f32,
    size: (i32, i32),
    n: usize,
}
impl Acuario {
    pub fn new(n: usize) -> Self {
        Acuario { n, ..Default::default() }
    }
}
impl Widget for Acuario {
    fn click(&mut self, x: f32, y: f32, _: f32, _: bool) {
        for i in 0..8 {
            self.burbujas.push((x / 8.0 + entre(-2.0, 2.0), y / 16.0 + i as f32 * 0.4));
        }
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.cols(), c.rows().max(8));
        let dt = cx.dt.min(0.2);
        self.t += dt;
        let hondo = |h: i32| entre(2.0, (h - 6).max(3) as f32);
        if self.size != (w, h) {
            self.size = (w, h);
            self.peces = (0..self.n).map(|i| Pez { x: entre(0.0, w as f32), y: hondo(h), v: entre(2.0, 6.0) * if rnd() < 0.5 { -1.0 } else { 1.0 }, tipo: i % PECES.len() }).collect();
        }
        // agua que se oscurece hacia el fondo
        for y in (0..c.h).step_by(4) {
            let k = y as f32 / c.h as f32;
            c.rect(0, y, c.w, 4, cx.pal.acc(0, 0.55 - k * 0.4), 46);
        }
        let ola: String = (0..w).map(|x| if (x + (self.t * 3.0) as i32).rem_euclid(6) < 3 { '~' } else { '-' }).collect();
        c.text(0, 0, &ola, cx.pal.acc(1, 1.1), true);
        // algas que se mecen
        for (k, x) in (3..w - 3).step_by(7).enumerate() {
            if (k * 5 + 1) % 4 == 0 {
                continue;
            }
            let alto = 3 + (k as i32 * 7 % 5);
            for i in 0..alto {
                let onda = ((self.t * 1.4 + x as f32 * 0.6 + i as f32 * 0.9).sin() * 1.1).round() as i32;
                let col = cx.pal.acc(2, 0.45 + i as f32 / alto as f32 * 0.55);
                c.cell(x + onda, h - 3 - i, if i % 2 == 0 { '(' } else { ')' }, col, true);
                if k % 2 == 0 {
                    c.cell(x + onda + 1, h - 3 - i, if i % 2 == 0 { ')' } else { '(' }, col, false);
                }
            }
        }
        // castillo, piedras y arena
        let castillo = ["  |>>>", "  |", " _|_   _", "|;_;|_|;|", "|[]_[]_[]|", "|___n____|"];
        let cx0 = w - 16;
        for (i, l) in castillo.iter().enumerate() {
            c.text(cx0, h - 8 + i as i32, l, cx.pal.tint(135), false);
        }
        for x in [w / 5, w / 2] {
            c.text(x, h - 3, ".-^-.", cx.pal.tint(120), true);
        }
        for x in 0..w {
            c.cell(x, h - 2, if x * 13 % 7 < 2 { '▓' } else { '▒' }, cx.pal.tint(78), false);
            c.cell(x, h - 1, '▓', cx.pal.tint(58), false);
        }
        let (mx, my) = (cx.mx / c.cw as f32, cx.my / c.ch as f32);
        for (i, p) in self.peces.iter_mut().enumerate() {
            let (der, izq) = PECES[p.tipo];
            let largo = der.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
            // huyen del cursor
            let susto = if cx.k > 0.3 && (p.x + largo / 2.0 - mx).abs() < 12.0 && (p.y - my).abs() < 3.5 {
                p.v = p.v.abs() * if p.x + largo / 2.0 > mx { 1.0 } else { -1.0 };
                p.y += if p.y > my { dt * 5.0 } else { -dt * 5.0 };
                3.0
            } else {
                1.0
            };
            p.x += p.v * dt * susto;
            p.y = p.y.clamp(1.5, (h - 6).max(2) as f32);
            if p.x > w as f32 + 2.0 {
                p.x = -largo;
                p.y = hondo(h);
            }
            if p.x < -largo - 2.0 {
                p.x = w as f32;
                p.y = hondo(h);
            }
            let dibujo = if p.v > 0.0 { der } else { izq };
            let col = [cx.pal.acc(0, 1.15), cx.pal.tint(235), cx.pal.acc(1, 1.2), cx.pal.acc(0, 0.9), cx.pal.tint(200)][i % 5];
            let nada = (self.t * 2.0 + i as f32).sin() * 0.3;
            for (f, l) in dibujo.iter().enumerate() {
                c.text(p.x as i32, (p.y + nada) as i32 + f as i32, l, col, true);
            }
            if rnd() < dt * 0.2 {
                self.burbujas.push((p.x + if p.v > 0.0 { largo } else { -1.0 }, p.y));
            }
        }
        for b in &mut self.burbujas {
            b.1 -= dt * 3.0;
            c.cell((b.0 + (b.1 * 1.3).sin()) as i32, b.1 as i32, if (b.1 as i32) % 3 == 0 { 'O' } else if (b.1 as i32) % 3 == 1 { 'o' } else { '°' }, cx.pal.tint(190), false);
        }
        self.burbujas.retain(|b| b.1 > 1.0);
        0.08
    }
}

// ── estrellas ────────────────────────────────────────
#[derive(Default)]
pub struct Estrellas {
    e: Vec<(f32, f32, f32)>,
    n: usize,
}
impl Estrellas {
    pub fn new(cantidad: String) -> Self {
        let n = match cantidad.as_str() { "pocas" => 60, "muchas" => 400, _ => 160 };
        Estrellas { n, ..Default::default() }
    }
}
impl Widget for Estrellas {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let nueva = |z: f32| (entre(-1.0, 1.0), entre(-1.0, 1.0), z);
        if self.e.is_empty() {
            self.e = (0..self.n).map(|_| nueva(entre(0.05, 1.0))).collect();
        }
        let (w, h) = (c.w as f32, c.h as f32);
        let v = (0.25 + cx.k * 0.8) * cx.dt.min(0.1);
        for s in &mut self.e {
            let antes = s.2;
            s.2 -= v;
            let p = |z: f32| (w / 2.0 + s.0 / z * w * 0.25, h / 2.0 + s.1 / z * h * 0.25);
            let (a, b) = (p(antes), p(s.2.max(0.02)));
            if s.2 <= 0.02 || b.0 < 0.0 || b.0 > w || b.1 < 0.0 || b.1 > h {
                *s = nueva(1.0);
                continue;
            }
            let luz = (1.0 - s.2).clamp(0.15, 1.0);
            c.linea(a, b, 1.5 + luz * 2.5, mezcla([20; 3], cx.pal.acc(1, 1.2), luz));
            if luz > 0.55 {
                let r = luz * 7.0;
                c.redondo(b.0 - r, b.1 - r, r * 2.0, r * 2.0, r, cx.pal.acc(0, 1.0), (luz * 45.0) as u32);
                c.redondo(b.0 - 2.0, b.1 - 2.0, 4.0, 4.0, 2.0, [255; 3], (luz * 255.0) as u32);
            }
        }
        0.033
    }
}

// ── dona (donut.c) ───────────────────────────────────
#[derive(Default)]
pub struct Dona {
    a: f32,
    b: f32,
}
impl Widget for Dona {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        const L: [char; 12] = ['.', ',', '-', '~', ':', ';', '=', '!', '*', '#', '$', '@'];
        let (w, h) = (c.cols(), c.rows());
        let dt = cx.dt.min(0.1);
        self.a += dt * (1.0 + cx.k * 2.0);
        self.b += dt * 0.5;
        let mut z = vec![0.0f32; (w * h).max(0) as usize];
        let mut g: Vec<usize> = vec![usize::MAX; z.len()];
        let (sa, ca) = self.a.sin_cos();
        let (sb, cb) = self.b.sin_cos();
        let escala = (w as f32).min(h as f32 * 2.0) * 0.72;
        for j in 0..90 {
            let (st, ct) = (j as f32 * 0.07).sin_cos();
            for i in 0..315 {
                let (sp, cp) = (i as f32 * 0.02).sin_cos();
                let circ = ct + 2.0;
                let ooz = 1.0 / (sp * circ * sa + st * ca + 5.0);
                let t = sp * circ * ca - st * sa;
                let x = (w as f32 / 2.0 + escala * ooz * (cp * circ * cb - t * sb)) as i32;
                let y = (h as f32 / 2.0 + escala * 0.5 * ooz * (cp * circ * sb + t * cb)) as i32;
                let n = 8.0 * ((st * sa - sp * ct * ca) * cb - sp * ct * sa - st * ca - cp * ct * sb);
                if x >= 0 && x < w && y >= 0 && y < h {
                    let o = (y * w + x) as usize;
                    if ooz > z[o] {
                        z[o] = ooz;
                        g[o] = n.clamp(0.0, 11.0) as usize;
                    }
                }
            }
        }
        for (o, &n) in g.iter().enumerate() {
            if n != usize::MAX {
                c.cell(o as i32 % w, o as i32 / w, L[n], cx.pal.acc(0, 0.45 + n as f32 * 0.11), true);
            }
        }
        0.05
    }
}

// ── juego de la vida ─────────────────────────────────
#[derive(Default)]
pub struct Vida {
    g: Vec<u8>,
    size: (i32, i32),
    gen_: u32,
}
impl Widget for Vida {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        self.size = (0, 0);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let t = 10;
        let (w, h) = ((c.w / t).max(3), (c.h / t).max(3));
        if self.size != (w, h) || self.gen_ > 600 {
            self.size = (w, h);
            self.gen_ = 0;
            self.g = (0..w * h).map(|_| (rnd() < 0.28) as u8).collect();
        }
        self.gen_ += 1;
        // el cursor siembra vida
        if cx.k > 0.4 {
            for _ in 0..6 {
                let x = (cx.mx as i32 / t + entre(-3.0, 3.0) as i32).rem_euclid(w);
                let y = (cx.my as i32 / t + entre(-3.0, 3.0) as i32).rem_euclid(h);
                self.g[(y * w + x) as usize] = 1;
            }
        }
        let g = &self.g;
        let nueva: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let mut n = 0;
                for dy in [h - 1, 0, 1] {
                    for dx in [w - 1, 0, 1] {
                        if (dx, dy) != (0, 0) {
                            n += (g[(((y + dy) % h) * w + (x + dx) % w) as usize] > 0) as u8;
                        }
                    }
                }
                let v = g[i as usize];
                if v > 0 && (n == 2 || n == 3) { v.saturating_add(1) } else if v == 0 && n == 3 { 1 } else { 0 }
            })
            .collect();
        self.g = nueva;
        for (i, &v) in self.g.iter().enumerate() {
            if v > 0 {
                let i = i as i32;
                let col = cx.pal.acc(0, 1.5 - (v.min(12) as f32) * 0.08);
                c.redondo((i % w * t) as f32 + 1.0, (i / w * t) as f32 + 1.0, t as f32 - 2.0, t as f32 - 2.0, 2.5, col, 255);
            }
        }
        0.12
    }
}
