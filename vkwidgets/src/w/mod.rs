//! Cada widget dibuja en su lienzo y dice cuánto esperar hasta el siguiente cuadro.
pub mod bonsai;
pub mod clock;
pub mod cover;
pub mod efectos;
pub mod estilos;
pub mod info;
pub mod lava;
pub mod lyrics;
pub mod medusa;
pub mod modern;
pub mod name;
pub mod ojo;
pub mod pulso;

use crate::{draw::Canvas, theme::Pal};

pub struct Ctx {
    pub pal: Pal,
    /// cursor en píxeles del widget y su fuerza 0-1
    pub mx: f32,
    pub my: f32,
    pub k: f32,
    pub dt: f32,
    pub pressed: bool,
}

pub trait Widget {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32;
    /// (x, y) dentro del widget, w = su ancho
    fn click(&mut self, _x: f32, _y: f32, _w: f32, _derecho: bool) {}
    /// para la medusa: dónde quiere estar su superficie (x, y) y dónde acepta el ratón
    fn lugar(&mut self) -> Option<((i32, i32), (i32, i32, i32, i32))> {
        None
    }
}

pub struct Info {
    pub id: &'static str,
    pub titulo: &'static str,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub pt: f32,
    /// sombras: centro relativo, ancho, alto, fuerza
    pub sombras: &'static [(i32, i32, i32, i32, f32)],
    /// pestaña del panel: 0 hora, 1 música, 2 equipo, 3 adorno
    pub grupo: u8,
    /// encendido de fábrica
    pub inicial: bool,
    /// con fondo de tarjeta de fábrica
    pub card: bool,
}
const fn e(id: &'static str, titulo: &'static str, grupo: u8, x: i32, y: i32, w: i32, h: i32) -> Info {
    Info { id, titulo, x, y, w, h, pt: 10.0, sombras: &[], grupo, inicial: false, card: false }
}
const fn t(id: &'static str, titulo: &'static str, grupo: u8, x: i32, y: i32, w: i32, h: i32) -> Info {
    Info { id, titulo, x, y, w, h, pt: 10.0, sombras: &[], grupo, inicial: false, card: true }
}

pub const TODOS: &[Info] = &[
    // hora
    Info { id: "reloj", titulo: "Reloj", x: 36, y: 66, w: 640, h: 240, pt: 17.0, grupo: 0, inicial: true, card: false, sombras: &[(264, 109, 860, 330, 0.86)] },
    t("calendario", "Calendario", 0, 560, 130, 320, 292),
    t("temporizador", "Temporizador", 0, 1180, 540, 260, 260),
    t("clima", "Clima", 0, 900, 130, 340, 184),
    // música
    Info { id: "letra", titulo: "Letra y fuego", x: 560, y: 120, w: 730, h: 950, pt: 10.0, grupo: 1, inicial: true, card: false, sombras: &[(365, 440, 900, 1000, 0.66), (365, 865, 900, 420, 0.9)] },
    Info { id: "foto", titulo: "Portada (vinilo)", x: 44, y: 322, w: 452, h: 452, pt: 5.0, grupo: 1, inicial: true, card: false, sombras: &[(226, 226, 620, 620, 0.7)] },
    t("reproductor", "Reproductor", 1, 700, 860, 420, 160),
    e("cava", "Visualizador (cava)", 1, 600, 840, 720, 200),
    // equipo
    Info { id: "pulso", titulo: "Monitor del equipo", x: 1330, y: 212, w: 580, h: 350, pt: 9.0, grupo: 2, inicial: true, card: false, sombras: &[(260, 173, 820, 480, 0.88)] },
    Info { id: "info", titulo: "Mascota y ficha", x: 70, y: 846, w: 500, h: 190, pt: 9.0, grupo: 2, inicial: true, card: false, sombras: &[(230, 94, 740, 300, 0.88)] },
    t("notas", "Notas y tareas", 2, 840, 540, 320, 300),
    Info { id: "nombre", titulo: "Tu nombre grande", x: 1290, y: 58, w: 610, h: 130, pt: 9.0, grupo: 2, inicial: true, card: false, sombras: &[(305, 62, 820, 220, 0.8)] },
    t("frase", "Frase del día", 2, 700, 60, 460, 150),
    // adorno
    Info { id: "medusa", titulo: "Medusa", x: 1180, y: 330, w: 520, h: 640, pt: 10.5, sombras: &[], grupo: 3, inicial: true, card: false },
    Info { id: "bonsai", titulo: "Bonsái", x: 1430, y: 560, w: 480, h: 510, pt: 8.0, grupo: 3, inicial: true, card: false, sombras: &[(230, 270, 760, 680, 0.84)] },
    Info { id: "lava", titulo: "Lámpara de lava", x: 1296, y: 640, w: 170, h: 390, pt: 8.0, grupo: 3, inicial: true, card: false, sombras: &[(84, 195, 300, 520, 0.6)] },
    Info { id: "ojo", titulo: "Ojo", x: 700, y: 330, w: 600, h: 360, pt: 6.5, sombras: &[], grupo: 3, inicial: false, card: false },
    e("fuego", "Fuego", 3, 80, 620, 420, 300),
    e("matrix", "Lluvia", 3, 560, 200, 360, 480),
    e("tuberias", "Tuberías", 3, 1340, 600, 480, 360),
    e("estrellas", "Estrellas", 3, 960, 200, 420, 320),
    e("acuario", "Acuario", 3, 640, 520, 640, 300),
    e("dona", "Figuras 3D", 3, 520, 360, 360, 340),
    e("vida", "Juego de la vida", 3, 980, 520, 320, 280),
    e("cohetes", "Fuegos artificiales", 3, 760, 260, 420, 340),
    e("tren", "Tren", 3, 100, 880, 720, 130),
];

