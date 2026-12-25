//! The egg of the first launch, its lamp, and the app icon made from them.

use crate::canvas::{Canvas, Rgba, color};
use crate::egg::Egg;

/// The cracked egg with someone inside: the app icon and the last stage before hatching.
const PEEK: [&str; 16] = [
    "......wwww......",
    ".....wwwwww.....",
    "....wwwwwwww....",
    "...wwwyywwwww...",
    "...wwyyywwwww...",
    "..wwwwywwwwyww..",
    "..w.www.www.ww..",
    "..kkkkkkkkkkkk..",
    "..kkyykkkkyykk..",
    "..kkyykkkkyykk..",
    "..kkkkkkkkkkkk..",
    "..ww.www.www.w..",
    "..wwwwwwwwwwww..",
    "...wwywwwwyww...",
    "...sswwwwwwss...",
    ".....ssssss.....",
];
/// The same in one tone for the menu bar.
const MARK: [&str; 16] = [
    "......kkkk......",
    ".....kkkkkk.....",
    "....kkkkkkkk....",
    "...kkkkkkkkkk...",
    "...kkkkkkkkkk...",
    "..kkkkkkkkkkkk..",
    "..k.kkk.kkk.kk..",
    "................",
    "....kk....kk....",
    "....kk....kk....",
    "................",
    "..kk.kkk.kkk.k..",
    "..kkkkkkkkkkkk..",
    "...kkkkkkkkkk...",
    "...kkkkkkkkkk...",
    ".....kkkkkk.....",
];
/// What the shell looks like where the gap will be.
const WHOLE: [&str; 6] = ["..wwwwwwwwwwww..", "..wwwwwwwwwwww..", "..wwwwyywwwwww..", "..wwwwywwwwwww..", "..wwwwwwwwwwyw..", "..wwwwwwwwwwww.."];

pub const NEST: (i32, i32) = (70, 60);
pub const LAMP: (i32, i32) = (22, 26);
pub const LIGHT: (i32, i32) = (44, 64);
/// From the top of the held lamp's canvas to the cursor.
pub const GRIP: i32 = 10;

pub fn nest_canvas() -> Canvas {
    Canvas::new(NEST.0, NEST.1, NEST.0 / 2, NEST.1 - 4)
}

pub fn lamp_canvas() -> Canvas {
    Canvas::new(LAMP.0, LAMP.1, LAMP.0 / 2, LAMP.1 - 1)
}

pub fn light_canvas() -> Canvas {
    Canvas::new(LIGHT.0, LIGHT.1, LIGHT.0 / 2, GRIP)
}

pub fn egg(c: &mut Canvas, e: &Egg) {
    c.clear();
    let stage = e.stage();
    for (j, row) in PEEK.iter().enumerate() {
        let row = if stage < 3 && (6..12).contains(&j) { WHOLE[j - 6] } else { row };
        let v = 15 - j as i32;
        // It rocks on its bottom.
        c.sprite(-8 + e.lean() * (v + 3) / 6, v, &[row]);
    }
    if stage == 1 || stage == 2 {
        for x in if stage == 1 { 6..11 } else { 2..14 } {
            let v = 7 + (x / 2) % 2;
            c.rect(-8 + x + e.lean() * (v + 3) / 6, v, 1, 1, 'N');
        }
    }
    c.outline();
    if e.lit {
        // Warm air.
        for (i, u) in [-6, 0, 6].into_iter().enumerate() {
            let k = (e.t * 9.0) as i32 + i as i32 * 4;
            let v = 19 + k % 12;
            c.rect(u + (k / 3) % 2, v, 1, 2, if k % 12 < 8 { 'y' } else { 'w' });
        }
    }
}

