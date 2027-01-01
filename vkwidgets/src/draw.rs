//! Lienzo de píxeles (ARGB premultiplicado) con rejilla de letras, como un terminal.
use fontdue::{Font, FontSettings, Metrics};
use std::{collections::HashMap, process::Command, rc::Rc};

pub type Rgb = [u8; 3];

pub fn mezcla(a: Rgb, b: Rgb, k: f32) -> Rgb {
    let k = k.clamp(0.0, 1.0);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8)
}

fn fc(query: &str) -> Option<Font> {
    let out = Command::new("fc-match").args(["-f", "%{file}|%{index}", query]).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout).into_owned();
    let (file, index) = s.split_once('|')?;
    let data = std::fs::read(file).ok()?;
    let settings = FontSettings { collection_index: index.parse::<u32>().unwrap_or(0) & 0xffff, ..Default::default() };
    Font::from_bytes(data, settings).ok()
}

pub struct Fonts {
    regular: Font,
    bold: Font,
    extra: Vec<Font>,
    sin: std::collections::HashSet<char>,
    cache: HashMap<(char, u32, bool), Rc<(Metrics, Vec<u8>)>>,
}

impl Fonts {
    pub fn new() -> Self {
        let regular = fc("JetBrainsMono Nerd Font Mono").expect("falta la letra JetBrainsMono");
        let bold = fc("JetBrainsMono Nerd Font Mono:style=Bold").expect("falta la letra JetBrainsMono");
        Fonts { regular, bold, extra: vec![], sin: Default::default(), cache: HashMap::new() }
    }

    pub fn glyph(&mut self, c: char, px: f32, bold: bool) -> Rc<(Metrics, Vec<u8>)> {
        let key = (c, (px * 8.0) as u32, bold);
        if let Some(g) = self.cache.get(&key) {
            return g.clone();
        }
        let main = if bold { &self.bold } else { &self.regular };
        let mut found = main.lookup_glyph_index(c) != 0;
        let mut extra = self.extra.iter().position(|f| f.lookup_glyph_index(c) != 0);
        if !found && extra.is_none() && !self.sin.contains(&c) {
            match fc(&format!("sans:bold:charset={:x}", c as u32)) {
                Some(f) if f.lookup_glyph_index(c) != 0 => {
                    self.extra.push(f);
                    extra = Some(self.extra.len() - 1);
                }
                _ => {
                    self.sin.insert(c);
                }
            }
        }
        let font = match (found, extra) {
            (false, Some(i)) => {
                found = true;
                &self.extra[i]
            }
            _ => main,
        };
        let _ = found;
        if self.cache.len() > 6000 {
            self.cache.clear();
        }
        let g = Rc::new(font.rasterize(c, px));
        self.cache.insert(key, g.clone());
        g
    }
}

pub struct Canvas<'a> {
    pub w: i32,
    pub h: i32,
    pub buf: &'a mut Vec<u32>,
    pub fonts: &'a mut Fonts,
    pub px: f32,
    pub cw: i32,
    pub ch: i32,
}

