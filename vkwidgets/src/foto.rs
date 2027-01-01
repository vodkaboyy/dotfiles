//! `vkwidgets foto salida.png [fondo.png]`: dibuja los widgets activos en una imagen, sin tocar el escritorio.
use crate::{config::Config, draw::{Canvas, Fonts}, theme::Theme, w::{self, Ctx, TODOS}};
use std::time::{Duration, Instant};

pub fn metrica(id: &str, pt: f32, z: f32) -> (f32, i32, i32) {
    let px = pt * 4.0 / 3.0 * z;
    let r = |v: f32| (v.round() as i32).max(2);
    if id == "foto" { (6.7 * z, r(4.0 * z), r(8.0 * z)) } else { (px, r(px * 0.6), r(px * 1.32)) }
}
pub fn medida(i: &w::Info, config: &Config) -> (i32, i32) {
    let z = if i.id == "medusa" { 1.0 } else { config.escala(i.id) };
    let (w, h) = w::tam(i, config);
    ((w as f32 * z).round() as i32, (h as f32 * z).round() as i32)
}
/// las sombras grandes solo acompañan al diseño original
pub fn sombras(i: &w::Info, config: &Config) -> &'static [(i32, i32, i32, i32, f32)] {
    if w::tam(i, config) != (i.w, i.h) { &[] } else { i.sombras }
}

/// con `cuadros > 0` guarda además esa cantidad de imágenes seguidas (10 por segundo) en la carpeta `salida`
pub fn foto(salida: &str, fondo: Option<&str>, cuadros: u32) {
    let (w, h) = (1920i32, 1080i32);
    let mut base: Vec<u32> = match fondo.and_then(|f| image::open(f).ok()) {
        Some(im) => im.resize_to_fill(w as u32, h as u32, image::imageops::FilterType::Triangle).to_rgb8().pixels().map(|p| 0xff00_0000 | (p[0] as u32 * 55 / 100 + 10) << 16 | (p[1] as u32 * 55 / 100 + 10) << 8 | (p[2] as u32 * 55 / 100 + 12)).collect(),
        None => vec![0xff17_171a; (w * h) as usize],
    };
    let mut fonts = Fonts::new();
    let theme = Theme::new();
    let config = Config::leer();
    let activos: Vec<_> = TODOS.iter().filter(|i| config.activo(i.id)).collect();
    {
        let mut c = Canvas { w, h, buf: &mut base, fonts: &mut fonts, px: 12.0, cw: 7, ch: 16 };
        for i in &activos {
            let (x, y) = config.sitio(i.id);
            for &(cx, cy, sw, sh, k) in sombras(i, &config) {
                c.sombra((x + cx) as f32, (y + cy) as f32, sw as f32, sh as f32, k);
            }
        }
    }
    let mut piezas: Vec<_> = activos.iter().map(|i| (*i, w::crear(i.id, config.sitio(i.id), &config), { let m = medida(i, &config); vec![0u32; (m.0 * m.1) as usize] }, Duration::ZERO, 0u32)).collect();
    // unos segundos de vida para que carguen música, medidas y animaciones
    let inicio = Instant::now();
    let mut last = Instant::now();
    let limpio = base;
    let mut hechos = 0;
    if cuadros > 0 {
        if let Err(e) = std::fs::create_dir_all(salida) {
            return eprintln!("no se pudo crear la carpeta: {e}");
        }
    }
    loop {
        let dt = last.elapsed().as_secs_f32();
        last = Instant::now();
        for (i, widget, buf, gasto, n) in &mut piezas {
            buf.fill(0);
            let (px, cw, ch) = metrica(i.id, i.pt, config.escala(i.id));
            let (ww, wh) = medida(i, &config);
            let mut c = Canvas { w: ww, h: wh, buf, fonts: &mut fonts, px, cw, ch };
            let t = Instant::now();
            let pal = config.paleta(i.id, theme.get());
            if config.tarjeta(i.id) {
                c.tarjeta(pal.acc(0, 1.0));
            }
            crate::arte::fondo(&mut c, &config, i.id, pal);
            widget.draw(&mut c, &Ctx { pal, mx: -999.0, my: -999.0, k: 0.0, dt, pressed: false });
            crate::panel::adornos(&mut c, &config, i.id, pal);
            *gasto += t.elapsed();
            *n += 1;
        }
        if inicio.elapsed() < Duration::from_secs(9) {
            std::thread::sleep(Duration::from_millis(40));
            continue;
        }
        let mut lienzo = limpio.clone();
        for (i, widget, buf, gasto, n) in &mut piezas {
            let (x, y) = widget.lugar().map(|l| l.0).unwrap_or(config.sitio(i.id));
            if cuadros == 0 {
                println!("{:<8} {:.2} ms por cuadro", i.id, gasto.as_secs_f64() * 1000.0 / (*n).max(1) as f64);
            }
            let (ww, wh) = medida(i, &config);
            for j in 0..wh {
                for k in 0..ww {
                    let (dx, dy) = (x + k, y + j);
                    if dx < 0 || dy < 0 || dx >= w || dy >= h {
                        continue;
                    }
                    let s = buf[(j * ww + k) as usize];
                    let a = 255 - (s >> 24);
                    let d = &mut lienzo[(dy * w + dx) as usize];
                    let c = |sh: u32| (((s >> sh) & 255) + ((*d >> sh) & 255) * a / 255).min(255) << sh;
                    *d = 0xff00_0000 | c(16) | c(8) | c(0);
                }
            }
        }
        let mut im = image::RgbImage::new(w as u32, h as u32);
        for (p, v) in im.pixels_mut().zip(&lienzo) {
            p.0 = [(v >> 16) as u8, (v >> 8) as u8, *v as u8];
        }
        let destino = if cuadros > 0 { format!("{salida}/{hechos:04}.png") } else { salida.to_string() };
        if let Err(e) = im.save(destino) {
            return eprintln!("no se pudo guardar: {e}");
        }
        hechos += 1;
        if hechos >= cuadros {
            break;
        }
        std::thread::sleep(Duration::from_millis(60));
    }
}
