//! Art for the scenes that nod to popular games. They play with familiar mechanics only:
//! every creature, prop and colour here is our own, with no characters, logos or names.

use super::{Eyes, Pose, sq, wave};
use crate::bits::Bit;
use crate::canvas::Canvas;
use std::f64::consts::{PI, TAU};

/// Seconds between the pads of the obstacle course.
const STEP: f64 = 1.2;
/// Seconds between cacti.
const RUN: f64 = 1.6;
/// The loot strip stops here.
pub const STOP: f64 = 5.6;

/// How high the runner is; it clears a cactus at the middle of the cycle.
fn leap(t: f64) -> i32 {
    let k = ((t / RUN).fract() - 0.3) / 0.4;
    if (0.0..1.0).contains(&k) { ((k * PI).sin() * 18.0) as i32 } else { 0 }
}

fn bounce(t: f64, every: f64, h: f64) -> i32 {
    (((t / every).fract() * PI).sin() * h).round() as i32
}

pub(super) fn pose(b: Bit, o: &mut Pose, t: f64) {
    use Bit::*;
    use Eyes::*;
    match b {
        PunchTree => {
            o.look = (2, 0);
            if t < 4.8 {
                (o.arm_r, o.eyes) = (1 + 4 * sq(t, 3.0), Focus);
            } else if t < 6.0 {
                (o.arm_r, o.eyes, o.look) = (2, Wide, (2, 2));
            } else {
                (o.arm_l, o.arm_r, o.eyes) = (7, 7, Happy);
            }
        }
        Hiss => {
            o.look = (2, 0);
            if t < 1.5 {
                o.look = (-2, 0);
            } else if t < 4.4 {
                (o.arm_l, o.arm_r, o.eyes) = (6 + sq(t, 6.0), 7 - sq(t, 6.0), Wide);
            } else {
                (o.squash, o.eyes) = ((t < 4.8) as i32 * 4, Happy);
                o.arm_l = 6 * sq(t, 2.0);
            }
        }
        Obby => {
            o.lift = 5 + bounce(t, STEP, 12.0);
            (o.arm_l, o.arm_r) = if o.lift > 9 { (7, 7) } else { (2, 2) };
            o.look = (2, -1);
            o.eyes = if t > 7.0 { Happy } else { Focus };
        }
        QuickFort => {
            if t < 3.4 {
                (o.arm_l, o.arm_r) = (7 * sq(t, 2.5), 7 - 7 * sq(t, 2.5));
                (o.lift, o.eyes) = (2 * sq(t, 2.5), Focus);
            } else {
                // A victory dance of our own: hips one way, paws the other.
                (o.arm_l, o.arm_r) = (1 + 5 * sq(t, 1.5), 6 - 5 * sq(t, 1.5));
                (o.squash, o.eyes) = (2 * sq(t, 3.0), Happy);
                o.look = (wave(t, 1.5, 2.0), 0);
            }
        }
        SupplyDrop => {
            o.look = (2, if t < 4.0 { 2 } else { -1 });
            o.eyes = if t > 5.5 { Happy } else { Wide };
            o.arm_r = if t < 4.0 { 6 + sq(t, 2.0) } else if t < 5.5 { 2 * sq(t, 3.0) } else { 7 };
            o.arm_l = if t > 5.5 { 7 } else { 0 };
        }
        Defuse => {
            o.look = (2, -2);
            if t < 7.0 {
                (o.squash, o.arm_r, o.eyes) = (2, sq(t, 2.0), if t > 5.0 { Wide } else { Focus });
            } else {
                (o.arm_l, o.arm_r, o.eyes) = (7, 7, Happy);
                o.lift = bounce(t, 0.5, 3.0);
            }
        }
        LootSpin => {
            o.look = (0, 2);
            if t > STOP {
                (o.arm_l, o.arm_r, o.eyes, o.mouth) = (7, 7, Happy, true);
                o.lift = bounce(t, 0.4, 3.0);
            } else {
                (o.arm_l, o.arm_r, o.eyes) = (3, 3, Wide);
            }
        }
        BigButton => {
            if t < 1.4 {
                (o.arm_r, o.look, o.eyes) = (8, (2, -1), Focus);
            } else if t < 2.0 {
                (o.arm_r, o.squash, o.look) = (0, 2, (2, -1));
            } else {
                o.look = (if sq(t, 0.7) == 1 { 2 } else { -2 }, 0);
                o.eyes = Wide;
                (o.arm_l, o.arm_r) = (4 * sq(t, 0.7), 4 - 4 * sq(t, 0.7));
            }
        }
        FallingBlocks => {
            let win = (4.6..5.6).contains(&t) || t > 8.0;
            (o.arm_l, o.arm_r) = if win { (7, 7) } else { (sq(t, 3.0), 1 - sq(t, 3.0)) };
            o.look = (2, 1);
            o.eyes = if win { Happy } else { Focus };
        }
        DotChase => {
            o.legs = if sq(t, 4.0) == 1 { [2, 0, 0, 2] } else { [0, 2, 2, 0] };
            o.mouth = sq(t, 4.0) == 1;
            o.look = (if t < 5.0 && t % 2.0 < 0.5 { -2 } else { 2 }, 0);
            o.eyes = if t > 5.0 { Happy } else { Wide };
        }
        CoinBlock => {
            if t < 4.0 {
                o.lift = bounce(t, 1.0, 12.0);
                (o.arm_l, o.arm_r) = if o.lift > 5 { (1, 8) } else { (0, 2) };
                o.look = (0, 2);
            } else {
                (o.arm_l, o.arm_r, o.eyes) = (6, 6, Happy);
            }
        }
        Capsule => {
            o.look = (2, -1);
            o.arm_r = if t < 1.0 { 5 + sq(t, 2.0) } else if t < 1.3 { 8 } else { 2 };
            o.eyes = if t > 5.4 { Happy } else { Focus };
            if t > 5.4 {
                (o.arm_l, o.arm_r) = (7, 7);
            }
        }
        Chest => {
            if t < 3.2 {
                (o.look, o.arm_r) = ((2, -1), if t < 2.0 { 1 + sq(t, 3.0) } else { 2 });
                o.eyes = if t < 2.0 { Focus } else { Wide };
            } else {
                (o.arm_l, o.arm_r, o.eyes, o.look) = (8, 8, Happy, (0, 2));
            }
        }
        Portals => {
            let k = (t * 1.4).fract();
            o.look = (2, if k < 0.35 { 2 } else if k < 0.7 { 0 } else { -2 });
            o.eyes = if t > 6.0 { Happy } else { Wide };
            o.arm_r = if t > 6.0 { 6 } else { 0 };
        }
        SnakeGame => {
            (o.sit, o.look) = (1, (0, 2));
            (o.arm_l, o.arm_r) = (sq(t, 2.0), 1 - sq(t, 2.0));
            o.eyes = if t > 6.8 { Happy } else { Focus };
        }
        CactusRun => {
            o.lift = leap(t);
            o.legs = if o.lift > 0 { [1, 0, 1, 0] } else if sq(t, 5.0) == 1 { [2, 0, 0, 2] } else { [0, 2, 2, 0] };
            (o.arm_l, o.arm_r) = if o.lift > 0 { (6, 6) } else { (1, 2) };
            o.look = (2, 0);
        }
        Bonfire => {
            (o.sit, o.look) = (1, (2, 0));
            o.arm_r = if t % 4.0 < 2.0 { 3 } else { 1 };
            o.eyes = if t > 5.0 { Closed } else { Sleepy };
        }
        LevelUp => {
            if t < 3.4 {
                (o.arm_l, o.arm_r) = (1 + 5 * sq(t, 2.0), 6 - 5 * sq(t, 2.0));
                (o.squash, o.look, o.eyes) = (sq(t, 4.0), (0, 2), Focus);
            } else {
                o.lift = (((t - 3.4) * 14.0) as i32).min(8) - (((t - 5.6) * 14.0) as i32).clamp(0, 8);
                (o.arm_l, o.arm_r, o.eyes) = (8, 8, Happy);
            }
        }
        _ => {}
    }
}

