//! Superficies Wayland: una por widget (capa de fondo), la de sombras, el panel de elegir y el hueco de Win+Derecha.
use crate::{config::Config, draw::{Canvas, Fonts}, panel::{self, Accion, Barra, Panel}, theme::Theme, w::{self, Ctx, Info, TODOS, Widget}, apps::Apps};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_keyboard, delegate_layer, delegate_output, delegate_pointer, delegate_registry, delegate_seat, delegate_shm, delegate_xdg_shell, delegate_xdg_window,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{Capability, SeatHandler, SeatState, keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers}, pointer::{PointerEvent, PointerEventKind, PointerHandler}},
    shell::{
        WaylandSurface,
        wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
        xdg::{XdgShell, window::{Window, WindowConfigure, WindowDecorations, WindowHandler}},
    },
    shm::{Shm, ShmHandler, slot::SlotPool},
};
use std::{io::Read, os::fd::AsRawFd, os::unix::net::UnixListener, time::Instant};
use wayland_client::{Connection, QueueHandle, globals::registry_queue_init, protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_shm, wl_surface}};

struct Lienzo {
    layer: LayerSurface,
    pool: SlotPool,
    buf: Vec<u32>,
    prev: Vec<u32>,
    w: i32,
    h: i32,
    listo: bool,
}

struct Pieza {
    info: &'static Info,
    s: Lienzo,
    widget: Box<dyn Widget>,
    pos: (i32, i32),
    region: (i32, i32, i32, i32),
    next: Instant,
    last: Instant,
    /// cursor en coordenadas de pantalla
    mouse: Option<(f32, f32)>,
    xy: (f32, f32),
    /// dónde estaba la superficie al apretar: mientras el botón sigue apretado, el compositor
    /// cuenta el cursor desde ahí aunque la superficie se mueva
    ancla: Option<(i32, i32)>,
    k: f32,
    pressed: bool,
    /// último dibujo del widget, sin el brillo del ratón
    limpio: Vec<u32>,
    brillo: f32,
    foco: (f32, f32),
}

/// widget que solo existe para enseñarse en el panel
struct Previa {
    clave: String,
    id: &'static str,
    widget: Box<dyn Widget>,
    buf: Vec<u32>,
    w: i32,
    h: i32,
    next: Instant,
    last: Instant,
}

