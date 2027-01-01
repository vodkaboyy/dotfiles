//! Portada en ASCII sobre un vinilo que gira; recupera su color bajo el cursor.
use super::{Ctx, Widget};
use crate::{draw::{Canvas, Fonts, Rgb, mezcla}, musica, util::rd};
use image::{DynamicImage, GrayImage, imageops::{self, FilterType}};

const RAMP: &str = ":;+*xcsaoXZ0#%8&@";
const CW: usize = 4;
const CHH: usize = 8;

/// Forma de cada signo en una celda de 4x8
struct Conv {
    g: Vec<[f32; CW * CHH]>,
    m: Vec<f32>,
    z: Vec<[f32; CW * CHH]>,
    v: Vec<f32>,
    ramp: Vec<usize>,
}

impl Conv {
    fn new(fonts: &mut Fonts) -> Self {
        const K: usize = 8;
        let px = (CW * K) as f32 / 0.6;
        let g: Vec<[f32; 32]> = (33u8..127)
            .map(|c| {
                let gl = fonts.glyph(c as char, px, true);
                let (m, bits) = (&gl.0, &gl.1);
                let asc = px * 1.02;
                let desc = px * 0.3;
                let base = ((CHH * K) as f32 - asc - desc) / 2.0 + asc;
                let mut cel = [0.0f32; 32];
                for j in 0..m.height {
                    for i in 0..m.width {
                        let x = m.xmin + i as i32;
                        let y = base as i32 - m.height as i32 - m.ymin + j as i32;
                        if x >= 0 && y >= 0 && (x as usize) < CW * K && (y as usize) < CHH * K {
                            cel[y as usize / K * CW + x as usize / K] += bits[j * m.width + i] as f32 / 255.0 / (K * K) as f32;
                        }
                    }
                }
                cel
            })
            .collect();
        let m: Vec<f32> = g.iter().map(|c| c.iter().sum::<f32>() / 32.0).collect();
        let z: Vec<[f32; 32]> = g.iter().zip(&m).map(|(c, m)| c.map(|x| x - m)).collect();
        let v = z.iter().map(|c| c.iter().map(|x| x * x).sum::<f32>() + 1e-4).collect();
        let mut ramp: Vec<usize> = RAMP.bytes().map(|c| (c - 33) as usize).collect();
        ramp.sort_by(|&a, &b| m[a].total_cmp(&m[b]));
        Conv { g, m, z, v, ramp }
    }

