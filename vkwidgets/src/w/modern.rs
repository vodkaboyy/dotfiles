//! Widgets de tarjeta: calendario, clima, reloj de agujas, sistema, notas, temporizador y reproductor.
use super::{Ctx, Widget};
use crate::{draw::{Canvas, Rgb, mezcla}, musica, util};
use std::{sync::{Arc, Mutex}, time::Instant};

const BLANCO: Rgb = [238, 238, 240];
const GRIS: Rgb = [140, 140, 148];
const HUECO: Rgb = [52, 52, 58];

pub fn local() -> libc::tm {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        tm
    }
}
const MES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];

/// escala de la tarjeta respecto a su tamaño de fábrica
fn z(c: &Canvas, ancho: f32) -> f32 {
    c.w as f32 / ancho
}

#[derive(Default)]
pub struct Calendario {
    salto: i32,
}
impl Widget for Calendario {
    fn click(&mut self, x: f32, y: f32, w: f32, derecho: bool) {
        // flechas arriba: mes anterior / siguiente; clic derecho: volver a hoy
        if derecho {
            self.salto = 0;
        } else if y < w * 0.2 {
            self.salto += if x < w / 2.0 { -1 } else { 1 };
        }
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = z(c, 320.0);
        let t = local();
        let total = (t.tm_year + 1900) * 12 + t.tm_mon + self.salto;
        let (anio, mes) = (total.div_euclid(12), total.rem_euclid(12) as usize);
        let bis = anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0);
        let dias = [31, if bis { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][mes];
        // día de la semana del 1 (lunes = 0), fórmula de Sakamoto
        let y = if mes < 2 { anio - 1 } else { anio };
        let primero = ((y + y / 4 - y / 100 + y / 400 + [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][mes] + 1) % 7 + 6) % 7;
        let ac = cx.pal.acc(0, 1.0);
        c.centrado(160.0 * s, 16.0 * s, &format!("{} {anio}", MES[mes]), 19.0 * s, BLANCO, true);
        c.letra(22.0 * s, 16.0 * s, "‹", 20.0 * s, ac, true);
        c.letra(288.0 * s, 16.0 * s, "›", 20.0 * s, ac, true);
        for (i, d) in ["L", "M", "M", "J", "V", "S", "D"].iter().enumerate() {
            c.centrado((34.0 + i as f32 * 42.0) * s, 54.0 * s, d, 13.0 * s, GRIS, true);
        }
        for d in 1..=dias {
            let p = primero + d - 1;
            let (x, y) = ((34.0 + (p % 7) as f32 * 42.0) * s, (82.0 + (p / 7) as f32 * 34.0) * s);
            let hoy = self.salto == 0 && d == t.tm_mday;
            if hoy {
                c.redondo(x - 16.0 * s, y - 6.0 * s, 32.0 * s, 28.0 * s, 9.0 * s, ac, 255);
            }
            c.centrado(x, y, &d.to_string(), 14.0 * s, if hoy { [0x17, 0x17, 0x1a] } else if p % 7 > 4 { GRIS } else { BLANCO }, hoy);
        }
        if cx.k > 0.0 { 0.2 } else { 5.0 }
    }
}

pub struct RelojAgujas;
impl Widget for RelojAgujas {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = c.w.min(c.h) as f32 / 260.0;
        let t = local();
        let m = (c.w as f32 / 2.0, c.h as f32 / 2.0);
        let punta = |frac: f32, r: f32| {
            let a = frac * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            (m.0 + a.cos() * r * s, m.1 + a.sin() * r * s)
        };
        for i in 0..60 {
            let f = i as f32 / 60.0;
            let (r0, g, col) = if i % 5 == 0 { (94.0, 3.0, BLANCO) } else { (102.0, 1.5, HUECO) };
            c.linea(punta(f, r0), punta(f, 108.0), g * s, col);
        }
        let h = (t.tm_hour % 12) as f32 + t.tm_min as f32 / 60.0;
        c.linea(m, punta(h / 12.0, 56.0), 7.0 * s, BLANCO);
        c.linea(m, punta((t.tm_min as f32 + t.tm_sec as f32 / 60.0) / 60.0, 82.0), 5.0 * s, BLANCO);
        let ac = cx.pal.acc(0, 1.0);
        c.linea(punta(t.tm_sec as f32 / 60.0 + 0.5, 18.0), punta(t.tm_sec as f32 / 60.0, 92.0), 2.0 * s, ac);
        c.redondo(m.0 - 7.0 * s, m.1 - 7.0 * s, 14.0 * s, 14.0 * s, 7.0 * s, ac, 255);
        1.0
    }
}

