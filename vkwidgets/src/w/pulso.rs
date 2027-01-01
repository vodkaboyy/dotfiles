use super::{Ctx, Widget};
use crate::{draw::Canvas, util};
use std::collections::HashMap;

pub struct Pulso {
    v: [f32; 4],
    m: [f32; 4],
    espera: f32,
    cpu0: (u64, u64),
    red0: (u64, u64),
    red: (f32, f32),
    proc0: HashMap<u32, u64>,
    top: Vec<(String, f32)>,
    temp_cpu: String,
    temp_gpu: String,
    gpu: String,
}

fn cpu() -> (u64, u64) {
    let s = util::rd("/proc/stat");
    let v: Vec<u64> = s.lines().next().unwrap_or("").split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
    (v.iter().sum(), v.get(3).unwrap_or(&0) + v.get(4).unwrap_or(&0))
}
fn red() -> (u64, u64) {
    let mut t = (0, 0);
    for l in util::rd("/proc/net/dev").lines().skip(2) {
        if let Some((n, x)) = l.split_once(':') {
            if std::path::Path::new(&format!("/sys/class/net/{}/device", n.trim())).exists() {
                let x: Vec<u64> = x.split_whitespace().filter_map(|a| a.parse().ok()).collect();
                if x.len() > 8 {
                    t.0 += x[0];
                    t.1 += x[8];
                }
            }
        }
    }
    t
}
fn procs() -> HashMap<u32, (String, u64)> {
    let mut o = HashMap::new();
    for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let s = util::rd(&format!("/proc/{pid}/stat"));
        let (Some(a), Some(b)) = (s.find('('), s.rfind(')')) else { continue };
        let f: Vec<&str> = s.get(b + 2..).unwrap_or("").split_whitespace().collect();
        if f.len() > 12 {
            let t = f[11].parse::<u64>().unwrap_or(0) + f[12].parse::<u64>().unwrap_or(0);
            o.insert(pid, (s[a + 1..b].to_string(), t));
        }
    }
    o
}

impl Pulso {
    pub fn new() -> Self {
        let mut hw = HashMap::new();
        for e in std::fs::read_dir("/sys/class/hwmon").into_iter().flatten().flatten() {
            let d = e.path().display().to_string();
            hw.insert(util::rd(&format!("{d}/name")).trim().to_string(), format!("{d}/temp1_input"));
        }
        let gpu = (0..4).map(|i| format!("/sys/class/drm/card{i}/device/gpu_busy_percent")).find(|p| std::path::Path::new(p).exists()).unwrap_or_default();
        Pulso {
            v: [0.0; 4],
            m: [0.0; 4],
            espera: 0.0,
            cpu0: cpu(),
            red0: red(),
            red: (0.0, 0.0),
            proc0: procs().into_iter().map(|(k, v)| (k, v.1)).collect(),
            top: vec![],
            temp_cpu: hw.get("k10temp").or(hw.get("coretemp")).cloned().unwrap_or_default(),
            temp_gpu: hw.get("amdgpu").cloned().unwrap_or_default(),
            gpu,
        }
    }
    fn medir(&mut self, d: f32) {
        let c = cpu();
        let q = (c.0.saturating_sub(self.cpu0.0)).max(1) as f32;
        self.m[0] = 1.0 - c.1.saturating_sub(self.cpu0.1) as f32 / q;
        self.cpu0 = c;
        self.m[1] = util::rd(&self.gpu).trim().parse::<f32>().unwrap_or(0.0) / 100.0;
        (self.m[2], self.m[3]) = util::ram_disco();
        let r = red();
        self.red = (r.0.saturating_sub(self.red0.0) as f32 / d, r.1.saturating_sub(self.red0.1) as f32 / d);
        self.red0 = r;
        let p = procs();
        let mut g: HashMap<String, u64> = HashMap::new();
        for (i, (n, t)) in &p {
            let x = t.saturating_sub(*self.proc0.get(i).unwrap_or(t));
            if x > 0 {
                *g.entry(n.clone()).or_default() += x;
            }
        }
        self.proc0 = p.into_iter().map(|(k, v)| (k, v.1)).collect();
        let mut top: Vec<_> = g.into_iter().map(|(a, b)| (a, b as f32 / q * 100.0)).collect();
        top.sort_by(|a, b| b.1.total_cmp(&a.1));
        top.truncate(7);
        self.top = top;
    }
}

