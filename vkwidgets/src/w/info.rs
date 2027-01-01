use super::{Ctx, Widget};
use crate::{draw::{Canvas, mezcla}, util};

/// mascotas: '@' son los ojos
fn mascota(n: &str) -> [&'static str; 7] {
    match n {
        "perro" => ["    __      __", " __|  \\____/  |__", "|  |  @    @  |  |", "|__|    __    |__|", "   |   (__)   |", "   |    UU    |", "    \\________/"],
        "conejo" => ["     (\\   /)", "     ( \\_/ )", "     / @ @ \\", "    ( =\\Y/= )", "     )`-^-'(", "    (  \" \"  )", "     `\"\"-\"\"`"],
        "búho" => ["      ,___,", "     (@ , @)", "    /)  V  (\\", "   // (___) \\\\", "   \\\\       //", "     --\"-\"--", "  =====\"=\"====="],
        "pingüino" => ["       .--.", "      |@_@ |", "      |:_/ |", "     //   \\ \\", "    (|     | )", "   /'\\_   _/`\\", "   \\___)=(___/"],
        "zorro" => ["  /\\           /\\", " /  \\.-\"\"\"-./  \\", " \\    @    @    /", "  \\     __     /", "   '.   \\/   .'", "     '-.__.-'", "        ~~"],
        "fantasma" => ["      .-----.", "    .'       '.", "    |  @   @  |", "    |    o    |", "    |         |", "    |         |", "    '^^^'^'^^^'"],
        _ => ["  /\\           /\\", " /  \\_________/  \\", "|                 |", "|    @       @    |", "| ==     ^     == |", " \\      '-'      /", "  '-._________.-'"],
    }
}

/// dibuja una forma hecha de letras, latiendo; crece bajo el ratón
fn forma(c: &mut Canvas, cx: &Ctx, cual: &str, x0: i32, y0: i32, ancho: i32, alto: i32, t: f32) {
    let late = 1.0 + (t * 3.0).sin() * 0.05 + cx.k * 0.08;
    for y in 0..alto {
        for x in 0..ancho {
            let u = (x as f32 - (ancho - 1) as f32 / 2.0) / (ancho as f32 / 2.0) / late;
            let v = (y as f32 - (alto - 1) as f32 / 2.0) / (alto as f32 / 2.0) / late;
            let d = match cual {
                "corazón" => {
                    let (a, b) = (u * 1.25, -v * 1.25 + 0.15);
                    (a * a + b * b - 0.8).powi(3) - a * a * b * b * b
                }
                "estrella" => {
                    let r = u.hypot(v);
                    let ang = u.atan2(-v) + t * 0.4;
                    r - (0.55 + 0.42 * ((ang * 5.0).cos().max(-0.2)))
                }
                "rombo" => u.abs() + v.abs() - 0.95,
                "anillo" => (u.hypot(v) - 0.7).abs() - 0.22,
                _ => {
                    let r = u.hypot(v);
                    if r > 0.98 { 1.0 } else { -((r * 11.0 - v.atan2(u) - t * 3.0).sin() - 0.1) }
                }
            };
            if d > 0.0 {
                continue;
            }
            let brilla = ((x + y) as f32 * 0.35 - t * 3.0).sin() * 0.5 + 0.5;
            c.cell(x0 + x, y0 + y, ['*', '%', '#', '@'][(brilla * 3.9) as usize], cx.pal.acc(0, 0.8 + brilla * 0.6), true);
        }
    }
}

/// las imágenes de la terminal (y las que deje en ~/Imágenes/mascotas)
fn foto(cual: &str, turno: usize) -> Option<image::RgbaImage> {
    let archivo = match cual {
        "astronauta" => "astronauta",
        "gato ninja" => "gato",
        "luna roja" => "luna",
        "manos" => "manos",
        _ => {
            let mut v: Vec<_> = std::fs::read_dir(crate::home("Imágenes/mascotas")).into_iter().flatten().flatten().map(|e| e.path()).collect();
            v.sort();
            return image::open(v.get(turno % v.len().max(1))?).ok().map(|i| i.thumbnail(520, 520).to_rgba8());
        }
    };
    image::open(crate::home(".config/fastfetch/logos").join(format!("{archivo}.png"))).ok().map(|i| i.to_rgba8())
}