#[derive(Default)]
pub struct Sistema {
    cpu0: (u64, u64),
    v: [f32; 3],
    temp: Option<String>,
    espera: f32,
}
impl Widget for Sistema {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        crate::lanzar(&crate::home(".local/bin/btop-grande").display().to_string(), &[]);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = z(c, 340.0);
        self.espera -= cx.dt;
        if self.espera <= 0.0 {
            self.espera = 2.0;
            let st = util::rd("/proc/stat");
            let n: Vec<u64> = st.lines().next().unwrap_or("").split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
            let a = (n.iter().sum::<u64>(), n.get(3).unwrap_or(&0) + n.get(4).unwrap_or(&0));
            self.v[0] = 1.0 - a.1.saturating_sub(self.cpu0.1) as f32 / a.0.saturating_sub(self.cpu0.0).max(1) as f32;
            self.cpu0 = a;
            (self.v[1], self.v[2]) = util::ram_disco();
            let temp = self.temp.get_or_insert_with(|| {
                std::fs::read_dir("/sys/class/hwmon").into_iter().flatten().flatten().map(|e| e.path().display().to_string()).find(|d| ["k10temp", "coretemp"].contains(&util::rd(&format!("{d}/name")).trim())).map(|d| format!("{d}/temp1_input")).unwrap_or_default()
            });
            let _ = temp;
        }
        let ac = cx.pal.acc(0, 1.0);
        c.letra(22.0 * s, 18.0 * s, "sistema", 18.0 * s, BLANCO, true);
        let grados = util::rd(self.temp.as_deref().unwrap_or("")).trim().parse::<i32>().unwrap_or(0) / 1000;
        c.letra(270.0 * s, 20.0 * s, &format!("{grados}°C"), 15.0 * s, GRIS, false);
        for (i, (n, v)) in ["procesador", "memoria", "disco"].iter().zip(self.v).enumerate() {
            let y = (56.0 + i as f32 * 40.0) * s;
            c.letra(22.0 * s, y, n, 13.0 * s, GRIS, false);
            c.letra(276.0 * s, y, &format!("{:3.0}%", v * 100.0), 13.0 * s, BLANCO, true);
            c.redondo(22.0 * s, y + 21.0 * s, 296.0 * s, 8.0 * s, 4.0 * s, HUECO, 255);
            c.redondo(22.0 * s, y + 21.0 * s, (296.0 * v.clamp(0.02, 1.0)) * s, 8.0 * s, 4.0 * s, ac, 255);
        }
        2.0
    }
}

pub struct Notas;
fn notas() -> std::path::PathBuf {
    let p = crate::home(".config/vkwidgets/notas.txt");
    if !p.exists() {
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        let _ = std::fs::write(&p, "Haz clic para escribir\ntus notas.\n\n- una tarea por línea\n");
    }
    p
}
impl Widget for Notas {
    fn click(&mut self, _: f32, _: f32, _: f32, _: bool) {
        crate::lanzar("gnome-text-editor", &[&notas().display().to_string()]);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = z(c, 320.0);
        c.letra(22.0 * s, 18.0 * s, "notas", 18.0 * s, cx.pal.acc(0, 1.0), true);
        let texto = util::rd(&notas().display().to_string());
        let mut y = 54.0 * s;
        'fuera: for l in texto.lines() {
            let mut v: Vec<char> = l.chars().collect();
            loop {
                if y > c.h as f32 - 30.0 * s {
                    break 'fuera;
                }
                let resto = v.split_off(v.len().min(32));
                c.letra(22.0 * s, y, &v.iter().collect::<String>(), 14.0 * s, BLANCO, false);
                y += 22.0 * s;
                if resto.is_empty() {
                    break;
                }
                v = resto;
            }
        }
        2.0
    }
}

