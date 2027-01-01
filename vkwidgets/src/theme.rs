//! Colores: los calcula el escritorio en ~/.cache/ascii-desk/theme.json; aquí se funden al cambiar.
use crate::draw::{Rgb, mezcla};
use std::time::{Instant, SystemTime};

#[derive(Clone, Copy)]
pub struct Pal {
    pub c: [Rgb; 4],
    pub mono: bool,
}

impl Pal {
    /// acento: 0 normal, 1 claro, 2 vivo, 3 oscuro. k<1 oscurece, k>1 aclara.
    pub fn acc(&self, i: usize, k: f32) -> Rgb {
        self.c[i % 4].map(|x| {
            let x = x as f32;
            (if k <= 1.0 { x * k } else { x + (255.0 - x) * (k - 1.0) }).round().clamp(0.0, 255.0) as u8
        })
    }
    /// gris teñido suavemente con el color principal
    pub fn tint(&self, n: i32) -> Rgb {
        let n = n.clamp(0, 255) as f32;
        if self.mono {
            return [n as u8; 3];
        }
        let m = self.c[0].iter().copied().max().unwrap_or(1).max(1) as f32;
        let q = if n < 215.0 { 0.34 } else { 0.16 };
        self.c[0].map(|x| (n * ((1.0 - q) + q * x as f32 / m)).round() as u8)
    }
}

pub struct Theme {
    old: Pal,
    new: Pal,
    since: Instant,
    mtime: Option<SystemTime>,
}

fn path() -> std::path::PathBuf {
    crate::home(".cache/ascii-desk/theme.json")
}

fn read() -> Option<Pal> {
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(path()).ok()?).ok()?;
    let c = |k: &str| -> Option<Rgb> {
        let a = v[k].as_array()?;
        Some(std::array::from_fn(|i| a.get(i).and_then(|x| x.as_u64()).unwrap_or(0) as u8))
    };
    Some(Pal { c: [c("acc")?, c("acc2")?, c("acc3")?, c("acc4")?], mono: v["mono"].as_bool().unwrap_or(true) })
}

impl Theme {
    pub fn new() -> Self {
        let def = Pal { c: [[193, 164, 240], [225, 208, 250], [153, 110, 219], [126, 98, 168]], mono: true };
        let p = read().unwrap_or(def);
        Theme { old: p, new: p, since: Instant::now(), mtime: None }
    }
    pub fn refresh(&mut self) {
        let m = std::fs::metadata(path()).and_then(|m| m.modified()).ok();
        if m != self.mtime {
            if let Some(p) = read() {
                self.old = self.get();
                self.new = p;
                self.since = Instant::now();
                self.mtime = m;
            }
        }
    }
    pub fn get(&self) -> Pal {
        let k = (self.since.elapsed().as_secs_f32() / 1.6).min(1.0);
        let k = k * k * (3.0 - 2.0 * k);
        Pal { c: std::array::from_fn(|i| mezcla(self.old.c[i], self.new.c[i], k)), mono: self.new.mono }
    }
}