    /// (signo, color de letra, color de fondo) de cada celda
    fn cells(&self, im: &DynamicImage, cols: usize, rows: usize) -> Vec<(usize, Rgb, Rgb)> {
        let g = im.resize_to_fill((cols * CW) as u32, (rows * CHH) as u32, FilterType::Lanczos3).to_luma8();
        // contraste: recortar extremos, realzar detalle local y curva de película
        let mut h = [0usize; 256];
        g.pixels().for_each(|p| h[p.0[0] as usize] += 1);
        let tot = (g.width() * g.height()) as usize;
        let corte = |it: &mut dyn Iterator<Item = usize>, n: usize| { let mut s = 0; { for i in it { s += h[i]; if s > n { return i; } } 0 } };
        let lo = corte(&mut (0..256), tot / 100) as f32;
        let hi = corte(&mut (0..256).rev(), tot / 200) as f32;
        let g = GrayImage::from_fn(g.width(), g.height(), |x, y| image::Luma([((g.get_pixel(x, y).0[0] as f32 - lo) * 255.0 / (hi - lo).max(1.0)).clamp(0.0, 255.0) as u8]));
        let base = imageops::fast_blur(&g, 28.0);
        let g = GrayImage::from_fn(g.width(), g.height(), |x, y| {
            let (a, b) = (g.get_pixel(x, y).0[0] as f32, base.get_pixel(x, y).0[0] as f32);
            let a = (a + (a - b) * 0.35).clamp(0.0, 255.0) / 255.0;
            let a = a * a * (3.0 - 2.0 * a) * 0.6 + a * 0.4;
            image::Luma([(a * 243.0 + 4.0) as u8])
        });
        let g = imageops::blur(&g, 0.6);
        let mut out = vec![];
        for r in 0..rows {
            for c in 0..cols {
                let p: [f32; 32] = std::array::from_fn(|i| g.get_pixel((c * CW + i % CW) as u32, (r * CHH + i / CW) as u32).0[0] as f32);
                let mu = p.iter().sum::<f32>() / 32.0;
                let (mut k, mut best, mut d) = (0, -1.0, 0.0);
                for (i, z) in self.z.iter().enumerate() {
                    let cov = z.iter().zip(&p).map(|(a, b)| a * b).sum::<f32>() / self.v[i];
                    let gain = cov * cov * self.v[i];
                    if gain > best {
                        (k, best, d) = (i, gain, cov);
                    }
                }
                let var = p.iter().map(|x| (x - mu) * (x - mu)).sum::<f32>() + 1.0;
                d *= 0.5 + 0.5 * (best / var).clamp(0.0, 1.0).sqrt();
                let (mut fg, mut bg) = (mu + d * (1.0 - self.m[k]), mu - d * self.m[k]);
                if d.abs() < 34.0 {
                    let n = r * cols + c;
                    let j = ((n * 7 + n / cols * 3) % 3) as i32 - 1;
                    let i = ((mu / 255.0 * (self.ramp.len() - 1) as f32) as i32 + j).clamp(0, self.ramp.len() as i32 - 1);
                    k = self.ramp[i as usize];
                    let dd = (mu * 0.32 + 10.0).clamp(0.0, 64.0);
                    fg = mu + dd * (1.0 - self.m[k]);
                    bg = mu - dd * self.m[k];
                }
                let u = |x: f32| x.clamp(0.0, 255.0) as u8;
                out.push((k, [u(fg * 0.9 + 8.0); 3], [u(bg * 0.38); 3]));
            }
        }
        let _ = &self.g;
        out
    }
}

struct Disco {
    cells: Vec<(usize, Rgb, Rgb)>,
    color: image::RgbImage,
}

pub struct Cover {
    conv: Option<Conv>,
    url: String,
    disco: Option<Disco>,
    anterior: Option<Disco>,
    cambio: f32,
    giro: f32,
    kc: f32,
}

impl Cover {
    pub fn new() -> Self {
        Cover { conv: None, url: "-".into(), disco: None, anterior: None, cambio: 9.0, giro: 0.0, kc: 0.0 }
    }
    fn cargar(url: &str) -> DynamicImage {
        let im = if url.starts_with("http") {
            let f = musica::cache(url, "img");
            if !f.exists() {
                let _ = std::process::Command::new("curl").args(["-sf", "--max-time", "8", "-o"]).arg(&f).arg("--").arg(url).status();
            }
            image::ImageReader::open(&f).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok())
        } else {
            url.strip_prefix("file://").and_then(|p| image::open(p.replace("%20", " ")).ok())
        };
        let _ = rd;
        im.or_else(|| image::open(crate::home(".local/share/ascii-desk/foto.png")).ok()).unwrap_or_else(|| DynamicImage::new_rgb8(8, 8))
    }
}

