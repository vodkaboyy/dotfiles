//! Rejilla con todas las aplicaciones (Win+Shift+Espacio): escribir para buscar, clic o Enter para abrir.
use crate::{draw::{Canvas, Rgb}, theme::Pal};
use smithay_client_toolkit::seat::keyboard::Keysym;
use std::{collections::HashMap, path::{Path, PathBuf}};

const COLS: usize = 7;
const FILAS: usize = 5;
const TW: f32 = 196.0;
const TH: f32 = 134.0;
const ICONO: i32 = 56;

struct App {
    nombre: String,
    icono: String,
    ruta: PathBuf,
    /// orden a ejecutar si es un programa de terminal
    terminal: Option<String>,
}

pub struct Apps {
    todas: Vec<App>,
    busca: String,
    sel: usize,
    fila: usize,
    pub mouse: (f32, f32),
    antes: (f32, f32),
    zonas: Vec<(f32, f32, usize)>,
    iconos: HashMap<String, Option<Vec<u32>>>,
}

fn leer(ruta: &Path) -> Option<App> {
    let t = std::fs::read_to_string(ruta).ok()?;
    let mut v: HashMap<&str, &str> = HashMap::new();
    for l in t.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('[')) {
        if let Some((k, x)) = l.split_once('=') {
            v.insert(k.trim(), x.trim());
        }
    }
    let si = |k: &str| v.get(k).is_some_and(|x| *x == "true");
    let en = |k: &str| v.get(k).is_some_and(|x| x.split(';').any(|d| d.eq_ignore_ascii_case("niri")));
    if v.get("Type") != Some(&"Application") || si("NoDisplay") || si("Hidden") || v.contains_key("OnlyShowIn") && !en("OnlyShowIn") || en("NotShowIn") {
        return None;
    }
    let nombre = v.get("Name[es]").or_else(|| v.get("Name"))?.to_string();
    let terminal = si("Terminal").then(|| v.get("Exec").map(|e| e.split_whitespace().filter(|p| !p.starts_with('%')).collect::<Vec<_>>().join(" "))).flatten();
    Some(App { nombre, icono: v.get("Icon").map(|s| s.to_string()).unwrap_or_default(), ruta: ruta.to_path_buf(), terminal })
}