pub struct Temporizador {
    dura: f32,
    queda: f32,
    corre: Option<Instant>,
}
impl Temporizador {
    pub fn new(minutos: f32) -> Self {
        Temporizador { dura: minutos * 60.0, queda: minutos * 60.0, corre: None }
    }
    fn resta(&self) -> f32 {
        (self.queda - self.corre.map(|t| t.elapsed().as_secs_f32()).unwrap_or(0.0)).max(0.0)
    }
}
impl Widget for Temporizador {
    fn click(&mut self, x: f32, y: f32, w: f32, derecho: bool) {
        if derecho {
            self.corre = None;
            self.queda = self.dura;
        } else if y > w * 0.76 {
            // botones − y +: 5 minutos menos o más
            let d = if x < w * 0.33 { -300.0 } else if x > w * 0.66 { 300.0 } else { 0.0 };
            if d != 0.0 {
                self.dura = (self.dura + d).clamp(300.0, 5400.0);
                self.queda = self.dura;
                self.corre = None;
            }
        } else if self.corre.is_some() {
            self.queda = self.resta();
            self.corre = None;
        } else {
            if self.queda <= 0.0 {
                self.queda = self.dura;
            }
            self.corre = Some(Instant::now());
        }
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = z(c, 260.0);
        let r = self.resta();
        if self.corre.is_some() && r <= 0.0 {
            self.corre = None;
            self.queda = 0.0;
            crate::lanzar("notify-send", &["Temporizador", "¡Se acabó el tiempo!"]);
        }
        let ac = cx.pal.acc(0, 1.0);
        let (mx, my) = (130.0 * s, 116.0 * s);
        for i in 0..120 {
            let f = i as f32 / 120.0;
            let a = f * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let p = |k: f32| (mx + a.cos() * k * s, my + a.sin() * k * s);
            c.linea(p(84.0), p(96.0), 3.5 * s, if f < r / self.dura { ac } else { HUECO });
        }
        c.centrado(mx, my - 24.0 * s, &format!("{:02}:{:02}", r as u32 / 60, r as u32 % 60), 34.0 * s, BLANCO, true);
        c.centrado(mx, my + 20.0 * s, if self.corre.is_some() { "pausar" } else if r <= 0.0 { "otra vez" } else { "empezar" }, 13.0 * s, GRIS, false);
        c.centrado(44.0 * s, 222.0 * s, "−5", 17.0 * s, ac, true);
        c.centrado(216.0 * s, 222.0 * s, "+5", 17.0 * s, ac, true);
        if self.corre.is_some() { 0.25 } else { 1.0 }
    }
}

pub struct Reproductor;
impl Widget for Reproductor {
    fn click(&mut self, x: f32, y: f32, w: f32, _: bool) {
        if y < w * 0.2 {
            return;
        }
        let orden = if x < w * 0.38 { "previous" } else if x > w * 0.62 { "next" } else { "play-pause" };
        crate::lanzar("playerctl", &["-p", "spotify,%any", orden]);
    }
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = z(c, 420.0);
        let e = musica::estado();
        let ac = cx.pal.acc(0, 1.0);
        let corta = |t: &str, n: usize| if t.chars().count() > n { format!("{}…", t.chars().take(n - 1).collect::<String>()) } else { t.to_string() };
        let (titulo, artista, play, f) = match &e.track {
            Some(t) => {
                let pos = t.pos + if t.sonando { t.t.elapsed().as_secs_f64() } else { 0.0 };
                (corta(&t.title, 34), corta(&t.artist, 40), t.sonando, (pos / t.len.max(1.0)).clamp(0.0, 1.0) as f32)
            }
            None => ("nada sonando".into(), "abre Spotify".into(), false, 0.0),
        };
        c.letra(22.0 * s, 18.0 * s, &titulo, 18.0 * s, BLANCO, true);
        c.letra(22.0 * s, 46.0 * s, &artista, 14.0 * s, GRIS, false);
        c.redondo(22.0 * s, 78.0 * s, 376.0 * s, 5.0 * s, 2.5 * s, HUECO, 255);
        c.redondo(22.0 * s, 78.0 * s, (376.0 * f).max(5.0) * s, 5.0 * s, 2.5 * s, ac, 255);
        // botones dibujados: anterior, reproducir/pausa, siguiente
        let y = 118.0 * s;
        let flecha = |c: &mut Canvas, x: f32, d: f32, col: Rgb| {
            for i in 0..14 {
                let h = (14 - i) as f32 * s;
                c.linea((x + d * i as f32 * s, y - h * 0.7), (x + d * i as f32 * s, y + h * 0.7), 1.6 * s, col);
            }
        };
        flecha(c, 100.0 * s, -1.0, GRIS);
        flecha(c, 320.0 * s, 1.0, GRIS);
        c.redondo(188.0 * s, y - 22.0 * s, 44.0 * s, 44.0 * s, 22.0 * s, ac, 255);
        let osc = mezcla([0x17, 0x17, 0x1a], ac, 0.05);
        if play {
            c.linea((204.0 * s, y - 8.0 * s), (204.0 * s, y + 8.0 * s), 5.0 * s, osc);
            c.linea((216.0 * s, y - 8.0 * s), (216.0 * s, y + 8.0 * s), 5.0 * s, osc);
        } else {
            flecha(c, 204.0 * s, 1.0, osc);
        }
        if play { 0.5 } else { 1.0 }
    }
}

