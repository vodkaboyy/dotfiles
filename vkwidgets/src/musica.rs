//! Lo que está sonando (playerctl) y la letra sincronizada (lrclib.net), en un hilo aparte.
use std::{process::Command, sync::{Arc, Mutex, OnceLock}, time::{Duration, Instant}};

#[derive(Clone)]
pub struct Track {
    pub sonando: bool,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub len: f64,
    pub pos: f64,
    pub art: String,
    pub t: Instant,
}

#[derive(Clone, Default)]
pub struct Estado {
    pub track: Option<Track>,
    pub letra: Arc<Vec<(f64, String)>>,
    pub buscada: bool,
    pub volumen: f32,
    key: String,
}

fn run(cmd: &str, args: &[&str]) -> String {
    Command::new("timeout").arg("9").arg(cmd).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

fn ahora() -> Option<Track> {
    const F: &str = "{{status}}\t{{artist}}\t{{title}}\t{{mpris:length}}\t{{position}}\t{{mpris:artUrl}}\t{{album}}";
    let mut players = vec!["spotify".to_string()];
    players.extend(run("playerctl", &["-l"]).lines().filter(|x| *x != "spotify" && !x.contains("plasma")).map(String::from));
    let mut best = None;
    for p in players {
        let s = run("playerctl", &["-p", &p, "metadata", "--format", F]);
        let v: Vec<&str> = s.split('\t').collect();
        if v.len() < 6 || v[2].is_empty() {
            continue;
        }
        let n = |s: &str| s.parse::<f64>().unwrap_or(0.0) / 1e6;
        let t = Track { sonando: v[0] == "Playing", artist: v[1].into(), title: v[2].into(), len: n(v[3]), pos: n(v[4]), art: v[5].into(), album: v.get(6).unwrap_or(&"").to_string(), t: Instant::now() };
        if t.sonando {
            return Some(t);
        }
        best = best.or(Some(t));
    }
    best
}

pub fn cache(nombre: &str, ext: &str) -> std::path::PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    nombre.hash(&mut h);
    let d = crate::home(".cache/vkwidgets");
    let _ = std::fs::create_dir_all(&d);
    d.join(format!("{:016x}.{ext}", h.finish()))
}

fn curl(url: &str, q: &[(&str, &str)]) -> Option<serde_json::Value> {
    let mut args = vec!["-sf".to_string(), "--max-time".into(), "8".into(), "-A".into(), "vkwidgets/0.1".into(), "-G".into(), url.into()];
    for (k, v) in q {
        args.push("--data-urlencode".into());
        args.push(format!("{k}={v}"));
    }
    serde_json::from_slice(&Command::new("curl").args(args).output().ok()?.stdout).ok()
}

fn parse(s: &str) -> Vec<(f64, String)> {
    let mut o = vec![];
    for l in s.lines() {
        let mut resto = l.trim();
        let mut tiempos = vec![];
        while let Some(r) = resto.strip_prefix('[') {
            let Some((dentro, sigue)) = r.split_once(']') else { break };
            if let Some((m, seg)) = dentro.split_once(':') {
                if let (Ok(m), Ok(seg)) = (m.parse::<f64>(), seg.parse::<f64>()) {
                    tiempos.push(m * 60.0 + seg);
                }
            }
            resto = sigue.trim_start();
        }
        for t in tiempos {
            o.push((t, resto.trim().to_string()));
        }
    }
    o.sort_by(|a, b| a.0.total_cmp(&b.0));
    o
}

fn buscar(t: &Track) -> Vec<(f64, String)> {
    let f = cache(&format!("{}|{}", t.artist, t.title), "lrc");
    if let Ok(s) = std::fs::read_to_string(&f) {
        return parse(&s);
    }
    // quitar "- Remastered", "(feat. ...)" y parecidos
    let mut titulo = t.title.clone();
    let bajo = titulo.to_lowercase();
    for (i, ch) in bajo.char_indices() {
        if "-([".contains(ch) && ["remaster", "feat", "ft.", "live", "version", "versión", "edit"].iter().any(|w| bajo[i..].contains(w)) && titulo.is_char_boundary(i) && i > 0 {
            titulo = titulo[..i].trim().to_string();
            break;
        }
    }
    let primero = t.artist.split(',').next().unwrap_or("").to_string();
    let dur = format!("{:.0}", t.len);
    let synced = |v: &serde_json::Value| v["syncedLyrics"].as_str().filter(|s| !s.is_empty()).map(String::from);
    let api = "https://lrclib.net/api/";
    let lista = |q: &[(&str, &str)], tol: f64, mismo: bool| {
        curl(&format!("{api}search"), q)?.as_array()?.iter().find(|x| (x["duration"].as_f64().unwrap_or(0.0) - t.len).abs() < tol && (!mismo || x["artistName"].as_str().unwrap_or("").to_lowercase().contains(&primero.to_lowercase().chars().take(6).collect::<String>()))).and_then(synced)
    };
    let txt = curl(&format!("{api}get"), &[("artist_name", &t.artist), ("track_name", &t.title), ("album_name", &t.album), ("duration", &dur)])
        .as_ref()
        .and_then(synced)
        .or_else(|| curl(&format!("{api}get"), &[("artist_name", &t.artist), ("track_name", &titulo)]).as_ref().and_then(synced))
        .or_else(|| lista(&[("track_name", &titulo), ("artist_name", &primero)], 6.0, false))
        .or_else(|| lista(&[("q", &format!("{primero} {titulo}"))], 4.0, true));
    if let Some(s) = &txt {
        let _ = std::fs::write(&f, s);
    }
    parse(&txt.unwrap_or_default())
}

pub fn estado() -> Estado {
    static E: OnceLock<Arc<Mutex<Estado>>> = OnceLock::new();
    let e = E.get_or_init(|| {
        let e = Arc::new(Mutex::new(Estado { volumen: 0.6, ..Default::default() }));
        let h = e.clone();
        std::thread::spawn(move || {
            for n in 0u64.. {
                // si hace rato que nadie pregunta, no se consulta nada
                if Arc::strong_count(&h) > 1 && PIDEN.lock().map(|t| t.elapsed() < Duration::from_secs(5)).unwrap_or(true) {
                    let t = ahora();
                    let key = t.as_ref().map(|t| format!("{}|{}", t.artist, t.title)).unwrap_or_default();
                    let vol = (n % 2 == 0).then(|| run("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]).split_whitespace().nth(1).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.6).min(1.0));
                    let cambia = {
                        let mut s = h.lock().unwrap();
                        s.track = t.clone();
                        if let Some(v) = vol {
                            s.volumen = v;
                        }
                        let c = key != s.key;
                        if c {
                            s.key = key.clone();
                            s.letra = Default::default();
                            s.buscada = false;
                        }
                        c
                    };
                    if let (true, Some(t)) = (cambia, t) {
                        let l = buscar(&t);
                        let mut s = h.lock().unwrap();
                        s.letra = Arc::new(l);
                        s.buscada = true;
                    }
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        });
        e
    });
    *PIDEN.lock().unwrap() = Instant::now();
    e.lock().unwrap().clone()
}

static PIDEN: std::sync::LazyLock<Mutex<Instant>> = std::sync::LazyLock::new(|| Mutex::new(Instant::now()));