struct App {
    registry: RegistryState,
    seats: SeatState,
    outputs: OutputState,
    shm: Shm,
    compositor: CompositorState,
    layers: LayerShell,
    xdg: XdgShell,
    pointer: Option<wl_pointer::WlPointer>,
    fonts: Fonts,
    theme: Theme,
    config: Config,
    piezas: Vec<Pieza>,
    sombras: Option<Lienzo>,
    panel: Option<Lienzo>,
    ui: Panel,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    /// barra del panel que se está arrastrando
    barra: Option<(Barra, f32, f32)>,
    panel_pos: (i32, i32),
    /// panel arrastrándose por su título: (esquina al apretar, punto agarrado)
    panel_agarre: Option<((i32, i32), (f32, f32))>,
    hueco: Option<(Window, SlotPool)>,
    visible: bool,
    /// arrastre en modo edición: (widget, distancia del cursor a su esquina)
    arrastre: Option<(&'static str, (f32, f32))>,
    qh: QueueHandle<App>,
    previas: Vec<Previa>,
    /// color que se está eligiendo arrastrando
    pintando: Option<Accion>,
    /// cambiando el tamaño: (widget, tamaño al apretar, distancia a su esquina)
    talla: Option<(&'static str, f32, f32)>,
    apps: Option<(Lienzo, Apps)>,
    /// texto que había antes de abrir el campo
    antes: Option<String>,
}

const PANEL_W: i32 = panel::ANCHO;

impl App {
    fn superficie(&mut self, ns: String, capa: Layer, x: i32, y: i32, w: i32, h: i32, sin_raton: bool) -> Option<Lienzo> {
        let surface = self.compositor.create_surface(&self.qh);
        if sin_raton {
            let r = Region::new(&self.compositor).ok()?;
            surface.set_input_region(Some(r.wl_region()));
        }
        let layer = self.layers.create_layer_surface(&self.qh, surface, capa, Some(ns), None);
        layer.set_anchor(Anchor::TOP | Anchor::LEFT);
        layer.set_margin(y, 0, 0, x);
        layer.set_size(w as u32, h as u32);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.commit();
        let n = (w * h) as usize;
        let pool = SlotPool::new(n * 4, &self.shm).ok()?;
        Some(Lienzo { layer, pool, buf: vec![0; n], prev: vec![], w, h, listo: false })
    }

    fn crear_pieza(&mut self, info: &'static Info) {
        let pos = self.config.sitio(info.id);
        let mut widget = w::crear(info.id, pos, &self.config);
        let (ww, wh) = crate::foto::medida(info, &self.config);
        let (sx, sy) = widget.lugar().map(|l| l.0).unwrap_or(pos);
        if let Some(s) = self.superficie(format!("ascii-{}", info.id), Layer::Bottom, sx, sy, ww, wh, false) {
            let now = Instant::now();
            self.piezas.push(Pieza { info, s, widget, pos: (sx, sy), region: (0, 0, ww, wh), next: now, last: now, mouse: None, xy: (-9999.0, -9999.0), k: 0.0, pressed: false, ancla: None, limpio: vec![0; (ww * wh) as usize], brillo: 0.0, foco: (0.0, 0.0) });
        }
    }

    /// crea todo de nuevo, en orden: sombras abajo, widgets encima, medusa la última
    fn montar(&mut self) {
        self.piezas.clear();
        let (w, h) = crate::pantalla();
        self.sombras = self.superficie("ascii-sombra".into(), Layer::Bottom, 0, 0, w, h, true);
        for i in TODOS {
            if self.config.activo(i.id) {
                self.crear_pieza(i);
            }
        }
    }

    fn pintar_sombras(&mut self) {
        let Some(s) = &mut self.sombras else { return };
        if !s.listo {
            return;
        }
        s.buf.fill(0);
        let mut c = Canvas { w: s.w, h: s.h, buf: &mut s.buf, fonts: &mut self.fonts, px: 12.0, cw: 7, ch: 16 };
        for i in TODOS.iter().filter(|i| self.config.activo(i.id)) {
            let (x, y) = self.config.sitio(i.id);
            for &(cx, cy, w, h, k) in crate::foto::sombras(i, &self.config) {
                c.sombra((x + cx) as f32, (y + cy) as f32, w as f32, h as f32, k);
            }
        }
        presentar(s);
    }

    fn panel(&mut self, abrir: bool) {
        if !abrir {
            self.cerrar_campo(true);
            self.barra = None;
            self.panel = None;
            self.arrastre = None;
            self.talla = None;
            self.pintando = None;
            self.previas.clear();
            return;
        }
        let (w, h) = crate::pantalla();
        self.panel_pos = ((w - PANEL_W) / 2, ((h - panel::ALTO) / 2).max(0));
        self.panel_agarre = None;
        self.ui.plegado = false;
        self.panel = self.superficie("vkwidgets-panel".into(), Layer::Overlay, self.panel_pos.0, self.panel_pos.1, PANEL_W, panel::ALTO, false);
        if let Some(p) = &self.panel {
            p.layer.set_keyboard_interactivity(KeyboardInteractivity::OnDemand);
            p.layer.commit();
        }
        // ir al escritorio de los widgets para ver lo que se cambia
        crate::lanzar("niri", &["msg", "action", "focus-workspace", "1"]);
    }

    fn pintar_panel(&mut self) {
        if !self.panel.as_ref().is_some_and(|s| s.listo) {
            return;
        }
        let pal = self.theme.get();
        let id = self.ui.elegido;
        let info = panel::info(id);
        // lo que se vería al hacer clic donde está el cursor
        let (vista, etiqueta) = match self.ui.tentativa() {
            Some((k, v, t)) => (self.config.con(id, k, v), Some(t)),
            None => (self.config.con(id, "activo", serde_json::json!(true)), None),
        };
        let estilos: &'static [&'static str] = w::opciones(id).iter().find(|o| o.0 == "estilo").map(|o| o.2).unwrap_or(&[]);
        let mut quiero = vec![(vista.huella(id), vista.con(id, "activo", serde_json::json!(true)))];
        // las mascotas se ven mejor en miniatura sin los datos al lado
        let mini = |e: &str| {
            let c = self.config.con(id, "estilo", serde_json::json!(e));
            if id == "info" { c.con(id, "datos", serde_json::json!("no")) } else { c }
        };
        for &e in estilos {
            let c = mini(e);
            let h = c.huella(id);
            if quiero.iter().all(|q| q.0 != h) {
                quiero.push((h, c));
            }
        }
        self.previas.retain(|p| quiero.iter().any(|q| q.0 == p.clave));
        let now = Instant::now();
        for (clave, cfg) in &quiero {
            let i = match self.previas.iter().position(|p| &p.clave == clave) {
                Some(i) => i,
                None => {
                    let (w, h) = w::tam(info, cfg);
                    let pos = if id == "medusa" { (260, 180) } else { (0, 0) };
                    let (w, h) = if id == "medusa" { (520, 640) } else { (w, h) };
                    self.previas.push(Previa { clave: clave.clone(), id, widget: w::crear(id, pos, cfg), buf: vec![0; (w * h) as usize], w, h, next: now, last: now });
                    self.previas.len() - 1
                }
            };
            let p = &mut self.previas[i];
            if now < p.next {
                continue;
            }
            let dt = (now - p.last).as_secs_f32().min(0.5);
            p.last = now;
            p.buf.fill(0);
            let (px, cw, ch) = crate::foto::metrica(p.id, info.pt, 1.0);
            let pal = cfg.paleta(id, pal);
            let mut c = Canvas { w: p.w, h: p.h, buf: &mut p.buf, fonts: &mut self.fonts, px, cw, ch };
            if cfg.tarjeta(id) {
                c.tarjeta(pal.acc(0, 1.0));
            }
            crate::arte::fondo(&mut c, cfg, id, pal);
            let vel = cfg.velocidad(id);
            let wait = p.widget.draw(&mut c, &Ctx { pal, mx: -999.0, my: -999.0, k: 0.0, dt: dt * vel, pressed: false }) / vel;
            panel::adornos(&mut c, cfg, id, pal);
            p.next = now + std::time::Duration::from_secs_f32(wait.clamp(0.05, 0.5));
        }
        let buscar = |h: &str| self.previas.iter().find(|p| p.clave == h).map(|p| panel::Vista { buf: &p.buf, w: p.w, h: p.h });
        let grande = buscar(&quiero[0].0);
        let minis: Vec<_> = estilos.iter().filter_map(|&e| buscar(&mini(e).huella(id)).map(|v| (e, v))).collect();
        let Some(s) = &mut self.panel else { return };
        s.buf.fill(0);
        let mut c = Canvas { w: s.w, h: s.h, buf: &mut s.buf, fonts: &mut self.fonts, px: 15.0, cw: 9, ch: 20 };
        self.ui.dibujar(&mut c, &self.config, pal, grande, &minis, etiqueta);
        presentar(s);
    }

    /// cambia el tamaño de un widget mientras se tira de su esquina, sin recrear la superficie
    fn estirar(&mut self, id: &'static str, z: f32) {
        let z = (z.clamp(0.4, 2.5) * 20.0).round() / 20.0;
        if (z - self.config.escala(id)).abs() < 0.01 {
            return;
        }
        self.config.fijar(id, "escala", serde_json::json!(z));
        let (w, h) = crate::foto::medida(panel::info(id), &self.config);
        if let Some(p) = self.piezas.iter_mut().find(|p| p.info.id == id) {
            let n = (w * h) as usize;
            p.s.w = w;
            p.s.h = h;
            p.s.buf = vec![0; n];
            p.limpio = vec![0; n];
            p.s.prev.clear();
            p.s.layer.set_size(w as u32, h as u32);
            p.next = Instant::now();
        }
    }

    fn pintar_apps(&mut self) {
        let pal = self.theme.get();
        let Some((s, apps)) = &mut self.apps else { return };
        if !s.listo {
            return;
        }
        s.buf.fill(0);
        let mut c = Canvas { w: s.w, h: s.h, buf: &mut s.buf, fonts: &mut self.fonts, px: 15.0, cw: 9, ch: 20 };
        apps.dibujar(&mut c, pal);
        presentar(s);
    }

    fn abrir_apps(&mut self, abrir: bool) {
        self.apps = None;
        if !abrir {
            return;
        }
        self.panel(false);
        let (w, h) = crate::pantalla();
        if let Some(s) = self.superficie("vkwidgets-apps".into(), Layer::Overlay, 0, 0, w, h, false) {
            s.layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
            s.layer.commit();
            self.apps = Some((s, Apps::new()));
        }
    }

    fn rehacer(&mut self, info: &'static Info) {
        self.piezas.retain(|p| p.info.id != info.id);
        if self.config.activo(info.id) {
            self.crear_pieza(info);
        }
        self.pintar_sombras();
    }

    /// vuelve a pintar ya los widgets (tras un cambio de aspecto)
    fn repintar(&mut self) {
        for p in &mut self.piezas {
            p.s.prev.clear();
            p.next = Instant::now();
        }
    }

    fn cerrar_campo(&mut self, guardar: bool) {
        let Some((k, t)) = self.ui.campo.take() else { return };
        // Esc deja el texto como estaba
        let antes = self.antes.take();
        let t = if guardar { t } else { antes.clone().unwrap_or(t) };
        let guardar = guardar || antes.is_some();
        self.teclado(false);
        let id = self.ui.elegido;
        if k == "color" {
            if let Some(rgb) = crate::config::leer_hex(&t).filter(|_| guardar) {
                let h = panel::hex(rgb);
                self.config.fijar(id, "color", serde_json::json!(h));
                self.config.recordar(&h);
                self.repintar();
            }
            return;
        }
        if guardar && t.trim() != self.config.texto(id, k) {
            self.config.fijar(id, k, serde_json::json!(t.trim()));
            if k != "nombre" {
                self.rehacer(panel::info(id));
            }
            self.repintar();
        }
    }

    fn deslizar(&mut self, x: f32) {
        if let Some((b, x0, ancho)) = self.barra {
            let v = b.valor(x, x0, ancho);
            self.config.fijar(self.ui.elegido, b.clave(), serde_json::json!(v));
            self.repintar();
        }
    }

    fn colorear(&mut self, x: f32, y: f32) {
        let Some(a) = self.pintando else { return };
        if let Some(h) = self.ui.apuntar(a, x, y) {
            self.config.fijar(self.ui.elegido, "color", serde_json::json!(h));
            self.repintar();
        }
    }

    /// el tamaño se aplica al soltar: rehace el widget
    fn soltar_barra(&mut self) {
        if let Some((Barra::Tam, ..)) = self.barra.take() {
            self.rehacer(panel::info(self.ui.elegido));
        }
    }

    fn elegir(&mut self, id: &'static str) {
        self.cerrar_campo(true);
        self.ui.elegido = id;
        self.ui.grupo = panel::info(id).grupo;
    }

    fn clic_panel(&mut self, x: f32, y: f32) {
        let acc = self.ui.en(x, y);
        if !matches!(acc, Some(Accion::Escribir(k)) if self.ui.campo.as_ref().is_some_and(|f| f.0 == k)) {
            self.cerrar_campo(true);
        }
        let id = self.ui.elegido;
        match acc {
            Some(Accion::Pestana(g)) => {
                self.ui.grupo = g;
                if let Some(i) = TODOS.iter().find(|i| i.grupo == g) {
                    self.ui.elegido = i.id;
                }
            }
            Some(Accion::Elegir(id)) => self.elegir(id),
            Some(Accion::Alternar(id)) => {
                self.elegir(id);
                let on = !self.config.activo(id);
                self.config.poner(id, on);
                self.rehacer(panel::info(id));
            }
            Some(Accion::Barra(b, x0, ancho)) => {
                self.barra = Some((b, x0, ancho));
                self.deslizar(x);
            }
            Some(Accion::Color(n)) => {
                self.config.fijar(id, "color", serde_json::json!(crate::config::COLORES[n].0));
                self.repintar();
            }
            Some(Accion::Arte) => {
                let t = !self.config.arte(id);
                self.config.fijar(id, "arte", serde_json::json!(t));
                self.repintar();
            }
            Some(Accion::Fondo) => {
                let t = !self.config.tarjeta(id);
                self.config.fijar(id, "tarjeta", serde_json::json!(t));
                self.repintar();
            }
            Some(Accion::Rotulo) => {
                let t = !self.config.rotulo(id);
                self.config.fijar(id, "rotulo", serde_json::json!(t));
                self.repintar();
            }
            Some(Accion::Opcion(k, v)) => {
                self.config.fijar(id, k, serde_json::json!(v));
                self.rehacer(panel::info(id));
            }
            Some(Accion::Escribir(k)) => {
                if self.ui.campo.is_none() {
                    // el código de color se escribe desde cero
                    self.antes = (k == "nombre" || k == "texto").then(|| self.config.texto(id, k));
                    self.teclado(true);
                    self.ui.campo = Some((k, if k == "color" { "#".into() } else { self.config.texto(id, k) }));
                }
            }
            Some(a @ (Accion::Cuadro(..) | Accion::Tono(..))) => {
                self.pintando = Some(a);
                self.colorear(x, y);
            }
            Some(Accion::Reciente(n)) => {
                if let Some(h) = self.config.recientes().get(n) {
                    self.config.fijar(id, "color", serde_json::json!(h));
                    self.repintar();
                }
            }
            Some(Accion::EnTodos) => {
                let v = self.config.texto(id, "color");
                let v = if v.is_empty() { "auto".to_string() } else { v };
                for i in TODOS {
                    self.config.fijar(i.id, "color", serde_json::json!(v));
                }
                self.repintar();
            }
            Some(Accion::Mini(v)) => {
                self.config.fijar(id, "estilo", serde_json::json!(v));
                self.rehacer(panel::info(id));
            }
            Some(Accion::Restablecer) => {
                self.config.restablecer(id);
                self.rehacer(panel::info(id));
            }
            Some(Accion::Fabrica) => {
                self.config.de_fabrica();
                self.montar();
            }
            Some(Accion::Cerrar) => self.panel(false),
            Some(Accion::Plegar) => {
                self.ui.plegado = !self.ui.plegado;
                let (w, h) = if self.ui.plegado { (panel::PLEGADO, 60) } else { (panel::ANCHO, panel::ALTO) };
                let (pw, ph) = crate::pantalla();
                self.panel_pos = ((pw - w) / 2, if self.ui.plegado { 40 } else { ((ph - h) / 2).max(0) });
                if let Some(s) = &mut self.panel {
                    s.w = w;
                    s.h = h;
                    s.buf = vec![0; (w * h) as usize];
                    s.prev.clear();
                    s.layer.set_size(w as u32, h as u32);
                    s.layer.set_margin(self.panel_pos.1, 0, 0, self.panel_pos.0);
                }
                self.ui.zonas.clear();
            }
            None => {}
        }
    }

    fn tecla(&mut self, e: &KeyEvent) {
        if let Some((_, apps)) = &mut self.apps {
            if apps.tecla(e.keysym, e.utf8.as_deref()) {
                self.abrir_apps(false);
            }
            return;
        }
        if self.panel.is_none() {
            return;
        }
        match (&mut self.ui.campo, e.keysym) {
            (Some(_), Keysym::Return | Keysym::KP_Enter | Keysym::Tab) => self.cerrar_campo(true),
            (Some(_), Keysym::Escape) => self.cerrar_campo(false),
            (Some(f), Keysym::BackSpace) => {
                f.1.pop();
            }
            (Some(f), _) => {
                if let Some(t) = &e.utf8 {
                    for ch in t.chars().filter(|c| !c.is_control()) {
                        if f.1.chars().count() < 30 {
                            f.1.push(ch);
                        }
                    }
                }
            }
            (None, Keysym::Escape) => self.panel(false),
            _ => {}
        }
        self.en_vivo();
    }

    /// los textos que se dibujan se ven mientras se escriben
    fn en_vivo(&mut self) {
        let Some((k, t)) = self.ui.campo.clone() else { return };
        let id = self.ui.elegido;
        if (k == "nombre" || k == "texto") && t.trim() != self.config.texto(id, k) {
            self.config.fijar(id, k, serde_json::json!(t.trim()));
            if k == "texto" {
                self.rehacer(panel::info(id));
            }
            self.repintar();
        }
    }

    fn teclado(&self, fijo: bool) {
        if let Some(p) = &self.panel {
            p.layer.set_keyboard_interactivity(if fijo { KeyboardInteractivity::Exclusive } else { KeyboardInteractivity::OnDemand });
            p.layer.commit();
        }
    }

    fn orden(&mut self, msg: &str) {
        let mut it = msg.split_whitespace();
        match (it.next(), it.next()) {
            (Some("elegir"), _) => {
                let abrir = self.panel.is_none();
                self.abrir_apps(false);
                // el panel nuevo debe quedar encima
                self.panel(abrir);
            }
            (Some("apps"), _) => {
                let abrir = self.apps.is_none();
                self.abrir_apps(abrir);
            }
            (Some(v @ ("poner" | "quitar")), Some(id)) => {
                if let Some(info) = TODOS.iter().find(|i| i.id == id) {
                    let on = v == "poner";
                    self.config.poner(info.id, on);
                    self.rehacer(info);
                }
            }
            _ => {}
        }
    }

    /// estado que escribe ~/.local/bin/espacios
    fn mirar_vista(&mut self) {
        let v: serde_json::Value = std::fs::read(crate::home(".cache/ascii-desk/vista.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        self.visible = v["medusa"].as_bool().unwrap_or(true) || self.panel.is_some() || std::env::var_os("VKWIDGETS_SIEMPRE").is_some();
        let vacio = v["vacio"].as_bool().unwrap_or(false) && std::env::var_os("VKWIDGETS_SIEMPRE").is_none();
        if vacio && self.hueco.is_none() {
            let surface = self.compositor.create_surface(&self.qh);
            if let Ok(r) = Region::new(&self.compositor) {
                surface.set_input_region(Some(r.wl_region()));
            }
            let win = self.xdg.create_window(surface, WindowDecorations::RequestClient, &self.qh);
            win.set_title("vacio-ascii");
            win.set_app_id("org.quickshell");
            win.commit();
            if let Ok(pool) = SlotPool::new(1920 * 1080 * 4, &self.shm) {
                self.hueco = Some((win, pool));
            }
        } else if !vacio {
            self.hueco = None;
        }
    }

    /// dibuja lo que toque y devuelve cuántos segundos se puede dormir
    fn tick(&mut self) -> f32 {
        let now = Instant::now();
        let mut espera = 0.2f32;
        let base = self.theme.get();
        if !self.visible {
            for p in &mut self.piezas {
                p.last = now;
            }
            return espera;
        }
        for p in &mut self.piezas {
            if !p.s.listo {
                continue;
            }
            let editando = self.panel.is_some();
            // brillo bajo el cursor: todos los widgets reaccionan, sin cambiar su ritmo
            let meta = (p.mouse.is_some() && !editando) as i32 as f32;
            let antes = (p.brillo, p.foco);
            p.brillo += (meta - p.brillo) * 0.25;
            if (meta - p.brillo).abs() < 0.03 {
                p.brillo = meta;
            } else {
                espera = espera.min(0.02);
            }
            if let Some(m) = p.mouse {
                p.foco = (m.0 - p.pos.0 as f32, m.1 - p.pos.1 as f32);
            }
            if now < p.next {
                espera = espera.min((p.next - now).as_secs_f32());
                if antes != (p.brillo, p.foco) {
                    alumbrar(p, &mut self.fonts);
                }
                continue;
            }
            let dt = (now - p.last).as_secs_f32().min(0.5);
            p.last = now;
            if let Some(m) = p.mouse {
                let q = if p.k > 0.05 { 1.0 - (-dt * 18.0).exp() } else { 1.0 };
                p.xy = (p.xy.0 + (m.0 - p.xy.0) * q, p.xy.1 + (m.1 - p.xy.1) * q);
            }
            let meta = p.mouse.is_some() as i32 as f32;
            p.k += (meta - p.k) * (1.0 - (-dt * if p.mouse.is_some() { 9.0 } else { 4.0 }).exp());
            if p.k < 0.01 && p.mouse.is_none() {
                p.k = 0.0;
            }
            let pal = self.config.paleta(p.info.id, base);
            let vel = self.config.velocidad(p.info.id);
            let cx = Ctx { pal, mx: p.xy.0 - p.pos.0 as f32, my: p.xy.1 - p.pos.1 as f32, k: if editando { 0.0 } else { p.k }, dt: dt * vel, pressed: p.pressed && !editando };
            p.s.buf.fill(0);
            let (px, cw, ch) = crate::foto::metrica(p.info.id, p.info.pt, self.config.escala(p.info.id));
            let mut c = Canvas { w: p.s.w, h: p.s.h, buf: &mut p.s.buf, fonts: &mut self.fonts, px, cw, ch };
            if self.config.tarjeta(p.info.id) {
                c.tarjeta(pal.acc(0, 1.0));
            }
            crate::arte::fondo(&mut c, &self.config, p.info.id, pal);
            let wait = p.widget.draw(&mut c, &cx) / vel;
            panel::adornos(&mut c, &self.config, p.info.id, pal);
            if editando {
                let (w, h) = (c.w, c.h);
                let col = pal.acc(0, 1.0);
                if p.info.id != "medusa" {
                    // asa para agrandar: tirar de la esquina
                    c.redondo(w as f32 - 27.0, h as f32 - 27.0, 24.0, 24.0, 7.0, col, 255);
                    for d in [0.0, 6.0] {
                        c.linea((w as f32 - 21.0 + d, h as f32 - 9.0), (w as f32 - 9.0, h as f32 - 21.0 + d), 2.0, [0x17, 0x17, 0x1a]);
                    }
                    let grueso = if p.info.id == self.ui.elegido { 3 } else { 1 };
                    for x in (0..w).step_by(8) {
                        c.rect(x, 0, 4, grueso, col, 255);
                        c.rect(x, h - grueso, 4, grueso, col, 255);
                    }
                    for y in (0..h).step_by(8) {
                        c.rect(0, y, grueso, 4, col, 255);
                        c.rect(w - grueso, y, grueso, 4, col, 255);
                    }
                }
            }
            if let Some((pos, reg)) = p.widget.lugar() {
                if pos != p.pos {
                    p.pos = pos;
                    p.s.layer.set_margin(pos.1, 0, 0, pos.0);
                    p.s.prev.clear();
                }
                if reg != p.region {
                    p.region = reg;
                    if let Ok(r) = Region::new(&self.compositor) {
                        r.add(reg.0, reg.1, reg.2, reg.3);
                        p.s.layer.wl_surface().set_input_region(Some(r.wl_region()));
                        p.s.prev.clear();
                    }
                }
            }
            p.limpio.clone_from(&p.s.buf);
            alumbrar(p, &mut self.fonts);
            p.next = now + std::time::Duration::from_secs_f32(wait.max(0.012));
            espera = espera.min(wait);
        }
        espera.max(0.004)
    }
}

fn alumbrar(p: &mut Pieza, fonts: &mut Fonts) {
    p.s.buf.clone_from(&p.limpio);
    if p.brillo > 0.01 {
        let mut c = Canvas { w: p.s.w, h: p.s.h, buf: &mut p.s.buf, fonts, px: 12.0, cw: 7, ch: 16 };
        c.brillo(p.foco.0, p.foco.1, 130.0, p.brillo);
    }
    presentar(&mut p.s);
}

/// manda el cuadro solo si cambió
fn presentar(s: &mut Lienzo) {
    if s.buf == s.prev {
        return;
    }
    let Ok((buffer, mem)) = s.pool.create_buffer(s.w, s.h, s.w * 4, wl_shm::Format::Argb8888) else { return };
    for (d, p) in mem.chunks_exact_mut(4).zip(&s.buf) {
        d.copy_from_slice(&p.to_le_bytes());
    }
    let surf = s.layer.wl_surface();
    surf.damage_buffer(0, 0, s.w, s.h);
    if buffer.attach_to(surf).is_ok() {
        s.layer.commit();
        s.prev.clone_from(&s.buf);
    }
}

/// si la barra se reinicia, su fondo queda encima de los widgets
fn tapado() -> bool {
    let Ok(o) = std::process::Command::new("niri").args(["msg", "--json", "layers"]).output() else { return false };
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_default();
    let l: Vec<&str> = v.as_array().map(|a| a.iter().filter(|x| x["layer"] == "Bottom").filter_map(|x| x["namespace"].as_str()).collect()).unwrap_or_default();
    match (l.iter().position(|x| *x == "quickshell:background"), l.iter().position(|x| *x == "ascii-sombra")) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

pub fn run() {
    if std::os::unix::net::UnixStream::connect(crate::socket()).is_ok() {
        eprintln!("ya están en marcha");
        return;
    }
    let conn = Connection::connect_to_env().expect("no hay sesión Wayland");
    let (globals, mut queue) = registry_queue_init::<App>(&conn).expect("wayland");
    let qh = queue.handle();
    let mut app = App {
        registry: RegistryState::new(&globals),
        seats: SeatState::new(&globals, &qh),
        outputs: OutputState::new(&globals, &qh),
        shm: Shm::bind(&globals, &qh).expect("wl_shm"),
        compositor: CompositorState::bind(&globals, &qh).expect("wl_compositor"),
        layers: LayerShell::bind(&globals, &qh).expect("layer shell"),
        xdg: XdgShell::bind(&globals, &qh).expect("xdg shell"),
        pointer: None,
        fonts: Fonts::new(),
        theme: Theme::new(),
        config: Config::leer(),
        piezas: vec![],
        sombras: None,
        panel: None,
        ui: Panel::default(),
        keyboard: None,
        barra: None,
        panel_pos: (0, 0),
        panel_agarre: None,
        hueco: None,
        visible: true,
        arrastre: None,
        qh: qh.clone(),
        previas: vec![],
        pintando: None,
        talla: None,
        apps: None,
        antes: None,
    };
    let _ = queue.roundtrip(&mut app);
    let _ = queue.roundtrip(&mut app);
    if let Some((w, h)) = app.outputs.outputs().next().and_then(|o| app.outputs.info(&o)).and_then(|i| i.logical_size) {
        crate::poner_pantalla(w, h);
    }
    let _ = std::fs::remove_file(crate::socket());
    let sock = UnixListener::bind(crate::socket()).expect("no se pudo crear el socket");
    let _ = sock.set_nonblocking(true);
    app.montar();
    let (mut lento, mut capas) = (Instant::now(), Instant::now());
    loop {
        if queue.dispatch_pending(&mut app).is_err() {
            break;
        }
        while let Ok((mut s, _)) = sock.accept() {
            let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(200)));
            let mut msg = String::new();
            let _ = (&mut s).take(200).read_to_string(&mut msg);
            app.orden(&msg);
        }
        if lento.elapsed().as_secs_f32() > 0.15 {
            lento = Instant::now();
            app.theme.refresh();
            app.mirar_vista();
        }
        if capas.elapsed().as_secs() >= 12 {
            capas = Instant::now();
            if app.panel.is_none() && tapado() {
                app.montar();
            }
        }
        let mut espera = app.tick();
        if app.panel.is_some() {
            espera = espera.min(0.08);
        }
        app.pintar_panel();
        app.pintar_apps();
        if conn.flush().is_err() {
            break;
        }
        let Some(guard) = queue.prepare_read() else { continue };
        let mut fds = [
            libc::pollfd { fd: guard.connection_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 },
            libc::pollfd { fd: sock.as_raw_fd(), events: libc::POLLIN, revents: 0 },
        ];
        let n = unsafe { libc::poll(fds.as_mut_ptr(), 2, (espera * 1000.0).ceil() as i32) };
        if n > 0 && fds[0].revents != 0 {
            if guard.read().is_err() {
                break;
            }
        }
    }
    let _ = std::fs::remove_file(crate::socket());
    std::process::exit(1);
}

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        self.piezas.retain(|p| &p.s.layer != layer);
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface, _: LayerSurfaceConfigure, _: u32) {
        if self.sombras.as_ref().is_some_and(|s| &s.layer == layer) {
            self.sombras.as_mut().unwrap().listo = true;
            self.sombras.as_mut().unwrap().prev.clear();
            self.pintar_sombras();
        } else if let Some(p) = self.panel.as_mut().filter(|p| &p.layer == layer) {
            p.listo = true;
        } else if let Some((s, _)) = self.apps.as_mut().filter(|a| &a.0.layer == layer) {
            s.listo = true;
        } else if let Some(p) = self.piezas.iter_mut().find(|p| &p.s.layer == layer) {
            p.s.listo = true;
            p.next = Instant::now();
        }
    }
}