pub struct Ficha {
    n: u32,
    os: String,
    kernel: String,
    cpu: String,
    paquetes: usize,
    dibujo: String,
    cual_foto: String,
    cual_forma: String,
    datos: bool,
    turno: usize,
    imagen: Option<image::RgbaImage>,
    /// la imagen ya reducida al hueco: (ancho, alto, píxeles)
    lista: Option<(i32, i32, Vec<u32>)>,
    t: f32,
}

impl Ficha {
    pub fn new(dibujo: String, cual_foto: String, cual_forma: String, datos: bool) -> Self {
        let campo = |s: &str, k: &str, sep: char| s.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_once(sep)).map(|(_, v)| v.trim().trim_matches('"').to_string()).unwrap_or_default();
        let cpu = campo(&util::rd("/proc/cpuinfo"), "model name", ':').replace("AMD ", "");
        let cpu = cpu.split(" with").next().unwrap_or("").replace(" 6-Core Processor", "");
        Ficha {
            imagen: if dibujo == "foto" { foto(&cual_foto, 0) } else { None },
            dibujo,
            cual_foto,
            cual_forma,
            datos,
            turno: 0,
            lista: None,
            t: 0.0,
            n: 0,
            os: campo(&util::rd("/etc/os-release"), "PRETTY_NAME", '='),
            kernel: util::rd("/proc/sys/kernel/osrelease").trim().to_string(),
            cpu,
            paquetes: std::fs::read_dir("/var/lib/pacman/local").map(|d| d.count().saturating_sub(1)).unwrap_or(0),
        }
    }
}