impl Widget for Pulso {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        crate::lanzar(&crate::home(".local/bin/btop-grande").display().to_string(), &[]);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        self.espera += cx.dt;
        if self.espera > 2.0 || self.top.is_empty() && self.espera > 0.5 {
            let d = self.espera;
            self.espera = 0.0;
            self.medir(d);
        }
        let paso = (cx.dt / 0.12).clamp(0.2, 2.0);
        for i in 0..4 {
            self.v[i] += (self.m[i] - self.v[i]) * (0.16 * paso).min(1.0);
        }
        let p = cx.pal;
        let (_, h) = (c.cols(), c.rows());
        let (mxc, myc, k) = (cx.mx / c.cw as f32, cx.my / c.ch as f32, cx.k);
        let ry = (h * 2 - 4).min(50) as f32;
        let (cy, cxx) = (ry + 1.0, ry + 4.0);
        let dc = (mxc * 2.0 - cxx).hypot(myc * 4.0 - cy);
        let sel: Option<usize> = if k > 0.25 && dc < ry + 7.0 { (0..4).min_by(|&a, &b| (dc - (ry - a as f32 * 10.0 - 2.0)).abs().total_cmp(&(dc - (ry - b as f32 * 10.0 - 2.0)).abs())) } else { None };
        // dónde hay letras: ahí no se pintan puntos
        let mut textos: Vec<(i32, i32, String, [u8; 3], bool)> = vec![];
        let mut tx = |x: i32, y: i32, s: String, col: [u8; 3], b: bool| textos.push((x, y, s, col, b));
        let leer = |f: &str| util::rd(f).trim().parse::<i32>().unwrap_or(0) / 1000;
        let (mx, my) = (cxx as i32 / 2, cy as i32 / 4);
        const NM: [&str; 4] = ["cpu", "gráfica", "memoria", "disco"];
        match sel {
            Some(s) => {
                tx(mx - 3, my - 1, format!("{:.0}%", self.v[s] * 100.0), p.tint(245), false);
                tx(mx - 3, my, NM[s].into(), p.acc(0, 1.0), false);
            }
            None => {
                tx(mx - 3, my - 1, format!("{}°C", leer(&self.temp_cpu)), p.tint(245), false);
                tx(mx - 3, my, "cpu".into(), p.tint(130), false);
            }
        }
        for (i, (n, v)) in ["cpu", "gpu", "ram", "disco"].iter().zip(self.v).enumerate() {
            tx(mx + 2, my + 3 + i as i32, format!("{n:<6}{:3.0}%", v * 100.0), p.acc(i, 1.1), false);
        }
        let n_filas = self.top.len() + 1;
        for i in 0..n_filas {
            let y = if h > 20 { 2 + i as i32 * 2 } else { 1 + i as i32 };
            let dy = (y as f32 * 4.0 - cy) / ry;
            let x = ((cxx + (1.0 - dy * dy).max(0.0).sqrt() * ry) / 2.0) as i32 + 4;
            if i == 0 {
                tx(x, y, "lo que más gasta".into(), p.tint(190), false);
                continue;
            }
            let (a, b) = &self.top[i - 1];
            let a: String = a.chars().take(15).collect();
            if k > 0.25 && sel.is_none() && (myc - y as f32 - 0.5).abs() < 1.0 && mxc >= x as f32 - 4.0 {
                tx(x - 2, y, "▸".into(), p.acc(0, 1.0), true);
                tx(x, y, "●".into(), p.acc(0, 1.0), true);
                tx(x + 2, y, a, p.acc(0, 1.3), true);
                tx(x + 18, y, format!("{b:4.1}%"), p.acc(0, 1.3), true);
            } else {
                tx(x, y, if *b > 8.0 { "●" } else { "•" }.into(), p.acc(if *b > 8.0 { 0 } else { 3 }, 1.0), false);
                tx(x + 2, y, a, p.tint(if i < 4 { 240 } else { 195 }), false);
                tx(x + 18, y, format!("{b:4.1}%"), if i < 4 { p.acc(1, 1.0) } else { p.tint(130) }, false);
            }
        }
        let val = |v: f32| if v > 1048576.0 { format!("{:.1} MB/s", v / 1048576.0) } else { format!("{:.0} KB/s", v / 1024.0) };
        tx(cxx as i32 / 2 + ry as i32 / 2 - 6, (h - 1).min(my + 9), format!("↓ {}   ↑ {}   gráfica {}°C", val(self.red.0), val(self.red.1), leer(&self.temp_gpu)), p.acc(1, 1.0), false);
        // aros: pista tenue y encima lo que se está usando
        let (ux, uy) = (c.cw as f32 / 2.0, c.ch as f32 / 4.0);
        let centro = (cxx * ux, cy * uy);
        for (i, v) in self.v.iter().enumerate() {
            let s = sel == Some(i);
            let r = (ry - i as f32 * 10.0 - 2.0) * uy;
            let punto = |t: f32| {
                let a = (135.0 + t * 270.0f32).to_radians();
                (centro.0 + a.cos() * r, centro.1 + a.sin() * r)
            };
            for paso in 0..72 {
                let (a, b) = (paso as f32 / 72.0, (paso + 1) as f32 / 72.0);
                let m = punto((a + b) / 2.0);
                let (tc, tf) = ((m.0 / c.cw as f32) as i32, (m.1 / c.ch as f32) as i32);
                if textos.iter().any(|t| t.1 == tf && tc >= t.0 - 1 && tc <= t.0 + t.2.chars().count() as i32) {
                    continue;
                }
                let on = a < *v;
                let col = if on { p.acc(i, if s { 1.45 } else if sel.is_none() { 1.1 } else { 0.7 }) } else { [48, 48, 55] };
                c.linea(punto(a), punto(if on { b.min(*v) } else { b }), if s { 13.0 } else { 10.0 }, col);
            }
        }
        for (x, y, s, col, b) in textos {
            c.text(x, y, &s, col, b);
        }
        if k > 0.0 { 0.05 } else if self.v.iter().zip(self.m).any(|(v, m)| (v - m).abs() > 0.004) { 0.12 } else { 0.5 }
    }
}