/// A cube with a lit top and a shaded side.
fn cube(c: &mut Canvas, u: i32, v: i32, n: i32, [light, mid, dark]: [char; 3]) {
    c.rect(u, v, n, n, mid);
    c.rect(u, v + n - 2, n, 2, light);
    c.rect(u, v, 1, n - 2, dark);
    c.rect(u + n / 2, v + n / 3, 2, 1, dark);
    c.rect(u + 2, v + n / 2 + 1, 1, 1, light);
}

const WOOD: [char; 3] = ['t', 'n', 'N'];

fn planks(c: &mut Canvas, u: i32, v: i32, w: i32, h: i32) {
    for j in 0..h {
        c.rect(u, v + j, w, 1, if j % 4 == 3 { 'N' } else if j % 4 == 2 { 't' } else { 'n' });
    }
    for (x, y) in [(1, 1), (w - 2, 1), (1, h - 2), (w - 2, h - 2)] {
        c.rect(u + x, v + y, 1, 1, 'k');
    }
}

/// A digit three by five.
fn digit(c: &mut Canvas, u: i32, v: i32, n: usize, ch: char) {
    const FONT: [[u8; 5]; 10] = [
        [7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 3, 1, 7], [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 2, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7],
    ];
    for (j, row) in FONT[n % 10].iter().enumerate() {
        for i in 0..3 {
            if row >> (2 - i) & 1 == 1 {
                c.rect(u + i, v + 4 - j as i32, 1, 1, ch);
            }
        }
    }
}