/// tamaño de la caja y de la letra cuando un estilo pide otro distinto al de fábrica
pub fn caja(id: &str, estilo: &str) -> Option<(i32, i32)> {
    Some(match (id, estilo) {
        ("nombre", "luna") => (600, 400),
        ("reloj", "agujas" | "aros") => (280, 280),
        ("reloj", "digital") => (520, 220),
        ("reloj", "binario") => (420, 240),
        ("reloj", "palabras") => (360, 230),
        ("calendario", "semana") => (440, 140),
        ("calendario", "hoy") => (220, 260),
        ("calendario", "año") => (680, 440),
        ("clima", "compacto") => (260, 80),
        ("clima", "dibujo") => (420, 180),
        ("cava", "círculo") => (360, 360),
        ("pulso", "barras") => (340, 186),
        ("pulso", "anillos") => (440, 170),
        ("pulso", "gráfica") => (440, 220),
        _ => return None,
    })
}

/// tamaño de fábrica de la caja de un widget con sus ajustes
pub fn tam(i: &Info, config: &crate::config::Config) -> (i32, i32) {
    if i.id == "info" && config.opcion("info", "datos") == "no" {
        return (250, 220);
    }
    caja(i.id, &config.opcion(i.id, "estilo")).unwrap_or((i.w, i.h))
}

pub fn crear(id: &str, pos: (i32, i32), config: &crate::config::Config) -> Box<dyn Widget> {
    let o = |k: &str| config.opcion(id, k);
    let estilo = o("estilo");
    let es = estilo.as_str();
    match id {
        "reloj" => match es {
            "agujas" => Box::new(modern::RelojAgujas),
            "bloques" => Box::new(clock::Clock),
            _ => Box::new(estilos::Reloj(estilo.clone())),
        },
        "calendario" => match es {
            "mes" => Box::new(modern::Calendario::default()),
            _ => Box::new(estilos::Agenda(estilo.clone())),
        },
        "temporizador" => match es {
            "cronómetro" => Box::new(estilos::Cronometro::new(false)),
            "pomodoro" => Box::new(estilos::Cronometro::new(true)),
            _ => Box::new(modern::Temporizador::new(o("minutos").parse().unwrap_or(25.0))),
        },
        "clima" => Box::new(modern::Clima::new(config.texto("clima", "ciudad"), estilo.clone())),
        "pulso" => match es {
            "barras" => Box::new(modern::Sistema::default()),
            "anillos" => Box::new(estilos::Equipo::new(false)),
            "gráfica" => Box::new(estilos::Equipo::new(true)),
            _ => Box::new(pulso::Pulso::new()),
        },
        "notas" => match es {
            "tareas" => Box::new(estilos::Tareas),
            _ => Box::new(modern::Notas),
        },
        "frase" => Box::new(estilos::Frase::new(config.texto("frase", "texto"))),
        "reproductor" => Box::new(modern::Reproductor),
        "cava" => Box::new(efectos::Cava::new(o("barras"), estilo.clone())),
        "ojo" => Box::new(ojo::Ojo::new(o("mira"), o("pupila"), o("campo") == "sí", o("parpadeo") == "sí")),
        "fuego" => Box::new(efectos::Fuego::new(es == "suave")),
        "matrix" => match es {
            "agua" => Box::new(estilos::Cielo::new(false)),
            "nieve" => Box::new(estilos::Cielo::new(true)),
            _ => Box::new(efectos::Matrix::new(o("letras"))),
        },
        "tuberias" => Box::new(efectos::Tuberias::new(o("cantidad").parse().unwrap_or(4), estilo.clone())),
        "estrellas" => {
            let n = o("cantidad");
            let pocas = match n.as_str() { "pocas" => 30, "muchas" => 90, _ => 55 };
            match es {
                "constelación" => Box::new(estilos::Firmamento::new(false, pocas)),
                "fugaces" => Box::new(estilos::Firmamento::new(true, pocas * 2)),
                _ => Box::new(efectos::Estrellas::new(n)),
            }
        }
        "acuario" => Box::new(efectos::Acuario::new(o("peces").parse().unwrap_or(7))),
        "dona" => match es {
            "cubo" => Box::new(estilos::Figura::new(true)),
            "esfera" => Box::new(estilos::Figura::new(false)),
            _ => Box::new(efectos::Dona::default()),
        },
        "vida" => Box::new(efectos::Vida::default()),
        "cohetes" => Box::new(estilos::Cohetes::default()),
        "tren" => Box::new(estilos::Tren::default()),
        "foto" => Box::new(cover::Cover::new()),
        "info" => Box::new(info::Ficha::new(estilo.clone(), o("foto"), o("forma"), o("datos") != "no")),
        "letra" => Box::new(lyrics::Lyrics::new()),
        "nombre" => Box::new(name::Name::new(config.texto("nombre", "texto"), estilo.clone())),
        "lava" => Box::new(lava::Lava::new(estilo.clone())),
        "bonsai" => Box::new(bonsai::Bonsai::new()),
        _ => Box::new(medusa::Medusa::new(pos)),
    }
}