impl Widget for Cover {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (w, h) = (c.cols(), c.rows());
        let n = (w.min(h * 2) / 2 * 2) as usize;
        let r = n / 2;
        let (ox, oy) = ((w - n as i32) / 2, (h - r as i32) / 2);
        let e = musica::estado();
        let url = e.track.as_ref().map(|t| t.art.clone()).unwrap_or_default();
        let m = (n as f32 * 0.70 / 2.0).round() as usize * 2;
        if url != self.url {
            self.url = url.clone();
            let conv = self.conv.get_or_insert_with(|| Conv::new(c.fonts));
            let im = Self::cargar(&url);
            let cells = conv.cells(&im, m, m / 2);
            let color = im.resize_to_fill(m as u32, (m / 2) as u32 * 2, FilterType::Lanczos3).to_rgb8();
            let color = imageops::resize(&color, m as u32, (m / 2) as u32, FilterType::Triangle);
            self.anterior = self.disco.replace(Disco { cells, color });
            self.cambio = 0.0;
        }
        let play = e.track.as_ref().is_some_and(|t| t.sonando);
        let (mx, my) = (cx.mx / c.cw as f32, cx.my / c.ch as f32);
        let cerca = if ((mx - ox as f32) / n as f32 * 2.0 - 1.0).hypot((my - oy as f32) / r as f32 * 2.0 - 1.0) < 1.0 { cx.k } else { 0.0 };
        if play || cerca > 0.05 {
            self.giro += cx.dt.min(0.2) * (1.5 * play as i32 as f32 + 5.0 * cerca);
        }
        self.kc += ((cerca > 0.3) as i32 as f32 - self.kc) * (cx.dt * 7.0).min(1.0);
        self.cambio += cx.dt;
        let p = self.cambio / 1.2;
        let ac = cx.pal.acc(0, 1.0).map(|x| x as f32);
        let mx_ac = ac.iter().fold(1.0f32, |a, &b| a.max(b));
        let (Some(d), Some(conv)) = (&self.disco, &self.conv) else { return 0.5 };
        let surcos = ['|', '/', '-', '\\'];
        let (a0, b0) = ((r - m / 2) / 2, (n - m) / 2);
        for y in 0..r {
            for x in 0..n {
                let dx = (x as f32 + 0.5 - n as f32 / 2.0) / (n as f32 / 2.0);
                let dy = (y as f32 + 0.5 - r as f32 / 2.0) / (r as f32 / 2.0);
                let q = dx.hypot(dy);
                if q > 1.0 {
                    continue;
                }
                let an = dy.atan2(dx);
                // en el cambio de canción se funde en espiral
                let e_ = (p * 1.9 - ((an + std::f32::consts::PI) / std::f32::consts::TAU + q) / 2.0 * 0.9).clamp(0.0, 1.0);
                let disco = if e_ < 0.5 { self.anterior.as_ref().unwrap_or(d) } else { d };
                let (ch, fg, bg) = if q < 0.045 {
                    (' ', [12; 3], [12; 3])
                } else if q < 0.70 {
                    if y >= a0 && y < a0 + m / 2 && x >= b0 && x < b0 + m {
                        let (k, mut fg, mut bg) = disco.cells[(y - a0) * m + (x - b0)];
                        if self.kc > 0.01 {
                            let co = disco.color.get_pixel((x - b0) as u32, (y - a0) as u32).0;
                            fg = mezcla(fg, co.map(|v| (v as f32 * 1.12 + 18.0).min(255.0) as u8), self.kc);
                            bg = mezcla(bg, co.map(|v| (v as f32 * 0.6) as u8), self.kc);
                        }
                        ((33 + k as u8) as char, fg, bg)
                    } else {
                        ('-', [0; 3], [13; 3])
                    }
                } else {
                    // brillo del vinilo: dos reflejos que giran
                    let luz = ((an - self.giro) * 2.0).cos().clamp(0.0, 1.0).powi(7);
                    let mut s = 34.0 + 22.0 * ((q * n as f32 / 2.0 / 2.6) as i32 % 2) as f32 + 120.0 * luz;
                    if q > 0.965 {
                        s = s * 0.6 + 40.0;
                    }
                    let col: Rgb = std::array::from_fn(|i| (s * (0.72 + 0.28 * luz) * (ac[i] / mx_ac * 0.55 + 0.45)).min(255.0) as u8);
                    let i = ((an + std::f32::consts::FRAC_PI_2) / std::f32::consts::FRAC_PI_4).round() as i32;
                    (surcos[i.rem_euclid(4) as usize], col, [13; 3])
                };
                c.rect((ox + x as i32) * c.cw, (oy + y as i32) * c.ch, c.cw, c.ch, bg, 255);
                c.cell(ox + x as i32, oy + y as i32, ch, fg, true);
            }
        }
        let _ = conv;
        if p < 1.0 || cerca > 0.05 || (self.kc > 0.01 && self.kc < 0.99) { 0.045 } else if play { 0.1 } else { 0.4 }
    }
}
