//! Widgets ASCII del escritorio en un solo programa.
//!   vkwidgets                 arranca los widgets
//!   vkwidgets elegir          abre o cierra el panel para elegirlos y moverlos
//!   vkwidgets apps            abre o cierra la rejilla con todas las aplicaciones
//!   vkwidgets poner|quitar ID
//!   vkwidgets lista
mod apps;
mod arte;
mod bloques;
mod config;
mod draw;
mod foto;
mod musica;
mod panel;
mod sombra;
mod theme;
mod util;
mod w;
mod wl;

use std::{io::Write, os::unix::net::UnixStream, path::PathBuf};

pub fn home(p: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(p)
}
pub fn socket() -> PathBuf {
    PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| "/tmp".into())).join("vkwidgets.sock")
}
pub fn lanzar(cmd: &str, args: &[&str]) {
    if let Ok(mut c) = std::process::Command::new(cmd).args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).spawn() {
        std::thread::spawn(move || c.wait());
    }
}
static PANTALLA: std::sync::Mutex<(i32, i32)> = std::sync::Mutex::new((1920, 1080));
pub fn pantalla() -> (i32, i32) {
    *PANTALLA.lock().unwrap()
}
pub fn poner_pantalla(w: i32, h: i32) {
    *PANTALLA.lock().unwrap() = (w, h);
}
pub fn guardar_medusa(p: (i32, i32)) {
    let mut c = config::Config::leer();
    c.mover("medusa", p);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => wl::run(),
        Some("lista") => {
            let c = config::Config::leer();
            for i in w::TODOS {
                println!("{} {:<8} {}", if c.activo(i.id) { "[x]" } else { "[ ]" }, i.id, i.titulo);
            }
        }
        Some("elegir" | "apps" | "poner" | "quitar") => {
            let msg = args.join(" ");
            match UnixStream::connect(socket()) {
                Ok(mut s) => {
                    let _ = s.write_all(msg.as_bytes());
                }
                Err(_) => {
                    eprintln!("los widgets no están en marcha");
                    std::process::exit(1);
                }
            }
        }
        Some("foto") => foto::foto(args.get(1).map(String::as_str).unwrap_or("widgets.png"), args.get(2).map(String::as_str), 0),
        Some("video") => foto::foto(args.get(1).map(String::as_str).unwrap_or("cuadros"), args.get(2).map(String::as_str), 60),
        _ => eprintln!("uso: vkwidgets [lista | elegir | poner ID | quitar ID]"),
    }
}