impl PointerHandler for App {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, events: &[PointerEvent]) {
        use PointerEventKind::*;
        for e in events {
            let m = (e.position.0 as f32, e.position.1 as f32);
            if let Some((s, apps)) = &mut self.apps {
                if s.layer.wl_surface() == &e.surface {
                    apps.mouse = m;
                    let cerrar = match e.kind {
                        Press { button: 0x110, .. } => apps.clic(m.0, m.1),
                        Press { button: 0x111, .. } => true,
                        Axis { vertical, .. } if vertical.absolute != 0.0 => {
                            apps.rodar(vertical.absolute > 0.0);
                            false
                        }
                        _ => false,
                    };
                    if cerrar {
                        self.abrir_apps(false);
                    }
                    continue;
                }
            }
            if self.panel.as_ref().is_some_and(|p| p.layer.wl_surface() == &e.surface) {
                match e.kind {
                    Leave { .. } => self.ui.mouse = (-1.0, -1.0),
                    Press { button: 0x110, .. } if m.1 < panel::TITULO && self.ui.en(m.0, m.1).is_none() => self.panel_agarre = Some((self.panel_pos, m)),
                    Press { button: 0x110, .. } => {
                        self.ui.mouse = m;
                        self.clic_panel(m.0, m.1);
                    }
                    Release { button: 0x110, .. } => {
                        self.panel_agarre = None;
                        self.soltar_barra();
                        if self.pintando.take().is_some() {
                            let h = self.config.texto(self.ui.elegido, "color");
                            self.config.recordar(&h);
                        }
                    }
                    _ => {
                        self.ui.mouse = m;
                        self.deslizar(m.0);
                        self.colorear(m.0, m.1);
                        if let (Some((ancla, off)), Some(panel)) = (self.panel_agarre, &self.panel) {
                            let (w, h) = crate::pantalla();
                            let x = (ancla.0 as f32 + m.0 - off.0).round() as i32;
                            let y = (ancla.1 as f32 + m.1 - off.1).round() as i32;
                            self.panel_pos = (x.clamp(0, (w - panel.w).max(0)), y.clamp(0, (h - 52).max(0)));
                            panel.layer.set_margin(self.panel_pos.1, 0, 0, self.panel_pos.0);
                            panel.layer.commit();
                        }
                    }
                }
                continue;
            }
            let Some(i) = self.piezas.iter().position(|p| p.s.layer.wl_surface() == &e.surface) else { continue };
            let editando = self.panel.is_some();
            let id = self.piezas[i].info.id;
            if editando {
                match e.kind {
                    Press { button: 0x110, .. } => self.elegir(id),
                    Axis { vertical, .. } if id != "medusa" && vertical.absolute != 0.0 => {
                        let z = self.config.escala(id) - 0.1 * vertical.absolute.signum() as f32;
                        self.config.fijar(id, "escala", serde_json::json!((z.clamp(0.4, 2.5) * 20.0).round() / 20.0));
                        self.elegir(id);
                        self.rehacer(panel::info(id));
                        continue;
                    }
                    _ => {}
                }
            }
            let p = &mut self.piezas[i];
            p.next = p.next.min(Instant::now() + std::time::Duration::from_millis(15));
            // posición del cursor en la pantalla
            let origen = p.ancla.unwrap_or(p.pos);
            let abs = (origen.0 as f32 + m.0, origen.1 as f32 + m.1);
            match e.kind {
                Leave { .. } => p.mouse = None,
                Enter { .. } | Motion { .. } => {
                    p.mouse = Some(abs);
                    if let Some((_, z0, d0)) = self.talla.filter(|t| t.0 == id) {
                        let d = (abs.0 - p.pos.0 as f32).hypot(abs.1 - p.pos.1 as f32);
                        self.estirar(id, z0 * d / d0);
                        continue;
                    }
                    if let Some((_, off)) = self.arrastre.filter(|a| a.0 == id) {
                        let (w, h) = crate::pantalla();
                        let x = (abs.0 - off.0).round() as i32;
                        let y = (abs.1 - off.1).round() as i32;
                        p.pos = (x.clamp(-p.s.w / 2, w - p.s.w / 2), y.clamp(0, h - p.s.h / 3));
                        p.s.layer.set_margin(p.pos.1, 0, 0, p.pos.0);
                        p.s.layer.commit();
                    }
                }
                Press { button: 0x111, .. } => {
                    if !editando {
                        let w = p.s.w as f32;
                        p.widget.click(m.0, m.1, w, true);
                    }
                }
                Press { button: 0x110, .. } => {
                    p.ancla = Some(p.pos);
                    let abs = (p.pos.0 as f32 + m.0, p.pos.1 as f32 + m.1);
                    p.mouse = Some(abs);
                    p.xy = abs;
                    if editando && id != "medusa" && m.0 > p.s.w as f32 - 30.0 && m.1 > p.s.h as f32 - 30.0 {
                        self.talla = Some((id, self.config.escala(id), m.0.hypot(m.1).max(1.0)));
                    } else if editando && id != "medusa" {
                        self.arrastre = Some((id, m));
                    } else {
                        p.pressed = true;
                        if !editando {
                            let w = p.s.w as f32;
                            p.widget.click(m.0, m.1, w, false);
                        }
                    }
                }
                Release { button: 0x110, .. } => {
                    p.pressed = false;
                    p.ancla = None;
                    if self.talla.take().is_some() {
                        self.rehacer(panel::info(id));
                        continue;
                    }
                    if self.arrastre.take().is_some() {
                        let pos = p.pos;
                        self.config.mover(id, pos);
                        self.pintar_sombras();
                    }
                }
                _ => {}
            }
        }
    }
}

