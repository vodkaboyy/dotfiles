//! Letra en bloques grandes con fuego y notas debajo.
use super::{Ctx, Widget};
use crate::{bloques::glifo, draw::{Canvas, Rgb, mezcla}, musica, theme::Pal, util::{entre, pick, rnd}};
use std::collections::HashMap;

const CH: [char; 11] = [' ', ' ', '.', ':', '*', 'x', 's', 'S', '#', '%', '@'];
const DEST: &[&str] = &["drug", "drugs", "weed", "lean", "codeine", "xan", "xans", "xanax", "perc", "percs", "molly", "coke", "crack", "dope", "smoke", "smoking", "stoned", "blunt", "joint", "pill", "pills", "syrup", "shrooms", "acid", "trippin", "tripping", "kush"];
const BG: Rgb = [12, 12, 15];

// ── frase en bloques ─────────────────────────────────────────────
type Cs = Vec<(char, Option<char>)>;

fn limpiar(t: &str) -> String {
    let mut s = t.to_uppercase();
    for (a, b) in [("’", "'"), ("‘", "'"), ("`", "'"), ("´", "'"), ("“", "\""), ("”", "\""), ("«", "\""), ("»", "\""), ("–", "-"), ("—", "-"), ("…", "..."), ("[", "("), ("]", ")"), ("Æ", "AE"), ("Œ", "OE"), ("Ø", "O")] {
        s = s.replace(a, b);
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// letra base y acento de cada signo; None si es de otro alfabeto
fn cs(t: &str) -> Option<Cs> {
    let mut o = vec![];
    for c in t.chars() {
        let (b, a) = match c {
            'Á' => ('A', Some('´')), 'É' => ('E', Some('´')), 'Í' => ('I', Some('´')), 'Ó' => ('O', Some('´')), 'Ú' => ('U', Some('´')),
            'À' => ('A', Some('`')), 'È' => ('E', Some('`')), 'Ì' => ('I', Some('`')), 'Ò' => ('O', Some('`')), 'Ù' => ('U', Some('`')),
            'Ñ' => ('N', Some('~')), 'Ã' => ('A', Some('~')), 'Õ' => ('O', Some('~')),
            'Ä' => ('A', Some('¨')), 'Ë' => ('E', Some('¨')), 'Ï' => ('I', Some('¨')), 'Ö' => ('O', Some('¨')), 'Ü' => ('U', Some('¨')),
            'Â' => ('A', Some('^')), 'Ê' => ('E', Some('^')), 'Î' => ('I', Some('^')), 'Ô' => ('O', Some('^')), 'Û' => ('U', Some('^')),
            _ => (c, None),
        };
        if glifo(b).is_some() {
            o.push((b, a));
        } else if b.is_alphabetic() {
            return None;
        }
    }
    Some(o)
}
fn acento(a: char) -> &'static str {
    match a { '´' => " ▄▀", '`' => "▀▄ ", '~' => "▄▀▄▀", '¨' => "▄ ▄", _ => "▄▀▄" }
}
fn ancho(t: &str) -> i32 {
    match cs(t) {
        Some(v) if !v.is_empty() => v.iter().map(|(c, _)| glifo(*c).unwrap()[0].chars().count() as i32 + 1).sum::<i32>() - 1,
        _ => 0,
    }
}
/// reparte las palabras en n líneas lo más parejas posible
fn repartir(words: &[&str], n: usize) -> Vec<String> {
    let mut lo = words.iter().map(|w| ancho(w)).max().unwrap_or(0);
    let mut hi = ancho(&words.join(" "));
    let lay = |m: i32| {
        let mut l = vec![];
        let mut cur = String::new();
        for w in words {
            let k = format!("{cur} {w}").trim().to_string();
            if !cur.is_empty() && ancho(&k) > m {
                l.push(cur);
                cur = w.to_string();
            } else {
                cur = k;
            }
        }
        l.push(cur);
        l
    };
    while lo < hi {
        let m = (lo + hi) / 2;
        if lay(m).len() <= n { hi = m } else { lo = m + 1 }
    }
    lay(lo)
}
/// puntos (x, y, destacado) de la frase lo más grande posible en una rejilla W x H
fn puntos(txt: &str, w: i32, h: i32) -> Option<Vec<(i32, i32, bool)>> {
    let t = limpiar(txt);
    if cs(&t).is_none_or(|v| v.is_empty()) {
        return None;
    }
    let words: Vec<&str> = t.split(' ').collect();
    for s in (1..=5).rev() {
        for m in 1..=((h / s + 2) / 8).min(5) {
            let l = repartir(&words, m as usize);
            if l.len() > m as usize || l.iter().map(|x| ancho(x)).max().unwrap_or(0) * s > w {
                continue;
            }
            let top = if cs(&l[0]).is_some_and(|v| v.iter().any(|x| x.1.is_some())) { 2 } else { 0 };
            let mut y = (h / s - (top + 8 * l.len() as i32 - 2)) / 2 + top;
            let oy = (h % s) / 2;
            if y - top < 0 {
                continue;
            }
            let mut p = HashMap::new();
            for linea in &l {
                let mut x = (w - ancho(linea) * s) / 2;
                for palabra in linea.split(' ') {
                    let dest = DEST.contains(&palabra.to_lowercase().trim_matches(['\'', '.', ',', '!', '?']));
                    for (ch, a) in cs(palabra).unwrap_or_default() {
                        let g = glifo(ch).unwrap();
                        let gw = g[0].chars().count() as i32;
                        let mut filas: Vec<(i32, &str, i32)> = (0..3).map(|r| (y + 2 * r, g[r as usize], 0)).collect();
                        if let Some(a) = a {
                            filas.push((y - 2, acento(a), (gw - acento(a).chars().count() as i32) * s / 2));
                        }
                        for (ry, fila, dx) in filas {
                            for (i, b) in fila.chars().enumerate() {
                                for (media, si) in [(0, b == '█' || b == '▀'), (1, b == '█' || b == '▄')] {
                                    if si {
                                        for j in 0..s {
                                            for k in 0..s {
                                                p.insert((x + dx + i as i32 * s + k, (ry + media) * s + oy + j), dest);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        x += (gw + 1) * s;
                    }
                    x += 3 * s;
                }
                y += 8;
            }
            return Some(p.into_iter().map(|((x, y), d)| (x, y, d)).collect());
        }
    }
    None
}

enum Frase {
    Nada,
    Bloques(Vec<(i32, i32, bool)>),
    Texto(String),
}

struct Nota {
    x: f32,
    y: f32,
    c: char,
    f: f32,
    v: f32,
}

pub struct Lyrics {
    ruido: Vec<f32>,
    notas: Vec<Nota>,
    ph: f32,
    env: f32,
    speed: f32,
    clave: String,
    frase: Frase,
    vieja: Frase,
    desde: f32,
}

impl Lyrics {
    pub fn new() -> Self {
        // ruido suave: se difumina azar en horizontal y vertical y se normaliza
        const N: usize = 256;
        let mut a: Vec<f32> = (0..N * N).map(|_| rnd() - 0.5).collect();
        for (dx, dy, veces) in [(1usize, 0usize, 3), (0, 1, 2)] {
            for _ in 0..veces {
                let b = a.clone();
                for y in 0..N {
                    for x in 0..N {
                        a[y * N + x] = (b[y * N + x] * 2.0 + b[((y + dy) % N) * N + (x + dx) % N] + b[((y + N - dy) % N) * N + (x + N - dx) % N]) / 4.0;
                    }
                }
            }
        }
        let sd = (a.iter().map(|v| v * v).sum::<f32>() / a.len() as f32).sqrt().max(1e-6);
        for v in &mut a {
            *v = (0.5 + *v / sd * 0.21).clamp(0.0, 1.0);
        }
        Lyrics { ruido: a, notas: vec![], ph: 0.0, env: 0.0, speed: 0.0, clave: String::new(), frase: Frase::Nada, vieja: Frase::Nada, desde: 9.0 }
    }

    fn pintar(c: &mut Canvas, f: &Frase, pal: &Pal, lh: i32, k: impl Fn(f32) -> f32) {
        match f {
            Frase::Nada => {}
            Frase::Bloques(p) => {
                let (dw, dh) = (c.cw / 2, c.ch / 4);
                let x0 = p.iter().map(|q| q.0).min().unwrap_or(0);
                let x1 = p.iter().map(|q| q.0).max().unwrap_or(1);
                for &(x, y, d) in p {
                    let q = k((x - x0) as f32 / (x1 - x0).max(1) as f32);
                    if q > 0.04 {
                        let col = mezcla(BG, if d { pal.acc(0, 1.0) } else { [255; 3] }, q);
                        c.rect((x + 4) * dw, y * dh, dw, dh, col, 255);
                    }
                }
            }
            Frase::Texto(t) => {
                // demasiado larga o en otro alfabeto: letra normal, grande
                let px = 30.0;
                let max = c.w as f32 - 40.0;
                let medir = |c: &mut Canvas, s: &str| s.chars().map(|ch| c.fonts.glyph(ch, px, true).0.advance_width).sum::<f32>();
                let cjk = !t.trim().contains(' ');
                let partes: Vec<String> = if cjk { t.chars().map(String::from).collect() } else { t.split(' ').map(String::from).collect() };
                let mut lineas = vec![];
                let mut cur = String::new();
                for w in partes {
                    let n = if cjk || cur.is_empty() { format!("{cur}{w}") } else { format!("{cur} {w}") };
                    if !cur.is_empty() && medir(c, &n) > max {
                        lineas.push(cur);
                        cur = w;
                    } else {
                        cur = n;
                    }
                }
                lineas.push(cur);
                let alto = (px * 1.4) as i32;
                let mut y = (lh * c.ch - alto * lineas.len() as i32) / 2;
                for l in lineas {
                    let mut x = (c.w as f32 - medir(c, &l)) / 2.0;
                    for ch in l.chars() {
                        let q = k(x / c.w as f32);
                        c.glyph(x as i32, y, ch, px, mezcla(BG, [255; 3], q), (q * 255.0) as u32, true);
                        x += c.fonts.glyph(ch, px, true).0.advance_width;
                    }
                    y += alto;
                }
            }
        }
    }

    fn fuego(&mut self, c: &mut Canvas, cx: &Ctx, vol: f32, play: bool, con_letra: bool) {
        let (w, h) = (c.cols(), c.rows());
        let dt = cx.dt.min(0.1);
        self.speed += (if play { 1.15 } else { 0.8 } - self.speed) * (dt * 2.5).min(1.0);
        self.env += (if play { 1.0 } else { 0.92 } - self.env) * (dt * 3.0).min(1.0);
        self.ph += dt * self.speed;
        let fh = ((h as f32 * 0.42) as i32).clamp(4, 20);
        let y0 = if con_letra { h - fh + 1 } else { (h - 30).max(0) };
        let (mx, my, k) = (cx.mx / c.cw as f32, cx.my / c.ch as f32, cx.k);
        let _ = my;
        if self.notas.len() < 7 && play && rnd() < dt * 1.8 {
            self.notas.push(Nota { x: entre(3.0, w as f32 - 4.0), y: h as f32 - 1.0, c: pick("♪♫♬"), f: rnd() * 6.0, v: entre(1.6, 2.8) });
        }
        if k > 0.4 && self.notas.len() < 14 && rnd() < dt * 5.0 {
            self.notas.push(Nota { x: (mx + entre(-6.0, 6.0)).clamp(3.0, w as f32 - 4.0), y: h as f32 - fh as f32 * 0.5, c: pick("✦·*♪"), f: rnd() * 6.0, v: entre(3.0, 5.0) });
        }
        for o in &mut self.notas {
            o.y -= o.v * dt * self.speed;
        }
        self.notas.retain(|o| o.y > y0 as f32);
        let pal = cx.pal;
        let rampa: [Rgb; 7] = [0.25, 0.5, 0.8, 1.0, 1.25, 1.55, 1.85].map(|q| pal.acc(0, q));
        let brasa = pal.acc(0, 0.42);
        let top = h - fh;
        let ph = self.ph;
        let n = &self.ruido;
        for y in 0..fh {
            let base = (y + 1) as f32 / fh as f32;
            let capa = |sc: f32, sp: f32, off: i32, x: i32| {
                let v = y as f32 * sc + ph * sp;
                let i = v.floor();
                let f = v - i;
                let u = ((x + off) & 255) as usize;
                let i = i as i64;
                n[((i & 255) as usize) * 256 + u] * (1.0 - f) + n[(((i + 1) & 255) as usize) * 256 + u] * f
            };
            for x in 0..w {
                let mut z = capa(1.5, 12.0, 0, x) * 0.62 + capa(2.8, 20.0, 91, x) * 0.38;
                z = ((z - 0.5) * 1.5 + 0.5).clamp(0.0, 1.0);
                let av = k * (-((x as f32 - mx) / 9.0).powi(2)).exp();
                let borde = (x.min(w - 1 - x) as f32 / (w as f32 * 0.14)).clamp(0.0, 1.0).powf(0.6);
                let alto = (base * (1.0 + 0.3 * vol + 0.75 * av) + av * 0.12 * base - (1.0 - z) * (1.05 - 0.5 * base)).clamp(0.0, 1.0).powf(0.8) * self.env * borde;
                let nivel = ((alto * CH.len() as f32) as usize).min(CH.len() - 1);
                if nivel == 0 {
                    continue;
                }
                let p = alto * 6.0;
                let i = (p as usize).min(5);
                let col = mezcla(rampa[i], rampa[i + 1], p - i as f32);
                let fondo = mezcla([13, 13, 16], brasa, alto * 1.25);
                c.rect(x * c.cw, (top + y) * c.ch, c.cw, c.ch, fondo, 255);
                c.cell(x, top + y, CH[nivel], col, false);
            }
        }
        for o in &self.notas {
            let x = (o.x + (o.y * 0.45 + o.f).sin() * 1.6) as i32;
            let q = self.env * ((h as f32 - o.y) / 3.0).min(1.0) * ((o.y - y0 as f32) / 6.0).clamp(0.0, 1.0);
            if q > 0.08 {
                c.cell(x, o.y as i32, o.c, mezcla(BG, pal.acc(0, 1.5), q), true);
            }
        }
    }
}

impl Widget for Lyrics {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let e = musica::estado();
        let (w, h) = (c.cols(), c.rows());
        let lh = h - ((h as f32 * 0.42) as i32).clamp(4, 20) + 1;
        let play = e.track.as_ref().is_some_and(|t| t.sonando);
        let mut cur = String::new();
        let mut clave = String::new();
        if let Some(t) = &e.track {
            let pos = t.pos + if play { t.t.elapsed().as_secs_f64() } else { 0.0 };
            // se adelanta lo que tarda en aparecer
            if let Some(i) = e.letra.iter().rposition(|l| pos >= l.0 - 0.22) {
                cur = e.letra[i].1.clone();
                clave = format!("{}|{}|{i}", t.artist, t.title);
            }
        }
        let bajo = cur.to_lowercase();
        if bajo.chars().all(|ch| "♪♫♩🎵🎶. ".contains(ch)) || bajo == "instrumental" || bajo == "music" {
            cur.clear();
            clave.clear();
        }
        if clave != self.clave {
            self.clave = clave;
            let nueva = if cur.is_empty() {
                Frase::Nada
            } else {
                let hp = (lh as f32 * 4.0 * 0.94) as i32 / 4 * 4;
                let oy = (lh * 4 - hp) / 8 * 4;
                match puntos(&cur, w * 2 - 8, hp) {
                    Some(p) => Frase::Bloques(p.into_iter().map(|(x, y, d)| (x, y + oy, d)).collect()),
                    None => Frase::Texto(cur.clone()),
                }
            };
            self.vieja = std::mem::replace(&mut self.frase, nueva);
            self.desde = 0.0;
        }
        self.desde += cx.dt;
        self.fuego(c, cx, e.volumen, play, !cur.is_empty());
        let suave = |k: f32| { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) };
        let sale = if matches!(self.vieja, Frase::Nada) { 0.0 } else { 0.13 };
        if self.desde < sale {
            let k = self.desde / sale;
            Self::pintar(c, &self.vieja, &cx.pal, lh, |_| 1.0 - suave(k));
        } else {
            let k = (self.desde - sale) / 0.34;
            Self::pintar(c, &self.frase, &cx.pal, lh, |x| suave(k * 1.9 - x * 0.9));
        }
        if cur.is_empty() {
            let m = if e.track.is_none() { "♪  esperando a spotify  ♪" } else if e.buscada && e.letra.is_empty() { "♪  sin letra para esta canción  ♪" } else { "" };
            c.text((w - m.chars().count() as i32) / 2, (h - 22).max(1), m, mezcla(BG, cx.pal.acc(0, 1.2), self.env), true);
        }
        if self.desde < 0.6 { 0.016 } else { 0.045 }
    }
}