impl Canvas<'_> {
    pub fn cols(&self) -> i32 {
        self.w / self.cw
    }
    pub fn rows(&self) -> i32 {
        self.h / self.ch
    }

    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, a: u32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a == 0 {
            return;
        }
        let d = &mut self.buf[(y * self.w + x) as usize];
        let a = a.min(255);
        if a == 255 {
            *d = 0xff00_0000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
            return;
        }
        let i = 255 - a;
        let ch = |s: u8, sh: u32| ((s as u32 * a + ((*d >> sh) & 255) * i) / 255) << sh;
        let alpha = (a + (*d >> 24) * i / 255) << 24;
        *d = alpha | ch(c[0], 16) | ch(c[1], 8) | ch(c[2], 0);
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, a: u32) {
        for j in y.max(0)..(y + h).min(self.h) {
            for i in x.max(0)..(x + w).min(self.w) {
                self.blend(i, j, c, a);
            }
        }
    }

    /// Signo centrado en una celda que empieza en (x, y) píxeles.
    pub fn glyph(&mut self, x: i32, y: i32, ch: char, px: f32, c: Rgb, a: u32, bold: bool) {
        let g = self.fonts.glyph(ch, px, bold);
        let (m, bits) = (&g.0, &g.1);
        let gx = x + m.xmin;
        let gy = y + (px * 1.02).round() as i32 - m.height as i32 - m.ymin;
        for j in 0..m.height {
            for i in 0..m.width {
                let k = bits[j * m.width + i] as u32 * a / 255;
                self.blend(gx + i as i32, gy + j as i32, c, k);
            }
        }
    }

    /// Una celda de la rejilla. Bloques, líneas y braille se dibujan a mano para que no queden rendijas.
    pub fn cell(&mut self, col: i32, row: i32, ch: char, c: Rgb, bold: bool) {
        let (cw, h) = (self.cw, self.ch);
        let (x, y) = (col * cw, row * h);
        let (hw, hh) = (cw / 2, h / 2);
        let t = (cw / 7).max(1);
        match ch {
            ' ' => {}
            '█' => self.rect(x, y, cw, h, c, 255),
            '▀' => self.rect(x, y, cw, hh, c, 255),
            '▄' => self.rect(x, y + hh, cw, h - hh, c, 255),
            '━' => self.rect(x, y + hh - t, cw, t * 2, c, 255),
            '─' => self.rect(x, y + hh, cw, t, c, 255),
            '═' | '║' | '╔' | '╗' | '╚' | '╝' => {
                let g = (cw / 4).max(1);
                // brazos: izquierda, derecha, arriba, abajo
                let (l, r, u, d) = match ch {
                    '═' => (true, true, false, false),
                    '║' => (false, false, true, true),
                    '╔' => (false, true, false, true),
                    '╗' => (true, false, false, true),
                    '╚' => (false, true, true, false),
                    _ => (true, false, true, false),
                };
                let (mx, my) = (x + hw, y + hh);
                for s in [-g, g] {
                    if l {
                        self.rect(x, my + s, hw + g + 1, t, c, 255);
                    }
                    if r {
                        self.rect(mx - g, my + s, cw - hw + g, t, c, 255);
                    }
                    if u {
                        self.rect(mx + s, y, t, hh + g + 1, c, 255);
                    }
                    if d {
                        self.rect(mx + s, my - g, t, h - hh + g, c, 255);
                    }
                }
            }
            '\u{2800}'..='\u{28ff}' => {
                let bits = ch as u32 - 0x2800;
                let d = (cw / 4).max(2);
                for (b, (dx, dy)) in [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)].iter().enumerate() {
                    if bits >> b & 1 == 1 {
                        self.rect(x + dx * hw + (hw - d) / 2, y + dy * h / 4 + (h / 4 - d) / 2, d, d, c, 255);
                    }
                }
            }
            _ => self.glyph(x, y, ch, self.px, c, 255, bold),
        }
    }

    pub fn text(&mut self, col: i32, row: i32, s: &str, c: Rgb, bold: bool) {
        for (i, ch) in s.chars().enumerate() {
            self.cell(col + i as i32, row, ch, c, bold);
        }
    }

    /// Sombra ovalada suave: da contraste sin dibujar cajas.
    pub fn sombra(&mut self, cx: f32, cy: f32, w: f32, h: f32, k: f32) {
        let (rx, ry) = (w / 2.0, h / 2.0);
        for y in ((cy - ry) as i32).max(0)..((cy + ry) as i32).min(self.h) {
            for x in ((cx - rx) as i32).max(0)..((cx + rx) as i32).min(self.w) {
                let r = (((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2)).sqrt();
                if r >= 1.0 {
                    continue;
                }
                let a = if r < 0.55 {
                    1.0 - r / 0.55 * 0.1
                } else if r < 0.8 {
                    0.9 - (r - 0.55) / 0.25 * 0.48
                } else {
                    0.42 * (1.0 - r) / 0.2
                };
                self.blend(x, y, [9, 9, 11], (a * k * 255.0) as u32);
            }
        }
    }
}