/// ajustes propios de cada widget: (clave, nombre visible, opciones, la de fábrica)
pub type Opcion = (&'static str, &'static str, &'static [&'static str], usize);
pub fn opciones(id: &str) -> &'static [Opcion] {
    match id {
        "reloj" => &[("estilo", "estilo", &["bloques", "agujas", "digital", "binario", "palabras", "aros"], 0)],
        "calendario" => &[("estilo", "estilo", &["mes", "semana", "hoy", "año"], 0)],
        "temporizador" => &[("estilo", "estilo", &["cuenta atrás", "cronómetro", "pomodoro"], 0), ("minutos", "minutos", &["5", "15", "25", "45", "60"], 2)],
        "clima" => &[("estilo", "estilo", &["tarjeta", "compacto", "dibujo"], 0)],
        "pulso" => &[("estilo", "estilo", &["completo", "barras", "anillos", "gráfica"], 0)],
        "notas" => &[("estilo", "estilo", &["notas", "tareas"], 0)],
        "cava" => &[("estilo", "estilo", &["barras", "espejo", "onda", "puntos", "círculo"], 0), ("barras", "grosor", &["finas", "medias", "gruesas"], 1)],
        "fuego" => &[("estilo", "estilo", &["letras", "suave"], 0)],
        "matrix" => &[("estilo", "estilo", &["matrix", "agua", "nieve"], 0), ("letras", "letras", &["japonesas", "números", "binario"], 0)],
        "tuberias" => &[("estilo", "estilo", &["gruesas", "finas", "dobles"], 0), ("cantidad", "cuántas", &["2", "4", "8"], 1)],
        "estrellas" => &[("estilo", "estilo", &["viaje", "constelación", "fugaces"], 0), ("cantidad", "cuántas", &["pocas", "normal", "muchas"], 1)],
        "dona" => &[("estilo", "figura", &["dona", "cubo", "esfera"], 0)],
        "ojo" => &[("mira", "mira", &["ratón", "sola", "fija"], 0), ("pupila", "pupila", &["redonda", "gato", "anillo"], 0), ("campo", "signos alrededor", &["sí", "no"], 0), ("parpadeo", "parpadea", &["sí", "no"], 0)],
        "lava" => &[("estilo", "estilo", &["antes", "lámpara", "tubo", "letras"], 0)],
        "nombre" => &[("estilo", "estilo", &["sombra", "sólido", "degradado", "bloques", "puntos", "letras", "luna"], 0)],
        "info" => &[("estilo", "dibujo", &["gato", "perro", "conejo", "búho", "pingüino", "zorro", "fantasma", "foto", "formas"], 0), ("foto", "foto", &["astronauta", "gato ninja", "luna roja", "manos", "mis fotos"], 1), ("forma", "forma", &["corazón", "estrella", "rombo", "anillo", "espiral"], 0), ("datos", "datos del equipo", &["sí", "no"], 0)],
        "acuario" => &[("peces", "peces", &["4", "7", "14"], 1)],
        _ => &[],
    }
}
/// el campo de texto libre que admite un widget: (clave, nombre visible)
pub fn texto_propio(id: &str) -> Option<(&'static str, &'static str)> {
    match id {
        "nombre" => Some(("texto", "texto que muestra")),
        "clima" => Some(("ciudad", "ciudad")),
        "frase" => Some(("texto", "tu propia frase")),
        _ => None,
    }
}
/// los que se mueven solos y admiten cambiar la velocidad
pub fn se_mueve(id: &str) -> bool {
    matches!(id, "cohetes" | "tren" | "ojo" | "fuego" | "tuberias" | "matrix" | "acuario" | "estrellas" | "dona" | "vida" | "cava" | "lava" | "bonsai" | "medusa" | "nombre" | "letra" | "pulso" | "foto" | "info")
}
