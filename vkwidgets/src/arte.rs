//! El arte del tema (luna, nubes y estrellas). Los dibujos se leen de ~/Imágenes/Arte-ASCII.
use crate::{config::Config, draw::{Canvas, mezcla}, theme::Pal};
use std::{collections::HashMap, sync::{Mutex, OnceLock}};

pub fn lee(nombre: &str) -> Vec<String> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<String>>>> = OnceLock::new();
    let mut m = CACHE.get_or_init(Default::default).lock().unwrap();
    m.entry(nombre.to_string())
        .or_insert_with(|| std::fs::read_to_string(crate::home(&format!("Imágenes/Arte-ASCII/{nombre}.txt"))).map(|t| t.trim_end().lines().map(str::to_string).collect()).unwrap_or_default())
        .clone()
}

/// dibujito de un widget, en su esquina de arriba a la derecha y por detrás de lo demás
pub fn fondo(c: &mut Canvas, config: &Config, id: &str, pal: Pal) {
    // el nombre ya es arte (y tiene su estilo "luna")
    if !config.arte(id) || id == "nombre" {
        return;
    }
    let l = lee(&format!("widgets/{id}"));
    let ancho = l.iter().map(|s| s.chars().count()).max().unwrap_or(0) as i32;
    if ancho == 0 {
        return;
    }
    let z = config.escala(id).clamp(0.7, 1.6);
    let (px, cw, ch) = (11.0 * z, (6.6 * z).round() as i32, (13.0 * z).round() as i32);
    // esquina y fuerza de cada uno, para que no tape lo que se lee
    let (izquierda, abajo, fuerza) = match id {
        "calendario" => (false, true, 0.35),
        "reproductor" => (false, true, 0.45),
        "clima" => (false, false, 0.4),
        "frase" => (false, true, 0.55),
        "notas" => (false, true, 0.9),
        "temporizador" => (true, false, 0.55),
        "lava" => (true, false, 0.8),
        _ => (false, false, 1.0),
    };
    let x0 = if izquierda { 8 } else { c.w - ancho * cw - 12 };
    let y0 = if abajo { c.h - l.len() as i32 * ch - 10 } else { 10 };
    for (j, linea) in l.iter().enumerate() {
        for (i, s) in linea.chars().enumerate() {
            if s == ' ' {
                continue;
            }
            let (col, a) = match s {
                '@' | '%' | '#' | '&' => (pal.acc(0, 1.05), 190),
                '*' | '+' | '.' | '·' => ([236, 236, 242], 150),
                _ => (mezcla(pal.tint(170), pal.acc(0, 1.0), 0.12), 135),
            };
            c.glyph(x0 + i as i32 * cw, y0 + j as i32 * ch, s, px, col, (a as f32 * fuerza) as u32, true);
        }
    }
}