// ── clima ──
#[derive(Default, Clone)]
struct Tiempo {
    ciudad: String,
    ahora: String,
    cielo: String,
    sensacion: String,
    dias: Vec<(String, String, String)>,
}
pub struct Clima {
    d: Arc<Mutex<Tiempo>>,
    estilo: String,
}
impl Clima {
    /// Pide el tiempo a wttr.in cada 30 minutos. Sin ciudad, el servicio la calcula por la conexión.
    pub fn new(ciudad: String, estilo: String) -> Self {
        let d = Arc::new(Mutex::new(Tiempo::default()));
        let weak = Arc::downgrade(&d);
        std::thread::spawn(move || {
            let mut falta = 0u32;
            while let Some(d) = weak.upgrade() {
                if falta == 0 {
                    let url = format!("https://wttr.in/{}?format=j1&lang=es", ciudad.replace(' ', "+"));
                    let v: Option<serde_json::Value> = std::process::Command::new("curl").args(["-sf", "--max-time", "15", &url]).output().ok().and_then(|o| serde_json::from_slice(&o.stdout).ok());
                    falta = 60;
                    if let Some(v) = v {
                        let t = |x: &serde_json::Value| x.as_str().unwrap_or("").to_string();
                        let a = &v["current_condition"][0];
                        *d.lock().unwrap() = Tiempo {
                            ciudad: if ciudad.is_empty() { t(&v["nearest_area"][0]["areaName"][0]["value"]) } else { ciudad.clone() },
                            ahora: t(&a["temp_C"]),
                            sensacion: t(&a["FeelsLikeC"]),
                            cielo: t(&a["lang_es"][0]["value"]),
                            dias: v["weather"].as_array().map(|w| w.iter().map(|x| (t(&x["date"]), t(&x["mintempC"]), t(&x["maxtempC"]))).collect()).unwrap_or_default(),
                        };
                    } else {
                        falta = 4;
                    }
                }
                drop(d);
                std::thread::sleep(std::time::Duration::from_secs(30));
                falta -= 1;
            }
        });
        Clima { d, estilo }
    }
}
impl Widget for Clima {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let s = z(c, 340.0);
        let t = self.d.lock().unwrap().clone();
        let ac = cx.pal.acc(0, 1.0);
        if t.ahora.is_empty() {
            c.letra(22.0 * s, 22.0 * s, "clima: consultando…", 15.0 * s, GRIS, false);
            return 1.0;
        }
        if self.estilo == "compacto" {
            let s = z(c, 260.0);
            c.letra(18.0 * s, 16.0 * s, &format!("{}°", t.ahora), 40.0 * s, BLANCO, true);
            c.letra(110.0 * s, 20.0 * s, &t.ciudad.chars().take(16).collect::<String>(), 15.0 * s, ac, true);
            c.letra(110.0 * s, 44.0 * s, &t.cielo.chars().take(17).collect::<String>(), 13.0 * s, GRIS, false);
            return 10.0;
        }
        if self.estilo == "dibujo" {
            let s = z(c, 420.0);
            for (i, l) in crate::w::estilos::dibujo_cielo(&t.cielo).iter().enumerate() {
                c.letra(20.0 * s, (30.0 + i as f32 * 26.0) * s, l, 22.0 * s, ac, true);
            }
            c.letra(210.0 * s, 20.0 * s, &t.ciudad.chars().take(18).collect::<String>(), 17.0 * s, ac, true);
            c.letra(210.0 * s, 46.0 * s, &format!("{}°", t.ahora), 56.0 * s, BLANCO, true);
            c.letra(210.0 * s, 118.0 * s, &t.cielo.chars().take(22).collect::<String>(), 14.0 * s, BLANCO, false);
            if let Some((_, min, max)) = t.dias.first() {
                c.letra(210.0 * s, 142.0 * s, &format!("{max}° / {min}° · se siente {}°", t.sensacion), 12.0 * s, GRIS, false);
            }
            return 10.0;
        }
        c.letra(22.0 * s, 18.0 * s, &t.ciudad, 16.0 * s, ac, true);
        c.letra(22.0 * s, 44.0 * s, &format!("{}°", t.ahora), 54.0 * s, BLANCO, true);
        c.letra(150.0 * s, 56.0 * s, &t.cielo.chars().take(20).collect::<String>(), 14.0 * s, BLANCO, false);
        c.letra(150.0 * s, 80.0 * s, &format!("se siente {}°", t.sensacion), 13.0 * s, GRIS, false);
        for (i, (_, min, max)) in t.dias.iter().take(3).enumerate() {
            let x = (64.0 + i as f32 * 106.0) * s;
            c.centrado(x, 126.0 * s, ["hoy", "mañana", "pasado"][i], 13.0 * s, GRIS, false);
            c.centrado(x, 148.0 * s, &format!("{max}° / {min}°"), 14.0 * s, BLANCO, true);
        }
        10.0
    }
}