// ── piezas para los widgets modernos ──
impl Canvas<'_> {
    /// Rectángulo de esquinas redondas y bordes suaves.
    pub fn redondo(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgb, a: u32) {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        for j in y.floor() as i32..(y + h).ceil() as i32 {
            for i in x.floor() as i32..(x + w).ceil() as i32 {
                let (px, py) = (i as f32 + 0.5, j as f32 + 0.5);
                let dx = (x + r - px).max(px - (x + w - r)).max(0.0);
                let dy = (y + r - py).max(py - (y + h - r)).max(0.0);
                let cubre = if dx > 0.0 && dy > 0.0 { (r - dx.hypot(dy) + 0.5).clamp(0.0, 1.0) } else if px >= x && px <= x + w && py >= y && py <= y + h { 1.0 } else { 0.0 };
                self.blend(i, j, c, (a as f32 * cubre) as u32);
            }
        }
    }
    /// Línea gruesa con puntas redondas.
    pub fn linea(&mut self, a: (f32, f32), b: (f32, f32), grosor: f32, c: Rgb) {
        let r = grosor / 2.0;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        for j in (a.1.min(b.1) - r - 1.0) as i32..=(a.1.max(b.1) + r + 1.0) as i32 {
            for i in (a.0.min(b.0) - r - 1.0) as i32..=(a.0.max(b.0) + r + 1.0) as i32 {
                let (px, py) = (i as f32 + 0.5 - a.0, j as f32 + 0.5 - a.1);
                let t = ((px * dx + py * dy) / l2).clamp(0.0, 1.0);
                let cubre = (r - (px - t * dx).hypot(py - t * dy) + 0.5).clamp(0.0, 1.0);
                self.blend(i, j, c, (cubre * 255.0) as u32);
            }
        }
    }
    pub fn medir(&mut self, s: &str, px: f32, bold: bool) -> f32 {
        s.chars().map(|ch| self.fonts.glyph(ch, px, bold).0.advance_width).sum()
    }
    /// Texto de cualquier tamaño; (x, y) es la esquina de arriba. Devuelve el ancho.
    pub fn letra(&mut self, x: f32, y: f32, s: &str, px: f32, c: Rgb, bold: bool) -> f32 {
        let mut cx = x;
        for ch in s.chars() {
            self.glyph(cx.round() as i32, y.round() as i32, ch, px, c, 255, bold);
            cx += self.fonts.glyph(ch, px, bold).0.advance_width;
        }
        cx - x
    }
    pub fn centrado(&mut self, cx: f32, y: f32, s: &str, px: f32, c: Rgb, bold: bool) {
        let w = self.medir(s, px, bold);
        self.letra(cx - w / 2.0, y, s, px, c, bold);
    }
    /// Fondo de tarjeta: gris #17171a con borde fino.
    pub fn tarjeta(&mut self, borde: Rgb) {
        let (w, h) = (self.w as f32, self.h as f32);
        self.redondo(0.0, 0.0, w, h, 22.0, borde, 90);
        self.redondo(1.5, 1.5, w - 3.0, h - 3.0, 20.5, [0x17, 0x17, 0x1a], 232);
    }
}

// ── reacción al ratón y vistas previas ──
impl Canvas<'_> {
    /// Aclara lo dibujado cerca del cursor, como una linterna. No pinta donde no hay nada.
    pub fn brillo(&mut self, cx: f32, cy: f32, radio: f32, k: f32) {
        for y in ((cy - radio) as i32).max(0)..((cy + radio) as i32).min(self.h) {
            for x in ((cx - radio) as i32).max(0)..((cx + radio) as i32).min(self.w) {
                let i = (y * self.w + x) as usize;
                let p = self.buf[i];
                let a = p >> 24;
                if a == 0 {
                    continue;
                }
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / radio;
                if d >= 1.0 {
                    continue;
                }
                let f = ((1.0 - d) * (1.0 - d) * k * 190.0) as u32;
                let sube = |sh: u32| {
                    let c = (p >> sh) & 255;
                    (c + (a.saturating_sub(c) * f >> 8)) << sh
                };
                self.buf[i] = (a << 24) | sube(16) | sube(8) | sube(0);
            }
        }
    }

    /// Pega otro lienzo reducido (sin agrandar) y centrado en el hueco dado.
    pub fn pegar(&mut self, src: &[u32], sw: i32, sh: i32, x: f32, y: f32, w: f32, h: f32) {
        let k = (w / sw as f32).min(h / sh as f32).min(1.0);
        let (dw, dh) = ((sw as f32 * k) as i32, (sh as f32 * k) as i32);
        let (x0, y0) = ((x + (w - dw as f32) / 2.0) as i32, (y + (h - dh as f32) / 2.0) as i32);
        for j in 0..dh {
            let (a, b) = ((j as f32 / k) as i32, (((j + 1) as f32 / k) as i32).min(sh));
            for i in 0..dw {
                let (c, d) = ((i as f32 / k) as i32, (((i + 1) as f32 / k) as i32).min(sw));
                let mut s = [0u32; 4];
                let mut n = 0;
                for v in a..b.max(a + 1).min(sh) {
                    for u in c..d.max(c + 1).min(sw) {
                        let p = src[(v * sw + u) as usize];
                        for (q, t) in s.iter_mut().enumerate() {
                            *t += (p >> (q * 8)) & 255;
                        }
                        n += 1;
                    }
                }
                let (dx, dy) = (x0 + i, y0 + j);
                if n == 0 || dx < 0 || dy < 0 || dx >= self.w || dy >= self.h {
                    continue;
                }
                let o = &mut self.buf[(dy * self.w + dx) as usize];
                let resto = 255 - s[3] / n;
                let mezcla = |q: usize| ((s[q] / n + ((*o >> (q * 8)) & 255) * resto / 255).min(255)) << (q * 8);
                *o = mezcla(0) | mezcla(1) | mezcla(2) | mezcla(3);
            }
        }
    }
}
