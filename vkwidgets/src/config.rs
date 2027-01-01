//! Qué widgets se ven y dónde: ~/.config/vkwidgets/config.json
use crate::w::TODOS;
use serde_json::{Value, json};

/// color propio de un widget: "auto" sigue al fondo
pub const COLORES: &[(&str, Option<[u8; 3]>)] = &[("auto", None), ("blanco", Some([232, 232, 236])), ("morado", Some([170, 155, 242])), ("azul", Some([140, 180, 242])), ("cian", Some([140, 225, 235])), ("verde", Some([150, 225, 165])), ("amarillo", Some([240, 220, 140])), ("naranja", Some([242, 176, 130])), ("rojo", Some([242, 140, 140])), ("rosa", Some([242, 155, 205]))];

pub struct Config(Value);

fn ruta() -> std::path::PathBuf {
    crate::home(".config/vkwidgets/config.json")
}

impl Config {
    pub fn leer() -> Self {
        Config(std::fs::read(ruta()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({})))
    }
    fn guardar(&self) {
        let r = ruta();
        let _ = std::fs::create_dir_all(r.parent().unwrap());
        let tmp = r.with_extension("tmp");
        if std::fs::write(&tmp, serde_json::to_string_pretty(&self.0).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(tmp, r);
        }
    }
    pub fn activo(&self, id: &str) -> bool {
        self.0[id]["activo"].as_bool().unwrap_or_else(|| TODOS.iter().any(|i| i.id == id && i.inicial))
    }
    pub fn poner(&mut self, id: &str, si: bool) {
        self.0[id]["activo"] = json!(si);
        self.guardar();
    }
    pub fn texto(&self, id: &str, k: &str) -> String {
        let v = &self.0[id][k];
        v.as_str().map(String::from).unwrap_or_else(|| v.as_f64().map(|n| n.to_string()).unwrap_or_default())
    }
    pub fn escala(&self, id: &str) -> f32 {
        self.0[id]["escala"].as_f64().unwrap_or(1.0).clamp(0.4, 2.5) as f32
    }
    pub fn velocidad(&self, id: &str) -> f32 {
        self.0[id]["velocidad"].as_f64().unwrap_or(1.0).clamp(0.25, 3.0) as f32
    }
    pub fn opacidad(&self, id: &str) -> f32 {
        self.0[id]["opacidad"].as_f64().unwrap_or(1.0).clamp(0.2, 1.0) as f32
    }
    /// nombre que le puso la persona, o el de fábrica
    pub fn nombre(&self, id: &str) -> String {
        let n = self.texto(id, "nombre");
        if n.is_empty() { TODOS.iter().find(|i| i.id == id).map(|i| i.titulo.to_string()).unwrap_or_default() } else { n }
    }
    pub fn rotulo(&self, id: &str) -> bool {
        self.0[id]["rotulo"].as_bool().unwrap_or(false)
    }
    /// valor elegido de una opción propia del widget
    pub fn opcion(&self, id: &str, k: &str) -> String {
        let v = self.texto(id, k);
        match crate::w::opciones(id).iter().find(|o| o.0 == k) {
            Some(o) if v.is_empty() => o.2[o.3].to_string(),
            _ => v,
        }
    }
    /// quita los ajustes de un widget, sin encenderlo ni apagarlo
    pub fn restablecer(&mut self, id: &str) {
        let activo = self.0[id]["activo"].clone();
        self.0[id] = if activo.is_null() { json!({}) } else { json!({ "activo": activo }) };
        self.guardar();
    }
    /// el dibujito del tema detrás del widget
    pub fn arte(&self, id: &str) -> bool {
        self.0[id]["arte"].as_bool().unwrap_or(false)
    }
    pub fn tarjeta(&self, id: &str) -> bool {
        self.0[id]["tarjeta"].as_bool().unwrap_or_else(|| TODOS.iter().any(|i| i.id == id && i.card))
    }
    /// color propio del widget, si eligió uno (un nombre de la lista o "#rrggbb")
    pub fn color_rgb(&self, id: &str) -> Option<[u8; 3]> {
        let n = self.0[id]["color"].as_str()?;
        leer_hex(n).or_else(|| COLORES.iter().find(|c| c.0 == n).and_then(|c| c.1))
    }
    /// paleta del widget: la del fondo, o su color propio en cuatro intensidades
    pub fn paleta(&self, id: &str, base: crate::theme::Pal) -> crate::theme::Pal {
        match self.color_rgb(id) {
            None => base,
            Some(c) => {
                let m = |k: f32| c.map(|x| (x as f32 * k).min(255.0) as u8);
                crate::theme::Pal { c: [c, c.map(|x| x + (255 - x) / 2), m(0.85), m(0.65)], mono: true }
            }
        }
    }
    /// copia con un ajuste cambiado, sin guardarla: para las vistas previas
    pub fn con(&self, id: &str, k: &str, v: Value) -> Config {
        let mut c = Config(self.0.clone());
        c.0[id][k] = v;
        c
    }
    /// lo que define cómo está hecho un widget (para saber si la vista previa sirve)
    pub fn huella(&self, id: &str) -> String {
        let mut v = self.0[id].clone();
        if let Some(o) = v.as_object_mut() {
            for k in ["x", "y", "activo", "escala", "color", "tarjeta", "arte", "rotulo", "opacidad", "velocidad", "nombre"] {
                o.remove(k);
            }
        }
        format!("{id}{v}")
    }
    /// colores usados últimamente
    pub fn recientes(&self) -> Vec<String> {
        self.0["_recientes"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
    }
    pub fn recordar(&mut self, hex: &str) {
        let mut r = self.recientes();
        r.retain(|x| x != hex);
        r.insert(0, hex.to_string());
        r.truncate(10);
        self.0["_recientes"] = json!(r);
        self.guardar();
    }
    pub fn fijar(&mut self, id: &str, k: &str, v: Value) {
        self.0[id][k] = v;
        self.guardar();
    }
    /// sitio guardado o el de fábrica (pensado para 1920x1080 y repartido en otras pantallas)
    pub fn sitio(&self, id: &str) -> (i32, i32) {
        let v = &self.0[id];
        if let (Some(x), Some(y)) = (v["x"].as_i64(), v["y"].as_i64()) {
            return (x as i32, y as i32);
        }
        let i = TODOS.iter().find(|i| i.id == id).unwrap();
        let (w, h) = crate::pantalla();
        (i.x * w / 1920, i.y * h / 1080)
    }
    pub fn mover(&mut self, id: &str, p: (i32, i32)) {
        self.0[id]["x"] = json!(p.0);
        self.0[id]["y"] = json!(p.1);
        self.guardar();
    }
    pub fn de_fabrica(&mut self) {
        for i in TODOS {
            if let Some(o) = self.0[i.id].as_object_mut() {
                o.remove("x");
                o.remove("y");
            }
        }
        self.guardar();
    }
}

pub fn leer_hex(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([p(0)?, p(2)?, p(4)?])
}
