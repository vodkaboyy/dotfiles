use super::{Ctx, Widget};
use crate::draw::{Canvas, mezcla};

const DIG: [[&str; 5]; 11] = [
    ["█████", "█   █", "█   █", "█   █", "█████"],
    ["  ██ ", "   █ ", "   █ ", "   █ ", "  ███"],
    ["█████", "    █", "█████", "█    ", "█████"],
    ["█████", "    █", " ████", "    █", "█████"],
    ["█   █", "█   █", "█████", "    █", "    █"],
    ["█████", "█    ", "█████", "    █", "█████"],
    ["█████", "█    ", "█████", "█   █", "█████"],
    ["█████", "    █", "   █ ", "  █  ", "  █  "],
    ["█████", "█   █", "█████", "█   █", "█████"],
    ["█████", "█   █", "█████", "    █", "█████"],
    ["   ", " ▪ ", "   ", " ▪ ", "   "],
];
const DIAS: [&str; 7] = ["DOMINGO", "LUNES", "MARTES", "MIÉRCOLES", "JUEVES", "VIERNES", "SÁBADO"];
const MES: [&str; 12] = ["ENERO", "FEBRERO", "MARZO", "ABRIL", "MAYO", "JUNIO", "JULIO", "AGOSTO", "SEPTIEMBRE", "OCTUBRE", "NOVIEMBRE", "DICIEMBRE"];

/// Dibuja líneas de bloques apartando los que quedan junto al cursor.
pub fn empuja(c: &mut Canvas, cx: &Ctx, ox: i32, oy: i32, lineas: &[String], rad: f32, fz: f32, color: impl Fn(i32, i32, char, f32) -> [u8; 3]) {
    let (mx, my) = (cx.mx / c.cw as f32, cx.my / c.ch as f32);
    for (y, l) in lineas.iter().enumerate() {
        for (x, ch) in l.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let (px, py) = (ox + x as i32, oy + y as i32);
            let (dx, dy) = (px as f32 - mx, (py as f32 - my) * 2.0);
            let d = dx.hypot(dy) + 0.01;
            let q = cx.k * (-(d / rad).powi(2)).exp();
            let a = (px as f32 + dx / d * q * fz).round() as i32;
            let b = (py as f32 + dy / d * q * fz / 2.0).round() as i32;
            c.cell(a, b, ch, color(x as i32, y as i32, ch, q), false);
        }
    }
}

pub struct Clock;

impl Widget for Clock {
    fn draw(&mut self, c: &mut Canvas, cx: &Ctx) -> f32 {
        let (tm, frac) = unsafe {
            let mut ts: libc::timespec = std::mem::zeroed();
            libc::clock_gettime(libc::CLOCK_REALTIME, &mut ts);
            let mut tm: libc::tm = std::mem::zeroed();
            libc::localtime_r(&ts.tv_sec, &mut tm);
            (tm, ts.tv_nsec as f32 / 1e9)
        };
        let idx: Vec<usize> = format!("{:02}:{:02}", tm.tm_hour, tm.tm_min).chars().map(|ch| ch.to_digit(10).map(|d| d as usize).unwrap_or(10)).collect();
        let lineas: Vec<String> = (0..5).map(|r| idx.iter().map(|&i| DIG[i][r]).collect::<Vec<_>>().join("  ")).collect();
        let p = cx.pal;
        let ac = p.acc(0, 1.15);
        empuja(c, cx, 0, 0, &lineas, 6.5, 3.2, |_, y, _, q| mezcla(p.tint(250 - y * 24), ac, q * 1.5));
        let fecha = format!("{} {} DE {} · {}", DIAS[tm.tm_wday as usize], tm.tm_mday, MES[tm.tm_mon as usize], tm.tm_year + 1900);
        c.text(0, 6, &fecha, p.tint(205), false);
        let k = (tm.tm_sec.min(59) as f32 / 59.0 * 33.0).round() as i32;
        c.text(0, 7, &"━".repeat(k as usize), p.acc(0, 1.0), false);
        c.text(k, 7, &"─".repeat((33 - k) as usize), p.tint(70), false);
        if cx.k > 0.0 { 0.035 } else { 1.02 - frac }
    }
}