const TREASURE: [&[&str]; 5] = [
    &["..yy..", ".ykyr.", ".yyyy.", "yyyyy.", ".yyy.."],
    &[".cccc.", "cwcccc", ".cccB.", "..cB..", "..B..."],
    &["nnn...", "nnn...", "nnnnn.", "NNNNN."],
    &["....ss", "...ss.", "n.ss..", ".ns...", "n.n..."],
    &["..yy..", "yyyyyy", ".yYYy.", ".y..y."],
];

pub(super) fn back(c: &mut Canvas, b: Bit, o: &Pose, t: f64) {
    match b {
        Bit::PunchTree => {
            // The trunk is chopped through, and the crown stays where it was.
            cube(c, 15, 0, 9, WOOD);
            cube(c, 15, 18, 9, WOOD);
            for (u, v, n) in [(6, 26, 9), (15, 26, 9), (24, 26, 9), (10, 35, 9), (19, 35, 9)] {
                cube(c, u, v, n, ['g', 'g', 'G']);
                c.rect(u + 5, v + 2, 2, 2, 'G');
            }
        }
        Bit::Obby => {
            // The floor is hot; the pads come one per hop.
            c.rect(-46, 0, 92, 2, 'r');
            for i in 0..12 {
                c.rect(-46 + 8 * i, 1 + (sq(t + i as f64 * 0.31, 1.0)), 3, 1, 'o');
            }
            for k in -2..10 {
                let u = (24.0 * (k as f64 - t / STEP)).round() as i32;
                if (-36..=36).contains(&u) {
                    let ch = ['b', 'g', 'y', 'p', 'm'][(k + 5) as usize % 5];
                    c.rect(u - 8, 2, 16, 3, ch);
                    c.rect(u - 8, 5, 16, 1, 'w');
                }
            }
        }
        Bit::QuickFort => {
            if t > 0.5 {
                planks(c, 16, 0, 5, 26);
            }
            if t > 1.2 {
                planks(c, -21, 0, 5, 26);
            }
            for i in 0..24 {
                if (i < 12 && t > 1.9) || (i >= 12 && t > 2.6) {
                    let h = if i < 12 { i } else { 23 - i };
                    c.rect(-24 + 2 * i, 26 + h, 2, 3, if i % 3 == 0 { 'N' } else { 'n' });
                    c.rect(-24 + 2 * i, 28 + h, 2, 1, 't');
                }
            }
            if t > 3.3 {
                c.rect(-1, 40, 1, 12, 'S');
                c.sprite(0, 47, if sq(t, 2.0) == 1 { &["bbbbb.", "bbbbbb", "bbbbb."] } else { &["bbbbbb", "bbbbb.", "bbbbbb"] });
            }
        }
        Bit::DotChase => {
            // A grumpy blob that turns shy after the big dot.
            let shy = t > 5.0;
            let u = if shy { -24 - ((t - 5.0) * 9.0) as i32 } else { -38 + (t * 2.8) as i32 };
            if u > -47 {
                let v = 1 + sq(t, 2.0);
                let ch = if shy { 'c' } else { 'p' };
                c.sprite(u - 1, v, &["...xx....", ".xxxxxxx.", "xxxxxxxxx", "xxxxxxxxx", "xxxxxxxxx", ".xxxxxxx."].map(|r| r.replace('x', &ch.to_string())).each_ref().map(|s| s.as_str()));
                let d = if shy { 0 } else { 2 };
                for k in [1, 5] {
                    c.rect(u + k, v + 2, 2, 2, 'w');
                    c.rect(u + k + d / 2, v + 2, 1, 1, 'k');
                }
                if !shy {
                    c.rect(u, v + 4, 2, 1, 'P');
                    c.rect(u + 5, v + 4, 2, 1, 'P');
                }
            }
        }
        Bit::LevelUp if t > 3.4 && t < 6.6 => {
            // Columns of light around the hero.
            for (i, u) in [-17, -12, 11, 16].into_iter().enumerate() {
                let h = 12 + 8 * ((i as i32 + sq(t, 4.0)) % 2);
                c.rect(u, 0, 2, h, if i % 2 == 0 { 'y' } else { 'w' });
            }
        }
        Bit::Chest if t > 3.4 => {
            // Rays around the find.
            let top = o.top() + 9;
            for i in 0..8 {
                let a = i as f64 / 8.0 * TAU + t * 0.6;
                let at = |r: f64| ((a.cos() * r) as i32, top + (a.sin() * r) as i32);
                let ((u0, v0), (u1, v1)) = (at(8.0), at(12.0 + 2.0 * sq(t, 3.0) as f64));
                c.line(u0, v0, u1, v1, 'y');
            }
        }
        _ => {}
    }
}

