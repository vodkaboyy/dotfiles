//! El panel de Win+F3: lista a la izquierda, ajustes del widget elegido a la derecha.
use crate::{config::{COLORES, Config, leer_hex}, draw::{Canvas, Rgb, mezcla}, theme::Pal, w::{self, Info, TODOS}};
use serde_json::{Value, json};

/// dibujo ya hecho de un widget, para enseñarlo dentro del panel
pub struct Vista<'a> {
    pub buf: &'a [u32],
    pub w: i32,
    pub h: i32,
}
pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
pub fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let f = |n: f32| {
        let k = (n + h * 6.0) % 6.0;
        ((v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    [f(5.0), f(3.0), f(1.0)]
}
fn a_hsv(c: Rgb) -> (f32, f32, f32) {
    let [r, g, b] = c.map(|x| x as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h / 6.0, if max == 0.0 { 0.0 } else { d / max }, max)
}

pub const ANCHO: i32 = 1300;
pub const ALTO: i32 = 800;
pub const PLEGADO: i32 = 390;
/// columna de las vistas previas
const VISTA: f32 = 880.0;
/// alto de la franja por la que se arrastra el panel
pub const TITULO: f32 = 52.0;
const GRUPOS: [&str; 4] = ["hora", "música", "equipo", "adorno"];
const GRIS: Rgb = [0x17, 0x17, 0x1a];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Barra {
    Tam,
    Vel,
    Opa,
}
impl Barra {
    pub fn rango(self) -> (f32, f32) {
        match self {
            Barra::Tam => (0.4, 2.5),
            Barra::Vel => (0.25, 3.0),
            Barra::Opa => (0.2, 1.0),
        }
    }
    pub fn clave(self) -> &'static str {
        match self {
            Barra::Tam => "escala",
            Barra::Vel => "velocidad",
            Barra::Opa => "opacidad",
        }
    }
    /// valor para un punto de la barra, redondeado
    pub fn valor(self, x: f32, x0: f32, ancho: f32) -> f32 {
        let (a, b) = self.rango();
        let v = a + ((x - x0) / ancho).clamp(0.0, 1.0) * (b - a);
        (v * 20.0).round() / 20.0
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Accion {
    Pestana(u8),
    Elegir(&'static str),
    Alternar(&'static str),
    /// barra y su posición horizontal: (cuál, inicio, ancho)
    Barra(Barra, f32, f32),
    Color(usize),
    Fondo,
    Arte,
    Rotulo,
    Opcion(&'static str, &'static str),
    /// escribir en un campo: clave del ajuste
    Escribir(&'static str),
    Restablecer,
    Fabrica,
    Cerrar,
    /// dejar solo la barra de arriba, para ver el escritorio
    Plegar,
    /// cuadro de tono vivo/claro: (x, y, ancho, alto)
    Cuadro(f32, f32, f32, f32),
    /// barra del arcoíris: (y, alto)
    Tono(f32, f32),
    Reciente(usize),
    EnTodos,
    /// miniatura de un estilo
    Mini(&'static str),
}

pub struct Panel {
    pub grupo: u8,
    pub elegido: &'static str,
    /// campo de texto abierto: (clave, lo escrito)
    pub campo: Option<(&'static str, String)>,
    pub mouse: (f32, f32),
    pub zonas: Vec<(f32, f32, f32, f32, Accion)>,
    /// color que se está eligiendo (tono, viveza, brillo)
    pub color: (f32, f32, f32),
    pub plegado: bool,
    color_de: Option<[u8; 3]>,
}

impl Default for Panel {
    fn default() -> Self {
        Panel { grupo: 0, elegido: "reloj", campo: None, mouse: (-1.0, -1.0), zonas: vec![], color: (0.72, 0.4, 0.95), color_de: None, plegado: false }
    }
}

pub fn info(id: &str) -> &'static Info {
    TODOS.iter().find(|i| i.id == id).unwrap_or(&TODOS[0])
}

impl Panel {
    pub fn en(&self, x: f32, y: f32) -> Option<Accion> {
        self.zonas.iter().rev().find(|z| x >= z.0 && x < z.0 + z.2 && y >= z.1 && y < z.1 + z.3).map(|z| z.4)
    }

    fn encima(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.mouse.0 >= x && self.mouse.0 < x + w && self.mouse.1 >= y && self.mouse.1 < y + h
    }

    /// botón en forma de píldora; devuelve su ancho
    fn pildora(&mut self, c: &mut Canvas, x: f32, y: f32, texto: &str, sel: bool, ac: Rgb, acc: Accion) -> f32 {
        let w = c.medir(texto, 13.0, sel) + 26.0;
        let sobre = self.encima(x, y, w, 28.0);
        c.redondo(x, y, w, 28.0, 14.0, if sel { ac } else { [255; 3] }, if sel { 255 } else if sobre { 40 } else { 18 });
        c.letra(x + 13.0, y + 7.0, texto, 13.0, if sel { GRIS } else { [210; 3] }, sel);
        self.zonas.push((x, y, w, 28.0, acc));
        w
    }

    fn interruptor(&mut self, c: &mut Canvas, x: f32, y: f32, on: bool, ac: Rgb, acc: Accion) {
        c.redondo(x, y, 38.0, 20.0, 10.0, if on { ac } else { [75; 3] }, 255);
        c.redondo(x + if on { 20.0 } else { 2.0 }, y + 2.0, 16.0, 16.0, 8.0, if on { GRIS } else { [180; 3] }, 255);
        self.zonas.push((x - 6.0, y - 6.0, 50.0, 32.0, acc));
    }

    /// el ajuste que se vería si se hiciera clic donde está el cursor (todavía sin aplicar)
    pub fn tentativa(&self) -> Option<(&'static str, Value, String)> {
        match self.en(self.mouse.0, self.mouse.1)? {
            Accion::Opcion(k, v) => Some((k, json!(v), v.to_string())),
            Accion::Mini(v) => Some(("estilo", json!(v), v.to_string())),
            Accion::Color(n) => Some(("color", json!(COLORES[n].0), format!("color {}", COLORES[n].0))),
            _ => None,
        }
    }

    /// cambia el tono elegido con el ratón en el cuadro o en el arcoíris; devuelve el color
    pub fn apuntar(&mut self, a: Accion, x: f32, y: f32) -> Option<String> {
        match a {
            Accion::Cuadro(x0, y0, w, h) => {
                self.color.1 = ((x - x0) / w).clamp(0.0, 1.0);
                self.color.2 = (1.0 - (y - y0) / h).clamp(0.15, 1.0);
            }
            Accion::Tono(y0, h) => self.color.0 = ((y - y0) / h).clamp(0.0, 0.999),
            _ => return None,
        }
        let rgb = hsv(self.color.0, self.color.1, self.color.2);
        self.color_de = Some(rgb);
        Some(hex(rgb))
    }

    pub fn dibujar(&mut self, c: &mut Canvas, config: &Config, base: Pal, grande: Option<Vista>, minis: &[(&'static str, Vista)], etiqueta: Option<String>) {
        self.zonas.clear();
        let ac = base.acc(0, 1.0);
        c.tarjeta(ac);
        if self.plegado {
            c.redondo(1.5, 1.5, PLEGADO as f32 - 3.0, TITULO + 5.0, 20.5, GRIS, 255);
            c.letra(22.0, 17.0, "widgets", 20.0, ac, true);
            self.pildora(c, 128.0, 16.0, "▾ abrir panel", false, ac, Accion::Plegar);
            self.pildora(c, PLEGADO as f32 - 104.0, 16.0, "✓ listo", true, ac, Accion::Cerrar);
            return;
        }
        // fondo opaco: que no se transparente lo que queda debajo
        c.redondo(1.5, 1.5, ANCHO as f32 - 3.0, ALTO as f32 - 3.0, 20.5, GRIS, 255);
        c.letra(26.0, 18.0, "widgets", 22.0, ac, true);
        c.letra(140.0, 25.0, "en el escritorio: arrastra para mover · tira de la esquina para agrandar", 12.0, [120; 3], false);
        let x = ANCHO as f32 - 104.0;
        self.pildora(c, x - 196.0, 16.0, "▴ ver escritorio", false, ac, Accion::Plegar);
        self.pildora(c, x, 16.0, "✓ listo", true, ac, Accion::Cerrar);

        // pestañas y lista
        let mut x = 22.0;
        for (g, nombre) in GRUPOS.iter().enumerate() {
            x += self.pildora(c, x, 58.0, nombre, g as u8 == self.grupo, ac, Accion::Pestana(g as u8)) + 6.0;
        }
        let grupo = self.grupo;
        for (i, inf) in TODOS.iter().filter(move |i| i.grupo == grupo).enumerate() {
            let y = 96.0 + i as f32 * 40.0;
            let sel = inf.id == self.elegido;
            let sobre = self.encima(18.0, y, 330.0, 36.0);
            c.redondo(18.0, y, 330.0, 36.0, 10.0, if sel { ac } else { [255; 3] }, if sel { 55 } else if sobre { 22 } else { 10 });
            self.zonas.push((18.0, y, 330.0, 36.0, Accion::Elegir(inf.id)));
            let on = config.activo(inf.id);
            let nombre: String = config.nombre(inf.id).chars().take(29).collect();
            c.letra(32.0, y + 10.0, &nombre, 14.0, if on || sel { [240; 3] } else { [140; 3] }, sel);
            self.interruptor(c, 298.0, y + 8.0, on, ac, Accion::Alternar(inf.id));
        }
        self.pildora(c, 22.0, ALTO as f32 - 44.0, "↺ ordenar como de fábrica", false, ac, Accion::Fabrica);
        c.redondo(362.0, 60.0, 1.0, ALTO as f32 - 78.0, 0.0, [255; 3], 30);

        // ajustes del elegido
        let id = self.elegido;
        let (x0, ancho) = (386.0, VISTA - 386.0 - 24.0);
        let pal = config.paleta(id, base);
        let ac = pal.acc(0, 1.0);
        let mut y = 62.0;
        let titulo: String = config.nombre(id).chars().take(34).collect();
        c.letra(x0, y, &titulo, 19.0, ac, true);
        let on = config.activo(id);
        c.letra(x0 + ancho - 130.0, y + 5.0, if on { "encendido" } else { "apagado" }, 12.0, [150; 3], false);
        self.interruptor(c, x0 + ancho - 42.0, y + 1.0, on, ac, Accion::Alternar(id));
        y += 40.0;

        self.entrada(c, config, "nombre", "nombre", &mut y, x0, ancho, ac);
        c.letra(x0, y + 6.0, "ver el nombre sobre el widget", 13.0, [200; 3], false);
        self.interruptor(c, x0 + ancho - 42.0, y + 3.0, config.rotulo(id), ac, Accion::Rotulo);
        y += 34.0;
        if let Some((k, etiqueta)) = w::texto_propio(id) {
            self.entrada(c, config, k, etiqueta, &mut y, x0, ancho, ac);
        }

        let mut barras = vec![];
        if id != "medusa" {
            barras.push((Barra::Tam, "tamaño", config.escala(id)));
        }
        if w::se_mueve(id) {
            barras.push((Barra::Vel, "velocidad", config.velocidad(id)));
        }
        barras.push((Barra::Opa, "visibilidad", config.opacidad(id)));
        for (b, etiqueta, v) in barras {
            let (a, z) = b.rango();
            let (bx, bw) = (x0 + 120.0, ancho - 190.0);
            let t = (v - a) / (z - a);
            c.letra(x0, y + 7.0, etiqueta, 13.0, [200; 3], false);
            c.redondo(bx, y + 11.0, bw, 6.0, 3.0, [255; 3], 30);
            c.redondo(bx, y + 11.0, bw * t, 6.0, 3.0, ac, 255);
            c.redondo(bx + bw * t - 8.0, y + 6.0, 16.0, 16.0, 8.0, [240; 3], 255);
            let num = if b == Barra::Vel { format!("{v:.2}×") } else { format!("{:.0}%", v * 100.0) };
            c.letra(bx + bw + 16.0, y + 7.0, &num, 13.0, [160; 3], false);
            self.zonas.push((bx - 10.0, y, bw + 20.0, 28.0, Accion::Barra(b, bx, bw)));
            y += 34.0;
        }

        c.letra(x0, y + 8.0, "color", 13.0, [200; 3], false);
        let propio = config.color_rgb(id);
        let elegido = config.texto(id, "color");
        for (n, (nombre, rgb)) in COLORES.iter().enumerate() {
            let x = x0 + 120.0 + n as f32 * 34.0;
            let col = rgb.unwrap_or(base.acc(0, 1.0));
            if elegido == *nombre || elegido.is_empty() && n == 0 {
                c.redondo(x - 3.0, y + 3.0, 28.0, 28.0, 14.0, [240; 3], 255);
                c.redondo(x - 1.0, y + 5.0, 24.0, 24.0, 12.0, GRIS, 255);
            }
            c.redondo(x + 2.0, y + 8.0, 18.0, 18.0, 9.0, col, 255);
            if n == 0 {
                c.centrado(x + 11.0, y + 10.0, "a", 12.0, GRIS, true);
            }
            self.zonas.push((x - 5.0, y, 32.0, 34.0, Accion::Color(n)));
        }
        y += 40.0;
        // cualquier color: cuadro de viveza y brillo, arcoíris, código y recientes
        let actual = propio.unwrap_or(base.acc(0, 1.0));
        if self.color_de != Some(actual) {
            self.color = a_hsv(actual);
            self.color_de = Some(actual);
        }
        let (h, s, v) = self.color;
        let (qx, qy, qw, qh) = (x0 + 2.0, y + 4.0, 230.0, 110.0);
        let mut j = 0.0;
        while j < qh {
            let mut i = 0.0;
            while i < qw {
                c.rect((qx + i) as i32, (qy + j) as i32, 5, 5, hsv(h, i / qw, 1.0 - j / qh), 255);
                i += 5.0;
            }
            j += 5.0;
        }
        c.redondo(qx + s * qw - 7.0, qy + (1.0 - v) * qh - 7.0, 14.0, 14.0, 7.0, [255; 3], 255);
        c.redondo(qx + s * qw - 5.0, qy + (1.0 - v) * qh - 5.0, 10.0, 10.0, 5.0, hsv(h, s, v), 255);
        self.zonas.push((qx, qy, qw, qh, Accion::Cuadro(qx, qy, qw, qh)));
        let tx = qx + qw + 12.0;
        for j in 0..qh as i32 {
            c.rect(tx as i32, qy as i32 + j, 18, 1, hsv(j as f32 / qh, 0.75, 1.0), 255);
        }
        c.redondo(tx - 3.0, qy + h * qh - 2.5, 24.0, 5.0, 2.5, [255; 3], 255);
        self.zonas.push((tx - 4.0, qy, 26.0, qh, Accion::Tono(qy, qh)));
        let cx0 = tx + 30.0;
        let cw = x0 + ancho - cx0;
        let abierto = self.campo.as_ref().filter(|f| f.0 == "color").map(|f| f.1.clone());
        c.redondo(cx0, qy, 28.0, 28.0, 8.0, actual, 255);
        c.redondo(cx0 + 36.0, qy, cw - 36.0, 28.0, 8.0, if abierto.is_some() { ac } else { [255; 3] }, if abierto.is_some() { 255 } else { 30 });
        c.redondo(cx0 + 37.5, qy + 1.5, cw - 39.0, 25.0, 7.0, GRIS, 255);
        let texto = abierto.clone().unwrap_or_else(|| hex(actual));
        let tw = c.letra(cx0 + 45.0, qy + 7.0, &texto, 13.0, [230; 3], false);
        if abierto.is_some() {
            c.redondo(cx0 + 46.0 + tw, qy + 6.0, 2.0, 15.0, 0.0, ac, 255);
        }
        self.zonas.push((cx0 + 36.0, qy, cw - 36.0, 28.0, Accion::Escribir("color")));
        c.letra(cx0, qy + 36.0, "recientes", 11.0, [120; 3], false);
        for (n, r) in config.recientes().iter().take(10).enumerate() {
            let (x, yy) = (cx0 + (n % 5) as f32 * 25.0, qy + 52.0 + (n / 5) as f32 * 24.0);
            if let Some(rgb) = leer_hex(r) {
                c.redondo(x, yy, 19.0, 19.0, 6.0, rgb, 255);
                self.zonas.push((x - 2.0, yy - 2.0, 23.0, 23.0, Accion::Reciente(n)));
            }
        }
        self.pildora(c, cx0, qy + 98.0, "en todos", false, ac, Accion::EnTodos);
        y += 134.0;
        c.letra(x0, y + 6.0, "fondo de tarjeta", 13.0, [200; 3], false);
        self.interruptor(c, x0 + 130.0, y + 3.0, config.tarjeta(id), ac, Accion::Fondo);
        c.letra(x0 + ancho - 150.0, y + 6.0, "dibujo del tema", 13.0, [200; 3], false);
        self.interruptor(c, x0 + ancho - 30.0, y + 3.0, config.arte(id), ac, Accion::Arte);
        y += 34.0;

        for &(k, etiqueta, valores, _) in w::opciones(id) {
            // "foto" y "forma" solo cuando ese es el dibujo elegido
            if id == "info" && (k == "foto" && config.opcion(id, "estilo") != "foto" || k == "forma" && config.opcion(id, "estilo") != "formas") {
                continue;
            }
            c.letra(x0, y + 7.0, etiqueta, 13.0, [200; 3], false);
            let actual = config.opcion(id, k);
            let mut x = x0 + 130.0;
            for &v in valores {
                if x + c.medir(v, 13.0, actual == v) + 26.0 > VISTA - 20.0 {
                    x = x0 + 130.0;
                    y += 32.0;
                }
                x += self.pildora(c, x, y, v, actual == v, ac, Accion::Opcion(k, v)) + 6.0;
            }
            y += 34.0;
        }
        let _ = y;
        self.vistas(c, config, ac, grande, minis, etiqueta);
        self.pildora(c, x0, ALTO as f32 - 44.0, "restablecer este widget", false, ac, Accion::Restablecer);
        if id == "ojo" {
            c.letra(x0 + 220.0, ALTO as f32 - 37.0, "te mira cuando pasas el ratón por él", 11.5, [120; 3], false);
        }
    }

    /// columna derecha: vista previa en grande y una miniatura por estilo
    fn vistas(&mut self, c: &mut Canvas, config: &Config, ac: Rgb, grande: Option<Vista>, minis: &[(&'static str, Vista)], etiqueta: Option<String>) {
        c.redondo(VISTA - 14.0, 60.0, 1.0, ALTO as f32 - 78.0, 0.0, [255; 3], 30);
        let ancho = ANCHO as f32 - VISTA - 22.0;
        let titulo = match &etiqueta {
            Some(t) => format!("así quedaría: {t}  (clic para aplicar)"),
            None => "así se ve ahora".to_string(),
        };
        c.letra(VISTA, 66.0, &titulo, 12.5, if etiqueta.is_some() { ac } else { [140; 3] }, etiqueta.is_some());
        c.redondo(VISTA, 88.0, ancho, 300.0, 14.0, [10, 10, 12], 255);
        if let Some(v) = grande {
            c.pegar(v.buf, v.w, v.h, VISTA + 8.0, 96.0, ancho - 16.0, 284.0);
        }
        if minis.is_empty() {
            return;
        }
        c.letra(VISTA, 402.0, "estilos", 13.0, [200; 3], false);
        let actual = config.opcion(self.elegido, "estilo");
        let cols = if minis.len() > 6 { 3 } else { 2 };
        let mw = (ancho - 10.0 * (cols - 1) as f32) / cols as f32;
        for (n, (valor, v)) in minis.iter().enumerate() {
            let (x, y) = (VISTA + (n % cols) as f32 * (mw + 10.0), 422.0 + (n / cols) as f32 * 122.0);
            let sel = *valor == actual;
            let sobre = self.encima(x, y, mw, 114.0);
            c.redondo(x, y, mw, 114.0, 12.0, if sel { ac } else if sobre { [120; 3] } else { [45; 3] }, 255);
            c.redondo(x + 2.0, y + 2.0, mw - 4.0, 110.0, 10.0, [10, 10, 12], 255);
            c.pegar(v.buf, v.w, v.h, x + 8.0, y + 6.0, mw - 16.0, 86.0);
            c.centrado(x + mw / 2.0, y + 95.0, valor, 11.5, if sel { ac } else { mezcla([150; 3], [230; 3], sobre as u8 as f32) }, sel);
            self.zonas.push((x, y, mw, 114.0, Accion::Mini(valor)));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn entrada(&mut self, c: &mut Canvas, config: &Config, k: &'static str, etiqueta: &str, y: &mut f32, x0: f32, ancho: f32, ac: Rgb) {
        c.letra(x0, *y + 8.0, etiqueta, 13.0, [200; 3], false);
        let (bx, bw) = (x0 + 150.0, ancho - 150.0);
        let abierto = self.campo.as_ref().filter(|f| f.0 == k).map(|f| f.1.clone());
        c.redondo(bx, *y, bw, 30.0, 10.0, if abierto.is_some() { ac } else { [255; 3] }, if abierto.is_some() { 255 } else { 24 });
        c.redondo(bx + 1.5, *y + 1.5, bw - 3.0, 27.0, 9.0, GRIS, 255);
        match abierto {
            Some(t) => {
                let w = c.letra(bx + 10.0, *y + 8.0, &t, 13.0, [240; 3], false);
                c.redondo(bx + 11.0 + w, *y + 7.0, 2.0, 16.0, 0.0, ac, 255);
            }
            None => {
                let v = config.texto(self.elegido, k);
                let (v, col) = if v.is_empty() { (if self.elegido == "nombre" && k == "texto" { "VODKABOY  (clic para cambiar)" } else { "haz clic para escribir" }.to_string(), [100; 3]) } else { (v, [220; 3]) };
                c.letra(bx + 10.0, *y + 8.0, &v.chars().take(38).collect::<String>(), 13.0, col, false);
            }
        }
        self.zonas.push((bx, *y, bw, 30.0, Accion::Escribir(k)));
        *y += 38.0;
    }
}

/// nombre sobre el widget y visibilidad, comunes a todos
pub fn adornos(c: &mut Canvas, config: &Config, id: &str, pal: Pal) {
    if config.rotulo(id) {
        let n = config.nombre(id);
        let w = c.medir(&n, 13.0, true) + 22.0;
        let x = if id == "medusa" { (c.w as f32 - w) / 2.0 } else { 12.0 };
        c.redondo(x, 8.0, w, 24.0, 12.0, GRIS, 220);
        c.letra(x + 11.0, 13.0, &n, 13.0, pal.acc(0, 1.2), true);
    }
    let o = config.opacidad(id);
    if o < 1.0 {
        let k = (o * 256.0) as u32;
        for p in c.buf.iter_mut() {
            // píxeles premultiplicados: se bajan los cuatro canales por igual
            let rb = ((*p & 0x00ff_00ff) * k >> 8) & 0x00ff_00ff;
            let ag = (((*p >> 8) & 0x00ff_00ff) * k) & 0xff00_ff00;
            *p = rb | ag;
        }
    }
}
