//! Azar sencillo y lecturas del sistema.
use std::cell::Cell;

thread_local!(static SEED: Cell<u64> = Cell::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7) | 1));

/// número entre 0 y 1
pub fn rnd() -> f32 {
    SEED.with(|s| {
        let mut x = s.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        s.set(x);
        (x >> 40) as f32 / (1u64 << 24) as f32
    })
}
pub fn entre(a: f32, b: f32) -> f32 {
    a + (b - a) * rnd()
}
pub fn pick(s: &str) -> char {
    let v: Vec<char> = s.chars().collect();
    v[(rnd() * v.len() as f32) as usize % v.len()]
}
pub fn rd(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}
/// (memoria usada 0-1, disco usado 0-1)
pub fn ram_disco() -> (f32, f32) {
    let m = rd("/proc/meminfo");
    let get = |k: &str| m.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|x| x.parse::<f32>().ok()).unwrap_or(1.0);
    let ram = 1.0 - get("MemAvailable:") / get("MemTotal:");
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    let disco = if unsafe { libc::statvfs(c"/home".as_ptr(), &mut s) } == 0 && s.f_blocks > 0 { 1.0 - s.f_bavail as f32 / s.f_blocks as f32 } else { 0.0 };
    (ram, disco)
}