/// The shell flies apart; `t` is since hatching.
pub fn shards(c: &mut Canvas, t: f64) {
    c.clear();
    let (x, y) = ((t * 26.0) as i32, (t * 62.0 - t * t * 75.0) as i32);
    c.sprite(-8 + x, 10 + y, &PEEK[..7]);
    let low: Vec<(&str, &str)> = PEEK[11..].iter().map(|r| r.split_at(8)).collect();
    let (l, r): (Vec<&str>, Vec<&str>) = low.into_iter().unzip();
    let d = ((t * 40.0) as i32).min(14);
    c.sprite(-8 - d, 0, &l);
    c.sprite(d, 0, &r);
    c.outline();
}

/// Next to the egg, switched off and waiting.
pub fn lamp(c: &mut Canvas) {
    c.clear();
    c.sprite(
        -8,
        0,
        &[
            "....rrrr........",
            "...rrrrrr.......",
            "..rrwrrrrrSSS...",
            ".rrwrrrrrr..SS..",
            "rrrrrrrrrrr..SS.",
            "RRRRRRRRRRR...S.",
            "...ssss.......S.",
            "....ss........S.",
            ".............SS.",
            ".............S..",
            "............SS..",
            "............S...",
            "...........SS...",
            "...........SS...",
            ".......dddddddd.",
            "......dddddddddd",
        ],
    );
    c.outline();
}

/// At the cursor: the shade and a cone of light under it.
pub fn light(c: &mut Canvas, on_egg: bool) {
    c.clear();
    c.sprite(-6, -4, &[".....dd.....", ".....SS.....", "....rrrr....", "...rrrrrr...", "..rrwrrrrr..", ".rrwrrrrrrr.", "rrrrrrrrrrrr", "RRRRRRRRRRRR"]);
    c.rect(-2, -6, 4, 2, 'y');
    c.outline();
    let glow: Rgba = if on_egg { [92, 66, 16, 96] } else { [62, 46, 12, 66] };
    for d in 0..46 {
        let half = 4 + d / 4;
        for u in -half..half {
            let (x, y) = (LIGHT.0 / 2 + u, GRIP - 1 + 7 + d);
            if x >= 0 && x < c.w && y < c.h && c.px[(y * c.w + x) as usize][3] == 0 {
                c.raw(u, -7 - d, glow);
            }
        }
    }
}

/// The app icon, `n` pixels square, on a rounded plate with the usual margins.
pub fn icon(n: i32) -> Vec<Rgba> {
    let (margin, radius) = (n as f64 * 100.0 / 1024.0, n as f64 * 185.0 / 1024.0);
    let cell = n * 40 / 1024;
    let from = (n - 16 * cell) / 2;
    let plate = [132u8, 89, 207];
    let mut out = Vec::with_capacity((n * n) as usize);
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x - from).div_euclid(cell), (y - from).div_euclid(cell));
            let inside = (0..16).contains(&u) && (0..16).contains(&v);
            let ink = if inside { color(PEEK[v as usize].as_bytes()[u as usize] as char) } else { None };
            out.push(ink.unwrap_or_else(|| {
                // Distance to the rounded edge gives a smooth border.
                let mid = n as f64 / 2.0;
                let half = mid - margin - radius;
                let q = |a: i32| ((a as f64 + 0.5 - mid).abs() - half).max(0.0);
                let a = (radius - q(x).hypot(q(y)) + 0.5).clamp(0.0, 1.0);
                let p = |k: usize| (plate[k] as f64 * a).round() as u8;
                [p(0), p(1), p(2), (a * 255.0).round() as u8]
            }));
        }
    }
    out
}

/// The menu bar icon: only alpha matters, macOS tints it.
pub fn mark(zoom: i32) -> (i32, i32, Vec<Rgba>) {
    let n = 16 * zoom;
    let at = |x: i32, y: i32| MARK[(y / zoom) as usize].as_bytes()[(x / zoom) as usize] == b'k';
    (n, n, (0..n * n).map(|i| if at(i % n, i / n) { [0, 0, 0, 255] } else { [0; 4] }).collect())
}