pub(super) fn front(c: &mut Canvas, b: Bit, o: &Pose, t: f64) {
    use Bit::*;
    let (base, top) = (o.base(), o.top());
    let (hu, hv) = o.hand(true);
    let (lu, lv) = o.hand(false);
    match b {
        PunchTree => {
            if t < 4.8 {
                cube(c, 15, 9, 9, WOOD);
                // Cracks spread from the middle.
                let n = (t / 1.2) as usize;
                for (u0, v0, u1, v1) in [(19, 13, 17, 15), (19, 13, 22, 12), (19, 13, 20, 10), (17, 15, 16, 12), (22, 12, 22, 16)].into_iter().take(n * 5 / 3 + 1) {
                    c.line(u0, v0, u1, v1, 'k');
                }
                c.rect(hu, hv, 3, 3, 'q');
            } else {
                let k = ((t - 4.8) / 1.2).min(1.0);
                let u = 17.0 - 20.0 * k;
                let v = 11.0 + (top as f64 - 8.0) * k + (k * PI).sin() * 6.0;
                cube(c, u as i32, v as i32 + (k >= 1.0) as i32 * sq(t, 1.5), 6, WOOD);
            }
        }
        Hiss if t < 4.4 => {
            // A round cactus with a lit fuse and very good intentions.
            let u = (38.0 - t * 8.0).max(17.0) as i32;
            let hot = t > 2.8 && sq(t, 5.0) == 1;
            let (g, d) = if hot { ('w', 's') } else { ('g', 'G') };
            let v = if t < 2.7 { sq(t, 3.0) } else { 0 };
            for (j, w) in [6, 8, 10, 10, 10, 10, 8, 6].into_iter().enumerate() {
                c.rect(u + 5 - w / 2, v + j as i32, w, 1, g);
            }
            for x in [2, 7] {
                c.rect(u + x, v + 1, 1, 6, d);
            }
            c.rect(u + 3, v + 4, 1, 2, 'k');
            c.rect(u + 6, v + 4, 1, 2, 'k');
            c.rect(u + 4, v + 2, 2, 1, 'k');
            c.line(u + 5, v + 8, u + 7, v + 11, 'N');
            c.rect(u + 7, v + 11, 2, 2, if sq(t, 6.0) == 1 { 'y' } else { 'r' });
        }
        Hiss => {
            // It went off into flowers.
            for (i, u) in [15, 21, 27, 33].into_iter().enumerate() {
                let h = 3 + (i as i32 * 5) % 4;
                c.rect(u + 1, 0, 1, h, 'G');
                c.sprite(u, h, [&[".m.", "mym", ".m."], &[".w.", "wyw", ".w."], &[".b.", "byb", ".b."]][i % 3]);
            }
        }
        QuickFort if t < 3.4 => {
            c.line(hu + 1, hv + 1, hu + 5, hv + 5, 'N');
            c.rect(hu + 3, hv + 5, 5, 3, 'S');
            c.rect(hu, hv, 3, 3, 'q');
        }
        SupplyDrop => {
            let v = if t < 4.0 { (32.0 * (1.0 - t / 4.0)) as i32 } else { 0 };
            let u = 17 + if t < 4.0 { wave(t, 0.4, 2.0) } else { 0 };
            if t < 5.0 {
                // The balloon lets go after landing.
                let up = v + 16 + ((t - 4.0).max(0.0) * 14.0) as i32;
                if t < 4.0 {
                    c.line(u + 2, v + 10, u + 5, up + 1, 's');
                    c.line(u + 13, v + 10, u + 10, up + 1, 's');
                }
                for (j, w) in [6, 10, 14, 16, 16, 16, 14, 10, 6].into_iter().enumerate() {
                    c.rect(u + 8 - w / 2, up + 1 + j as i32, w, 1, 'b');
                    c.rect(u + 8 - w / 6, up + 1 + j as i32, w / 3, 1, 'w');
                }
            }
            if t > 5.4 {
                let h = (((t - 5.4) * 16.0) as i32).min(12);
                for i in 0..h {
                    c.rect(u + 4 - i / 3, 10 + i, 8 + 2 * (i / 3), 1, if (i + sq(t, 4.0)) % 3 == 0 { 'w' } else { 'y' });
                }
                c.sprite(u + 5, 6 + h, TREASURE[3]);
            }
            planks(c, u, v, 16, 10);
            c.rect(u + 6, v, 4, 10, 'S');
            c.rect(u + 7, v + 4, 2, 3, 'y');
        }
        Defuse => {
            let done = t > 7.0;
            c.rect(14, 0, 20, 10, 'd');
            c.rect(14, 9, 20, 1, 'S');
            c.rect(16, 3, 9, 6, 'k');
            if done {
                // A tick instead of the countdown.
                c.line(17, 5, 19, 4, 'g');
                c.line(19, 4, 23, 8, 'g');
            } else {
                digit(c, 17, 3, 0, 'r');
                digit(c, 21, 3, (7.0 - t).ceil() as usize, 'r');
            }
            for (i, ch) in ['r', 'b', 'y'].into_iter().enumerate() {
                let u = 27 + 2 * i as i32;
                if t < 2.2 * (i + 1) as f64 {
                    c.rect(u, 2, 1, 6, ch);
                } else {
                    c.rect(u, 2, 1, 2, ch);
                    c.rect(u, 6, 1, 2, ch);
                }
            }
            let hz = 1.0 + t * 0.6;
            let lamp = if done { 'g' } else if sq(t, hz) == 1 { 'r' } else { 'R' };
            c.rect(22, 10, 3, 2, lamp);
            if !done {
                c.line(hu + 1, hv + 1, hu + 5, hv - 1 + sq(t, 4.0), 's');
                c.line(hu + 1, hv, hu + 5, hv - 1 - sq(t, 4.0), 'S');
                c.rect(hu, hv, 3, 3, 'q');
            }
        }
        LootSpin => {
            // The strip slows down and always stops on the star.
            let k = (t / STOP).min(1.0);
            let shift = (1.0 - (1.0 - k).powi(3)) * 14.0 * 24.0;
            let won = t > STOP;
            let v = 24;
            c.rect(-29, v - 1, 58, 14, if won && sq(t, 4.0) == 1 { 'y' } else { 'S' });
            c.rect(-28, v, 56, 12, 'd');
            for i in 0..29 {
                let u = 14.0 * i as f64 - shift;
                if u.abs() > 27.0 {
                    continue;
                }
                let kind = if i == 24 { 4 } else { i * 3 % 4 };
                let rows = TREASURE[kind];
                for (j, row) in rows.iter().enumerate() {
                    for (x, ch) in row.chars().enumerate() {
                        let x = u.round() as i32 - 3 + x as i32;
                        if (-28..28).contains(&x) {
                            c.rect(x, v + 3 + (rows.len() - 1 - j) as i32, 1, 1, ch);
                        }
                    }
                }
                let line = u.round() as i32 - 5;
                for x in line.max(-28)..(line + 10).min(28) {
                    c.rect(x, v, 1, 1, ['b', 'p', 's', 'm', 'y'][kind]);
                }
            }
            c.sprite(-2, v + 12, &["yyyy", ".yy."]);
        }
        BigButton => {
            c.rect(14, 0, 20, 5, 's');
            c.rect(14, 4, 20, 1, 'w');
            c.rect(16, 0, 2, 4, 'S');
            c.rect(30, 0, 2, 4, 'S');
            let down = (1.4..2.0).contains(&t);
            c.rect(18, 5, 12, 1, 'S');
            c.rect(19, 6, 10, if down { 1 } else { 3 }, 'r');
            if !down {
                c.rect(20, 9, 8, 1, 'r');
                c.rect(21, 8, 2, 1, 'q');
            }
            if t > 2.0 {
                // The alarm: a lamp and question marks all round.
                let on = sq(t, 2.5) == 1;
                c.rect(38, 0, 2, 22, 'S');
                c.rect(36, 22, 6, 5, if on { 'r' } else { 'R' });
                if on {
                    for (a, d) in [(33, 24), (43, 24)] {
                        c.rect(a, d, 2, 1, 'y');
                    }
                    c.rect(38, 28, 2, 2, 'y');
                }
                for (i, u) in [-24, -4, 14].into_iter().enumerate() {
                    if t > 2.4 + i as f64 * 0.8 {
                        let v = 27 + 4 * (i as i32 % 2);
                        c.rect(u, v, 9, 9, 'w');
                        c.rect(u + 3, v - 1, 2, 1, 'w');
                        c.sprite(u + 3, v + 2, &["bbb", "..b", ".b.", "...", ".b."]);
                    }
                }
            }
            if t < 2.0 {
                c.rect(hu + 6 * down as i32, hv - down as i32, 3, 3, 'q');
            }
        }
        FallingBlocks => {
            const Z: i32 = 4;
            let (x0, rows) = (17, 9);
            c.rect(x0 - 1, 0, 5 * Z + 2, rows * Z + 1, 'S');
            c.rect(x0, 1, 5 * Z, rows * Z, 'd');
            let cell = |c: &mut Canvas, u: i32, v: f64, ch: char| {
                let v = 1 + (v * Z as f64) as i32;
                if v + Z <= rows * Z + 1 {
                    c.rect(x0 + u * Z, v, Z, Z, ch);
                    c.rect(x0 + u * Z, v + Z - 1, Z - 1, 1, 'w');
                }
            };
            // Pieces: when it starts, colour, cells, and where they end up.
            let pieces: [(f64, char, &[(i32, i32)]); 5] = [
                (0.0, 'y', &[(0, 0), (1, 0), (0, 1), (1, 1)]),
                (1.5, 'm', &[(2, 0), (3, 0), (2, 1), (3, 1)]),
                (3.0, 'c', &[(4, 0), (4, 1), (4, 2), (4, 3)]),
                (5.4, 'g', &[(0, 0), (1, 0), (2, 0), (2, 1)]),
                (6.8, 'p', &[(3, 0), (3, 1), (2, 2), (3, 2)]),
            ];
            let cleared = t > 5.0;
            for (from, ch, cells) in pieces {
                if t < from {
                    continue;
                }
                let drop = (7.0 - (t - from) * 6.0).max(0.0);
                for &(u, v) in cells {
                    let old = from < 4.0;
                    if old && cleared {
                        // Two full rows are gone, the rest has moved down.
                        if v >= 2 {
                            cell(c, u, v as f64 - 2.0, ch);
                        }
                    } else {
                        let flash = old && t > 4.6 && v < 2 && sq(t, 8.0) == 1;
                        cell(c, u, v as f64 + drop.floor(), if flash { 'w' } else { ch });
                    }
                }
            }
            if !((4.6..5.6).contains(&t) || t > 8.0) {
                pad(c, base);
            }
        }
        DotChase => {
            let v = base + 3;
            for k in 0..14 {
                let u = 10 + 9 * k - (t * 15.0) as i32;
                if (9..46).contains(&u) {
                    // The one eaten at the fifth second is the big one.
                    if k == 8 { c.rect(u - 1, v - 1, 5, 5, 'y') } else { c.rect(u, v, 2, 2, 'w') }
                }
            }
        }
        CoinBlock => {
            let since = (t - 0.5).rem_euclid(1.0);
            let hit = t > 0.5 && t < 4.0;
            let v = 29 + if hit && since < 0.15 { 2 } else { 0 };
            if hit && since < 0.6 {
                let k = since / 0.6;
                let (cv, w) = (v + 10 + ((k * PI).sin() * 12.0) as i32, [6, 4, 2, 4][(since * 14.0) as usize % 4]);
                c.rect(-w / 2, cv, w, 7, 'y');
                c.rect(-w / 2 + w / 3, cv + 1, (w / 3).max(1), 5, 'Y');
            }
            let spent = t > 3.6;
            c.rect(-6, v, 12, 11, if spent { 'n' } else { 'p' });
            c.rect(-6, v, 12, 1, if spent { 'N' } else { 'P' });
            for (x, y) in [(-5, 1), (4, 1), (-5, 9), (4, 9)] {
                c.rect(x, v + y, 1, 1, if spent { 'N' } else { 'w' });
            }
            if !spent {
                c.sprite(-1, v + 2, &["ww", "ww", "ww", "ww", "..", "ww"]);
            }
            if t > 4.0 {
                c.sprite(-3, top + 1, &[".yyyy.", "yywYyy", "yywYyy", "yywYyy", ".yyyy."]);
            }
        }
        Capsule => {
            let there = t < 1.8 || t > 6.0;
            if there {
                // A leafy chick.
                let v = if t > 6.0 { bounce(t, 0.5, 4.0) } else { 0 };
                c.sprite(26, v, &["....G..", "..gG...", ".ccccc.", "ccccccc", "ckcckcc", "cccyycc", "ccccccc", ".ccccc.", ".y...y."]);
            }
            let ball = |c: &mut Canvas, u: i32, v: i32, lean: i32| {
                c.sprite(u + lean, v + 3, &[".ppp.", "pwppp", "ppppp"]);
                c.sprite(u, v, &["ddydd", "yyyyy", ".yyy."]);
            };
            if t < 1.0 {
                ball(c, hu + 1, hv + 2, 0);
                c.rect(hu, hv, 3, 3, 'q');
            } else if t < 1.8 {
                let k = (t - 1.0) / 0.8;
                ball(c, (12.0 + 15.0 * k) as i32, (14.0 + (k * PI).sin() * 14.0 - 12.0 * k) as i32, 0);
            } else if t < 6.0 {
                // Three shakes, and then it clicks.
                let shake = [2.4, 3.4, 4.4].iter().any(|s| (0.0..0.5).contains(&(t - s)));
                ball(c, 27, 0, if shake { wave(t, 4.0, 1.4) } else { 0 });
            } else {
                c.sprite(34, 0, &["ddydd", "yyyyy", ".yyy."]);
            }
        }
        Chest => {
            let open = t > 2.0;
            c.rect(15, 0, 18, 7, 'n');
            c.rect(15, 0, 18, 1, 'N');
            for u in [15, 31] {
                c.rect(u, 0, 2, 7, 'Y');
            }
            if open {
                c.rect(15, 7, 18, 1, 'k');
                c.rect(17, 7, 14, 1, 'y');
                c.rect(16, 10, 16, 5, 'N');
                c.rect(16, 14, 16, 1, 'n');
                c.rect(16, 8, 1, 3, 'Y');
                c.rect(31, 8, 1, 3, 'Y');
            } else {
                c.rect(15, 7, 18, 4, 'n');
                c.rect(16, 11, 16, 1, 't');
                c.rect(15, 7, 18, 1, 'Y');
            }
            c.rect(23, 5, 2, 3, 'y');
            if t > 2.0 {
                let k = ((t - 2.2) / 1.2).clamp(0.0, 1.0);
                let u = 21.0 - 24.0 * k;
                let v = 8.0 + (top as f64 - 2.0) * k + (k * PI).sin() * 6.0;
                c.sprite(u as i32, v as i32, &["..cc..", ".cwcc.", "ccwccc", "cccccB", ".cccB.", "..BB.."]);
            }
        }
        Portals => {
            // The cube falls out of the upper ring and into the lower one, for ever.
            let ring = |c: &mut Canvas, v: i32, a: char, b: char| {
                c.rect(20, v, 18, 1, a);
                c.rect(18, v + 1, 22, 2, a);
                c.rect(20, v + 3, 18, 1, a);
                c.rect(21, v + 1, 16, 2, b);
            };
            ring(c, 52, 'm', 'M');
            ring(c, 0, 'g', 'G');
            if t < 6.0 {
                let k = (t * 1.4).fract();
                let v = 53 - (k * k * 51.0) as i32;
                for j in 0..8 {
                    // Only the part between the rings is visible.
                    if (3..53).contains(&(v + j)) {
                        c.rect(25, v + j, 8, 1, if j == 7 { 'w' } else { 's' });
                        if (2..6).contains(&j) {
                            c.rect(27, v + j, 4, 1, 'm');
                        }
                    }
                }
            } else {
                let v = hv + 3;
                c.rect(hu - 1, v, 8, 8, 's');
                c.rect(hu - 1, v + 7, 8, 1, 'w');
                c.rect(hu + 1, v + 2, 4, 4, 'm');
                c.rect(hu, hv, 3, 3, 'q');
            }
        }
        SnakeGame => {
            // A big picture of the little screen.
            let v0 = 21;
            c.rect(-17, v0, 34, 22, 'd');
            c.rect(-15, v0 + 2, 30, 18, 'g');
            // Fourteen by eight cells; the way runs in long bends.
            let at = |i: i32| {
                let i = i.rem_euclid(14 * 8);
                let (row, x) = (i / 14, i % 14);
                (-14 + 2 * if row % 2 == 0 { x } else { 13 - x }, v0 + 3 + 2 * row)
            };
            let head = 8 + (t * 8.0) as i32;
            let eaten = head / 18;
            let (fu, fv) = at((eaten + 1) * 18);
            c.rect(fu, fv, 2, 2, 'r');
            for i in 0..5 + 2 * eaten {
                let (u, v) = at(head - i);
                c.rect(u, v, 2, 2, if i == 0 { 'k' } else { 'G' });
            }
            pad(c, base);
        }
        CactusRun => {
            c.rect(-46, -1, 92, 1, 'S');
            for i in 0..8 {
                let u = 45 - ((t * 57.5) as i32 + i * 23).rem_euclid(90);
                c.rect(u - 1, -3 - i % 2, 3, 1, 'S');
            }
            let u = 46 - ((t / RUN).fract() * 92.0) as i32;
            if (-42..42).contains(&u) {
                c.sprite(u - 3, 0, &["..GG...", "G.GG...", "G.GG.G.", "GGGG.G.", "..GGGG.", "..GG...", "..GG..."]);
            }
            let cloud = 40 - ((t * 9.0) as i32).rem_euclid(76);
            c.sprite(cloud - 5, 38, &["...www....", ".wwwwwww..", "wwwwwwwwww"]);
            let score = (t * 12.0) as usize;
            for (i, d) in [100, 10, 1].into_iter().enumerate() {
                digit(c, 30 + 4 * i as i32, 48, score / d % 10, 'S');
            }
        }
        Bonfire => {
            for (a, b) in [(17, 33), (33, 17)] {
                c.line(a, 0, b, 3, 'N');
                c.line(a, 1, b, 4, 'n');
            }
            for i in 0..11 {
                let half = 7 - i / 2 + (i + sq(t, 5.0)) % 2;
                let u = 25 + if i > 5 { wave(t + i as f64 * 0.1, 1.5, 1.0) } else { 0 };
                c.rect(u - half, 2 + i, 2 * half, 1, if i < 3 { 'y' } else if i < 7 { 'o' } else { 'r' });
            }
            // An old wooden sword in the middle of the fire.
            c.rect(24, 5, 2, 17, 's');
            c.rect(24, 5, 1, 17, 'S');
            c.rect(20, 19, 10, 2, 'n');
            c.rect(24, 21, 2, 5, 'N');
            c.rect(24, 26, 2, 2, 'y');
        }
        LevelUp => {
            // The bar fills up, then the number changes.
            let v = 38;
            let full = t > 3.4;
            c.rect(-19, v, 38, 6, 'd');
            let n = if full { 36 } else { (t / 3.4 * 36.0) as i32 };
            c.rect(-18, v + 1, n, 4, if full && sq(t, 5.0) == 1 { 'w' } else { 'g' });
            c.rect(-18, v + 4, n, 1, 'c');
            c.rect(-6, v + 8, 12, 9, if full { 'y' } else { 'S' });
            c.rect(-5, v + 9, 10, 7, 'd');
            digit(c, -4, v + 10, if full { 1 } else { 0 }, 'w');
            digit(c, 1, v + 10, if full { 0 } else { 9 }, 'w');
        }
        _ => {}
    }
    // Paws that hold a sprite drawn above stay visible.
    if b == Capsule && t < 1.0 {
        c.rect(lu, lv, 3, 3, 'o');
    }
}

/// A game controller in both paws.
fn pad(c: &mut Canvas, base: i32) {
    c.sprite(-7, base, &[".SSSSSSSSSSSS.", "SSkSSSSSSSrSSS", "SkkkSSSSSbSySS", "SSkSSSSSSSgSSS", "SSS........SSS"]);
    c.rect(-10, base + 1, 3, 3, 'q');
    c.rect(7, base + 1, 3, 3, 'q');
}