fn buscar_icono(n: &str) -> Option<PathBuf> {
    if n.starts_with('/') {
        return Some(PathBuf::from(n));
    }
    let casa = crate::home(".local/share/icons/hicolor");
    for base in [casa, "/usr/share/icons/hicolor".into(), "/var/lib/flatpak/exports/share/icons/hicolor".into()] {
        for t in ["scalable", "256x256", "128x128", "96x96", "64x64", "48x48", "32x32"] {
            for ext in ["svg", "png"] {
                let p = base.join(t).join("apps").join(format!("{n}.{ext}"));
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    for d in ["/usr/share/pixmaps", "/usr/share/icons/breeze-dark/apps/48", "/usr/share/icons/breeze/apps/48", "/usr/share/icons/breeze-dark/preferences/32", "/usr/share/icons/breeze-dark/devices/64", "/usr/share/icons/Adwaita/scalable/devices"] {
        for ext in ["svg", "png"] {
            let p = Path::new(d).join(format!("{n}.{ext}"));
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

/// icono de ICONO×ICONO en píxeles premultiplicados
fn cargar(n: &str) -> Option<Vec<u32>> {
    let p = buscar_icono(n)?;
    let s = ICONO as u32;
    let rgba: Vec<[u8; 4]> = if p.extension().is_some_and(|e| e == "svg") {
        use resvg::{tiny_skia, usvg};
        let arbol = usvg::Tree::from_data(&std::fs::read(p).ok()?, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
        let mut pm = tiny_skia::Pixmap::new(s, s)?;
        let k = s as f32 / arbol.size().width().max(arbol.size().height());
        resvg::render(&arbol, tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
        // ya viene premultiplicado
        return Some(pm.data().chunks_exact(4).map(|c| u32::from_be_bytes([c[3], c[0], c[1], c[2]])).collect());
    } else {
        let im = image::open(p).ok()?.resize_exact(s, s, image::imageops::FilterType::Triangle).to_rgba8();
        im.pixels().map(|p| p.0).collect()
    };
    Some(rgba.iter().map(|c| { let a = c[3] as u32; let m = |x: u8| x as u32 * a / 255; a << 24 | m(c[0]) << 16 | m(c[1]) << 8 | m(c[2]) }).collect())
}

impl Apps {
    pub fn new() -> Self {
        let mut vistas: HashMap<String, Option<App>> = HashMap::new();
        for d in [crate::home(".local/share/applications"), crate::home(".local/share/flatpak/exports/share/applications"), "/usr/local/share/applications".into(), "/usr/share/applications".into(), "/var/lib/flatpak/exports/share/applications".into()] {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.ends_with(".desktop") {
                    // gana la primera: la del usuario tapa a la del sistema
                    vistas.entry(n).or_insert_with(|| leer(&e.path()));
                }
            }
        }
        let mut todas: Vec<App> = vistas.into_values().flatten().collect();
        todas.sort_by_key(|a| a.nombre.to_lowercase());
        Apps { todas, busca: String::new(), sel: 0, fila: 0, mouse: (-1.0, -1.0), antes: (-1.0, -1.0), zonas: vec![], iconos: HashMap::new() }
    }

    fn filtradas(&self) -> Vec<usize> {
        let q = self.busca.to_lowercase();
        (0..self.todas.len()).filter(|&i| self.todas[i].nombre.to_lowercase().contains(&q)).collect()
    }

    fn abrir(&self, i: usize) {
        let a = &self.todas[i];
        // las abre niri, para que no cuelguen del servicio de los widgets
        let mut args = vec!["msg", "action", "spawn", "--"];
        let ruta = a.ruta.to_string_lossy();
        match &a.terminal {
            Some(e) => args.extend(["foot", "-e", "sh", "-c", e.as_str()]),
            None => args.extend(["gio", "launch", &ruta]),
        }
        crate::lanzar("niri", &args);
    }

    pub fn rodar(&mut self, abajo: bool) {
        let filas = self.filtradas().len().div_ceil(COLS);
        self.fila = if abajo { (self.fila + 1).min(filas.saturating_sub(FILAS)) } else { self.fila.saturating_sub(1) };
    }

    /// devuelve true si hay que cerrar la rejilla
    pub fn clic(&mut self, x: f32, y: f32) -> bool {
        if let Some(z) = self.zonas.iter().find(|z| x >= z.0 && x < z.0 + TW - 12.0 && y >= z.1 && y < z.1 + TH - 12.0) {
            self.abrir(z.2);
        }
        // un clic fuera de los iconos también cierra
        true
    }

    pub fn tecla(&mut self, k: Keysym, texto: Option<&str>) -> bool {
        let f = self.filtradas();
        let n = f.len();
        match k {
            Keysym::Escape if self.busca.is_empty() => return true,
            Keysym::Escape => self.busca.clear(),
            Keysym::Return | Keysym::KP_Enter => {
                if let Some(&i) = f.get(self.sel) {
                    self.abrir(i);
                    return true;
                }
                return false;
            }
            Keysym::Right | Keysym::Tab => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Keysym::Left => self.sel = self.sel.saturating_sub(1),
            Keysym::Down => self.sel = (self.sel + COLS).min(n.saturating_sub(1)),
            Keysym::Up => self.sel = self.sel.saturating_sub(COLS),
            Keysym::BackSpace => {
                self.busca.pop();
                self.sel = 0;
            }
            _ => {
                let Some(t) = texto.filter(|t| t.chars().all(|c| !c.is_control())) else { return false };
                self.busca.push_str(t);
                self.sel = 0;
            }
        }
        let fila = self.sel / COLS;
        self.fila = self.fila.clamp(fila.saturating_sub(FILAS - 1), fila);
        false
    }

    pub fn dibujar(&mut self, c: &mut Canvas, pal: Pal) {
        const GRIS: Rgb = [0x17, 0x17, 0x1a];
        let ac = pal.acc(0, 1.0);
        let (w, h) = (c.w as f32, c.h as f32);
        c.rect(0, 0, c.w, c.h, [9, 9, 11], 215);
        let (pw, ph) = (TW * COLS as f32 + 60.0, TH * FILAS as f32 + 160.0);
        let (px, py) = ((w - pw) / 2.0, (h - ph) / 2.0);
        c.redondo(px, py, pw, ph, 22.0, ac, 90);
        c.redondo(px + 1.5, py + 1.5, pw - 3.0, ph - 3.0, 20.5, GRIS, 255);
        c.letra(px + 36.0, py + 30.0, "▄▀█ █▀█ █▀█ █▀", 17.0, ac, false);
        c.letra(px + 36.0, py + 48.0, "█▀█ █▀▀ █▀▀ ▄█", 17.0, ac, false);
        let bx = px + 230.0;
        c.redondo(bx, py + 30.0, pw - 266.0, 42.0, 12.0, [255; 3], 22);
        let aviso = if self.busca.is_empty() { "escribe para buscar" } else { "" };
        let tw = c.letra(bx + 18.0, py + 41.0, &format!("❯ {}", self.busca), 17.0, [235; 3], false);
        c.redondo(bx + 22.0 + tw, py + 40.0, 2.0, 21.0, 0.0, ac, 255);
        c.letra(bx + 32.0 + tw, py + 41.0, aviso, 17.0, [110; 3], false);

        let f = self.filtradas();
        self.sel = self.sel.min(f.len().saturating_sub(1));
        self.zonas.clear();
        let movido = self.mouse != self.antes;
        self.antes = self.mouse;
        for (n, &i) in f.iter().enumerate().skip(self.fila * COLS).take(COLS * FILAS) {
            let m = n - self.fila * COLS;
            let (x, y) = (px + 36.0 + (m % COLS) as f32 * TW, py + 100.0 + (m / COLS) as f32 * TH);
            if movido && self.mouse.0 >= x && self.mouse.0 < x + TW - 12.0 && self.mouse.1 >= y && self.mouse.1 < y + TH - 12.0 {
                self.sel = n;
            }
            let sel = n == self.sel;
            c.redondo(x, y, TW - 12.0, TH - 12.0, 14.0, if sel { ac } else { [255; 3] }, if sel { 60 } else { 10 });
            let a = &self.todas[i];
            let icono = self.iconos.entry(a.icono.clone()).or_insert_with(|| cargar(&a.icono));
            let cx = x + (TW - 12.0) / 2.0;
            match icono {
                Some(p) => c.pegar(p, ICONO, ICONO, cx - ICONO as f32 / 2.0, y + 14.0, ICONO as f32, ICONO as f32),
                None => {
                    c.redondo(cx - 28.0, y + 14.0, 56.0, 56.0, 16.0, ac, 255);
                    let l: String = a.nombre.chars().take(1).collect::<String>().to_uppercase();
                    c.centrado(cx, y + 28.0, &l, 26.0, GRIS, true);
                }
            }
            let mut nombre: String = a.nombre.chars().take(21).collect();
            if nombre.len() < a.nombre.len() {
                nombre.push('…');
            }
            c.centrado(cx, y + 88.0, &nombre, 13.0, if sel { [255; 3] } else { [200; 3] }, sel);
            self.zonas.push((x, y, i));
        }
        let pie = if f.is_empty() { "no hay ninguna con ese nombre".to_string() } else { format!("{} apps   ·   Enter abre · rueda para ver más · Esc cierra", f.len()) };
        c.centrado(w / 2.0, py + ph - 32.0, &pie, 12.5, [130; 3], false);
    }
}
