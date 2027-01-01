use super::{Ctx, Widget, clock::empuja};
use crate::draw::{Canvas, mezcla};

pub struct Name {
    brillo: f32,
    pausa: f32,
    estilo: String,
    grande: Vec<String>,
    chico: Vec<String>,
}

impl Name {
    pub fn new(texto: String, estilo: String) -> Self {
        let t = if texto.trim().is_empty() { "VODKABOY".to_string() } else { texto.to_uppercase() };
        // sin tildes: las letras grandes no las tienen
        let t: String = t.chars().map(|c| match c { 'Á' => 'A', 'É' => 'E', 'Í' => 'I', 'Ó' => 'O', 'Ú' | 'Ü' => 'U', c => c }).collect();
        let g: Vec<[&str; 6]> = t.chars().filter_map(crate::sombra::letra).collect();
        let grande = (0..6).map(|r| g.iter().map(|x| x[r]).collect::<String>()).collect();
        let g: Vec<[&str; 3]> = t.chars().filter_map(crate::bloques::glifo).collect();
        let chico = (0..3).map(|r| g.iter().map(|x| x[r]).collect::<Vec<_>>().join(" ")).collect();
        Name { brillo: -20.0, pausa: 0.0, estilo, grande, chico }
    }

    /// la escena del tema: luna en el color, nubes en gris y el nombre debajo
    fn escena(&self, c: &mut Canvas, cx: &Ctx) {
        let p = cx.pal;
        let z = c.w as f32 / 600.0;
        let (px, cw, ch) = (10.0 * z, 6.0 * z, 11.0 * z);
        let mut y0 = 6.0 * z;
        for (nombre, esluna) in [("luna-chica", true), ("nubes-chica", false)] {
            let l = crate::arte::lee(nombre);
            for (j, linea) in l.iter().enumerate() {
                for (i, s) in linea.chars().enumerate().filter(|(_, s)| *s != ' ') {
                    let denso = matches!(s, '@' | '&' | '8' | '#' | 'M' | 'm' | '%' | '0' | 'O');
                    let col = if esluna { p.acc(0, 1.05) } else { p.tint(if denso { 232 } else { 170 }) };
                    let (x, y) = ((12.0 * z + i as f32 * cw) as i32, (y0 + j as f32 * ch) as i32);
                    c.glyph(x, y, s, px, col, if denso { 255 } else { 175 }, true);
                }
            }
        }
        y0 += 25.0 * ch + 10.0 * z;
        let (nw, nh) = (8.0 * z, 16.0 * z);
        let largo = self.grande[0].chars().count() as f32;
        let x0 = (c.w as f32 - largo * nw) / 2.0;
        for (j, linea) in self.grande.iter().enumerate() {
            for (i, s) in linea.chars().enumerate().filter(|(_, s)| *s != ' ') {
                let (x, y) = ((x0 + i as f32 * nw) as i32, (y0 + j as f32 * nh) as i32);
                if s == '█' {
                    c.rect(x, y, nw.ceil() as i32, nh.ceil() as i32, p.tint(232), 240);
                } else {
                    c.glyph(x, y, s, 13.0 * z, p.acc(0, 1.0), 200, true);
                }
            }
        }
    }

    fn lineas(&self, ancho: i32) -> Vec<String> {
        // si el nombre no cabe en grande, sale en bloques
        let base = if self.estilo == "bloques" || self.grande[0].chars().count() as i32 > ancho { &self.chico } else { &self.grande };
        let lleno = |f: fn(char, usize) -> char| base.iter().enumerate().map(|(y, l)| l.chars().map(|c| f(c, y)).collect()).collect();
        match self.estilo.as_str() {
            "sólido" => lleno(|c, _| if "╗╔╝╚║═".contains(c) { ' ' } else { c }),
            "puntos" => lleno(|c, _| match c { '█' | '▀' | '▄' => '●', _ => ' ' }),
            "degradado" => lleno(|c, y| match c { '█' => ['█', '█', '▓', '▓', '▒', '░'][y.min(5)], c => c }),
            "letras" => lleno(|c, y| match c { '█' => ['@', '#', '&', '%', '*', '+'][y.min(5)], _ => ' ' }),
            _ => base.clone(),
        }
    }
}

impl Widget for Name {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        if self.estilo == "luna" {
            self.escena(c, cx);
            return 0.5;
        }
        let lineas = self.lineas(c.cols());
        let ox = (c.cols() - lineas[0].chars().count() as i32).max(0) / 2;
        let oy = (c.rows() - lineas.len() as i32).max(0) / 2;
        let p = cx.pal;
        let ac = p.acc(0, 1.2);
        let k = self.brillo;
        empuja(c, cx, ox, oy, &lineas, 8.0, 3.4, |x, y, ch, q| {
            let d = (-((x as f32 + y as f32 - k) / 7.0).powi(2)).exp();
            if !"╗╔╝╚║═".contains(ch) {
                mezcla(p.tint((232.0 - y as f32 * 22.0 + 75.0 * d).min(255.0) as i32), ac, q * 1.6)
            } else {
                p.acc(0, (0.6 + 0.95 * d + q).min(1.7))
            }
        });
        if self.pausa > 0.0 {
            self.pausa -= cx.dt;
            return if cx.k > 0.0 { 0.035 } else { 0.25 };
        }
        self.brillo += 1.1 * (cx.dt / 0.033).clamp(0.5, 2.0);
        if self.brillo > 98.0 {
            self.brillo = -22.0;
            self.pausa = 5.0;
        }
        0.033
    }
}