impl Widget for Ficha {
    /// clic sobre la mascota: siguiente imagen de la carpeta propia
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        if self.dibujo == "foto" && self.cual_foto == "mis fotos" {
            self.turno += 1;
            self.imagen = foto(&self.cual_foto, self.turno);
            self.lista = None;
        }
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let p = cx.pal;
        let (mx, my, k) = (cx.mx / c.cw as f32, cx.my / c.ch as f32, cx.k);
        let n = self.n;
        self.n = self.n.wrapping_add(1);
        // el hueco de la mascota: a la izquierda, o toda la caja si va sola
        let cols = if self.datos { 21 } else { c.cols() };
        let mimo = k > 0.3 && mx >= 0.0 && mx <= cols as f32 && my >= 1.0;
        self.t += cx.dt;
        match self.dibujo.as_str() {
            "foto" => {
                let (aw, ah) = if self.datos { (150, c.h - 24) } else { (c.w - 16, c.h - 16) };
                if self.lista.as_ref().is_none_or(|l| l.0 != aw || l.1 != ah) {
                    if let Some(im) = &self.imagen {
                        let s = image::imageops::thumbnail(im, ((aw.min(ah) as u32) * im.width() / im.width().max(im.height())).max(1), ((aw.min(ah) as u32) * im.height() / im.width().max(im.height())).max(1));
                        let (sw, sh) = (s.width() as i32, s.height() as i32);
                        let mut v = vec![0u32; (aw * ah) as usize];
                        for (x, y, p) in s.enumerate_pixels() {
                            let a = p[3] as u32;
                            let m = |i: usize| p[i] as u32 * a / 255;
                            let (dx, dy) = (x as i32 + (aw - sw) / 2, y as i32 + (ah - sh) / 2);
                            v[(dy * aw + dx) as usize] = a << 24 | m(0) << 16 | m(1) << 8 | m(2);
                        }
                        self.lista = Some((aw, ah, v));
                    }
                }
                match &self.lista {
                    // flota un poco, más si la acaricias
                    Some((w, h, v)) => {
                        let sube = (self.t * if mimo { 5.0 } else { 1.4 }).sin() * if mimo { 5.0 } else { 2.5 };
                        let (x, y) = if self.datos { (0.0, 14.0) } else { (8.0, 8.0) };
                        c.pegar(v, *w, *h, x, y + sube, *w as f32, *h as f32);
                    }
                    None => c.text(0, 5, "pon imágenes en", p.tint(150), false),
                }
                if self.imagen.is_none() {
                    c.text(0, 6, "Imágenes/mascotas", p.acc(0, 1.0), false);
                }
            }
            "formas" => {
                let (ancho, alto) = if self.datos { (20, 10) } else { (c.cols() - 2, c.rows() - 2) };
                forma(c, cx, &self.cual_forma, 1, if self.datos { 1 } else { 1 }, ancho, alto, self.t);
            }
            nombre => {
                let dibujo = mascota(nombre);
                let ojo = if mimo { "^" } else if k < 0.3 && n % 40 == 39 { "-" } else if k < 0.3 { "o" } else if mx < 6.0 { "◐" } else if mx > 14.0 { "◑" } else { "●" };
                let (ox, oy) = if self.datos { (0, 2) } else { ((c.cols() - 19) / 2, (c.rows() - 7) / 2) };
                for (i, fila) in dibujo.iter().enumerate() {
                    let q = if mx < 21.0 { k * (-((my - oy as f32 - i as f32) / 2.5).powi(2)).exp() } else { 0.0 };
                    c.text(ox, oy + i as i32, &fila.replace('@', ojo), mezcla(p.tint(230 - i as i32 * 12), p.acc(0, 1.1), q), false);
                }
            }
        }
        if mimo {
            for (j, col) in [4, 9, 14].iter().enumerate() {
                if (n / 4 + j as u32) % 3 == 0 {
                    c.cell(*col, 1, '♥', p.acc(0, 1.0), false);
                }
            }
        }
        let animado = self.dibujo == "foto" || self.dibujo == "formas";
        if !self.datos {
            return if k > 0.0 { 0.05 } else if animado { 0.1 } else { 1.0 };
        }
        let activo = util::rd("/proc/uptime").split('.').next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        let (ram, disco) = util::ram_disco();
        let señalada = |i: i32| k > 0.3 && mx >= 21.0 && i > 1 && (my - 1.4).round() as i32 == i;
        let usuario = std::env::var("USER").unwrap_or_default();
        let host = util::rd("/proc/sys/kernel/hostname");
        c.text(22, 1, &usuario, p.acc(0, 1.0), false);
        let x = 22 + usuario.chars().count() as i32;
        c.text(x, 1, " @ ", p.tint(110), false);
        c.text(x + 3, 1, host.trim(), p.tint(225), false);
        c.text(22, 2, &"─".repeat(28), p.tint(70), false);
        let filas = [("sistema", self.os.clone()), ("kernel", self.kernel.clone()), ("cpu", self.cpu.clone()), ("paquetes", self.paquetes.to_string()), ("activo", format!("{}h {:02}m", activo / 3600, activo % 3600 / 60))];
        let ancho = (c.cols() - 34).max(8) as usize;
        for (q, (k_, v)) in filas.iter().enumerate() {
            let y = 3 + q as i32;
            let sel = señalada(y - 1);
            if sel {
                c.cell(20, y, '▸', p.acc(0, 1.0), true);
            }
            c.text(22, y, k_, p.acc(q, 1.0), sel);
            c.text(32, y, &v.chars().take(ancho).collect::<String>(), p.tint(215), sel);
        }
        for (j, (nombre, v)) in [("ram", ram), ("disco", disco)].iter().enumerate() {
            let y = 8 + j as i32;
            c.text(22, y, nombre, p.acc(j + 1, 1.0), false);
            let lleno = (v * 14.0).round() as usize;
            c.text(32, y, &"■".repeat(lleno), p.acc(j + 1, 1.0), false);
            c.text(32 + lleno as i32, y, &"■".repeat(14 - lleno.min(14)), p.tint(65), false);
            c.text(46, y, &format!(" {:3.0}%", v * 100.0), p.tint(160), false);
        }
        if k > 0.0 { 0.07 } else if animado { 0.1 } else { 1.0 }
    }
}