impl KeyboardHandler for App {
    fn enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32, _: &[u32], _: &[Keysym]) {}
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32) {}
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        self.tecla(&e);
    }
    fn repeat_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        self.tecla(&e);
    }
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, _: KeyEvent) {}
    fn update_modifiers(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, _: Modifiers, _: RawModifiers, _: u32) {}
}
impl WindowHandler for App {
    fn request_close(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &Window) {
        self.hueco = None;
        let _ = std::fs::write(crate::home(".cache/ascii-desk/vista.json"), "{\"medusa\":true,\"vacio\":false}");
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &Window, cfg: WindowConfigure, _: u32) {
        let Some((win, pool)) = &mut self.hueco else { return };
        let w = cfg.new_size.0.map_or(900, |v| v.get()) as i32;
        let h = cfg.new_size.1.map_or(700, |v| v.get()) as i32;
        if let Ok((buffer, mem)) = pool.create_buffer(w, h, w * 4, wl_shm::Format::Argb8888) {
            mem.fill(0);
            let s = win.wl_surface();
            if buffer.attach_to(s).is_ok() {
                s.damage_buffer(0, 0, w, h);
                win.commit();
            }
        }
    }
}

impl CompositorHandler for App {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}
impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}
impl SeatHandler for App {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, cap: Capability) {
        if cap == Capability::Keyboard && self.keyboard.is_none() {
            self.keyboard = self.seats.get_keyboard(qh, &seat, None).ok();
        }
        if cap == Capability::Pointer && self.pointer.is_none() {
            self.pointer = self.seats.get_pointer(qh, &seat).ok();
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, cap: Capability) {
        if cap == Capability::Pointer {
            if let Some(p) = self.pointer.take() {
                p.release();
            }
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}
impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}
delegate_compositor!(App);
delegate_output!(App);
delegate_shm!(App);
delegate_seat!(App);
delegate_pointer!(App);
delegate_keyboard!(App);
delegate_layer!(App);
delegate_xdg_shell!(App);
delegate_xdg_window!(App);
delegate_registry!(App);
impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}
