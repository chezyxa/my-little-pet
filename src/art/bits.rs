//! Art for the little scenes from `bits.rs`; the ones about games are in `art/games.rs`.
//! Props stay inside the pet's canvas: u within ±48, v from −24 to 70.

use super::{Eyes, Pose, games, sq, wave};
use crate::bits::Bit;
use crate::canvas::Canvas;
use std::f64::consts::{PI, TAU};

/// A hop: 0 on the ground, `h` at the top, `hz` hops a second.
fn hop(t: f64, hz: f64, h: f64) -> i32 {
    (((t * hz).fract() * PI).sin() * h).round() as i32
}

pub(super) fn pose(b: Bit, o: &mut Pose, t: f64) {
    use Bit::*;
    use Eyes::*;
    match b {
        Toothbrush => {
            o.arm_r = 2;
            o.eyes = if t > 4.8 { Happy } else { Closed };
            o.mouth = true;
            o.look = (0, 0);
        }
        Pancake => {
            o.arm_r = 1 + 2 * ((t % 1.6) < 0.25) as i32;
            o.look = (2, if (t % 1.6) < 1.0 { 2 } else { 0 });
            o.eyes = Open;
        }
        Newspaper => {
            (o.sit, o.arm_l, o.arm_r) = (1, 0, 0);
            o.look = (if (t % 2.0) < 1.0 { -1 } else { 1 }, 0);
        }
        Noodles => {
            o.sit = 1;
            o.arm_r = 1 + 2 * sq(t, 1.2);
            o.eyes = Happy;
            o.mouth = sq(t, 1.2) == 1;
        }
        Cookies => {
            o.sit = 1;
            o.arm_r = 1 + 2 * sq(t, 0.8);
            o.eyes = Happy;
            o.mouth = sq(t, 0.8) == 1;
        }
        Popcorn => {
            o.sit = 1;
            o.arm_l = if (t % 2.0) < 0.5 { 4 } else { 0 };
            o.arm_r = 0;
            o.mouth = (t % 2.0) < 0.7;
            o.eyes = Wide;
        }
        Candle => {
            o.arm_r = 3;
            o.look = (wave(t, 0.4, 2.0), 0);
            o.eyes = Wide;
        }
        Telescope => {
            o.look = (2, 2);
            o.arm_r = 4;
            o.eyes = if (t % 3.0) > 2.2 { Happy } else { Open };
        }
        Sheep => {
            o.sit = 1;
            o.eyes = if t > 6.0 { Closed } else { Sleepy };
            o.look = (0, 1);
        }
        Teddy => {
            (o.sit, o.arm_l, o.arm_r) = (1, -1, -1);
            o.eyes = if sq(t, 0.3) == 1 { Happy } else { Closed };
            o.squash = sq(t, 0.7);
        }
        Snowball => {
            let k = t % 2.0;
            o.arm_r = if k < 0.9 { 2 + sq(t, 5.0) } else if k < 1.2 { 8 } else { 1 };
            o.squash = (k < 0.9) as i32;
            o.eyes = if k > 1.5 { Happy } else { Focus };
        }
        Sled => {
            (o.sit, o.lift) = (1, 2 + sq(t, 4.0));
            (o.arm_l, o.arm_r) = (6 + sq(t, 5.0), 7 - sq(t, 5.0));
            o.eyes = Happy;
            o.mouth = true;
        }
        Cocoa => {
            (o.sit, o.arm_r) = (1, if (t % 3.0) > 2.0 { 4 } else { 1 });
            o.eyes = if (t % 3.0) > 2.0 { Closed } else { Happy };
        }
        Sparkler => {
            o.arm_r = 5 + sq(t, 3.0);
            o.arm_l = 3 * sq(t, 2.0);
            o.eyes = Happy;
            o.look = (2, 1);
        }
        Tree => {
            o.arm_r = if t < 7.5 { 2 + 4 * sq(t, 1.0) } else { 6 };
            o.look = (2, if t < 7.5 { 1 } else { 2 });
            o.eyes = if t > 7.5 { Happy } else { Open };
        }
        Knit => {
            (o.sit, o.arm_l, o.arm_r) = (1, sq(t, 2.5), 1 - sq(t, 2.5));
            o.look = (0, -2);
        }
        Butterfly => {
            o.look = ((14.0 * (t * 1.6).cos()).signum() as i32 * 2, 2);
            o.eyes = if t > 5.5 { Happy } else { Wide };
            if t > 5.5 {
                o.look = (0, 2);
            } else {
                o.arm_r = 5 * sq(t, 0.8);
            }
        }
        Kite => {
            o.arm_r = 5 + wave(t, 0.7, 1.0);
            o.look = (2, 2);
            o.eyes = Happy;
        }
        RainCloud => {
            o.arm_r = 6;
            o.eyes = if t > 5.5 { Happy } else { Sleepy };
            o.squash = (t < 5.5) as i32;
        }
        IceCream => {
            o.arm_r = 1 + 2 * sq(t, 1.0);
            o.mouth = sq(t, 1.0) == 1;
            o.eyes = if t > 6.5 { Closed } else { Happy };
        }
        Watermelon => {
            (o.sit, o.arm_l, o.arm_r) = (1, 1, 1);
            o.squash = sq(t, 2.0);
            o.eyes = Happy;
        }
        Fan => {
            (o.arm_l, o.arm_r) = (5 + sq(t, 2.0), 5 - sq(t, 2.0));
            o.eyes = Closed;
            o.mouth = true;
        }
        Pool => {
            (o.sit, o.lift) = (1, 1 + sq(t, 0.8));
            (o.arm_l, o.arm_r) = (3 + 2 * sq(t, 2.0), 5 - 2 * sq(t, 2.0));
            o.eyes = Happy;
        }
        SandCastle => {
            o.look = (2, -1);
            if t > 8.0 {
                (o.arm_l, o.arm_r, o.eyes) = (7, 7, Happy);
            } else {
                (o.arm_r, o.squash) = (-1 + 2 * sq(t, 2.0), 1);
            }
        }
        LeafPile => {
            if (0.8..3.0).contains(&t) {
                (o.squash, o.eyes) = (3, Closed);
            } else {
                o.lift = hop(t, 1.25, 9.0);
                (o.arm_l, o.arm_r, o.eyes) = (7, 7, Happy);
            }
        }
        Mushroom => {
            o.look = (2, -2);
            o.squash = (t < 5.0) as i32;
            o.arm_r = if t < 5.0 { sq(t, 1.5) } else { 6 };
            o.eyes = if t > 5.0 { Happy } else { Wide };
        }
        Carve => {
            o.look = (2, -1);
            o.arm_r = if t < 6.0 { sq(t, 4.0) } else { 6 };
            o.eyes = if t < 6.0 { Focus } else { Happy };
        }
        Ghost => {
            o.lift = 2 + wave(t, 0.5, 2.0);
            (o.arm_l, o.arm_r) = (5, 5);
        }
        LowBattery => {
            o.squash = (1 + (t / 1.5) as i32).min(4);
            (o.arm_l, o.arm_r) = (-2, -2);
            o.eyes = if t > 4.0 { Closed } else { Sleepy };
        }
        Extinguisher => {
            o.eyes = if t > 4.4 { Happy } else { Focus };
            (o.arm_l, o.arm_r) = (if t > 4.4 { 6 } else { 0 }, 1);
        }
        Typewriter => {
            (o.sit, o.look, o.eyes) = (1, (0, -2), Focus);
        }
        Radio => {
            o.squash = 2 * sq(t, 2.0);
            (o.arm_l, o.arm_r) = (2 + 4 * sq(t, 2.0), 6 - 4 * sq(t, 2.0));
            o.eyes = Happy;
        }
        Drums => {
            (o.arm_l, o.arm_r) = (5 - 3 * sq(t, 3.0), 2 + 3 * sq(t, 3.0));
            o.squash = sq(t, 3.0);
            o.eyes = if (t % 4.0) > 3.0 { Closed } else { Happy };
        }
        Sax => {
            (o.arm_l, o.arm_r) = (-1, sq(t, 3.0));
            o.lift = sq(t, 1.0);
            o.eyes = Closed;
        }
        Vacuum => {
            o.legs = if sq(t, 3.0) == 1 { [2, 0, 0, 2] } else { [0, 2, 2, 0] };
            (o.arm_r, o.eyes) = (1, Happy);
        }
        Binoculars => {
            (o.arm_l, o.arm_r) = (4, 4);
            o.look = (wave(t, 0.3, 2.0), 0);
        }
        PaperPlane => {
            if t < 2.0 {
                (o.arm_l, o.arm_r, o.look, o.eyes) = (sq(t, 3.0), 1 - sq(t, 3.0), (0, -2), Focus);
            } else {
                (o.arm_r, o.eyes) = (if t < 2.3 { 8 } else { 3 }, Happy);
                o.look = (if t < 4.5 { 2 } else { -2 }, 2);
            }
        }
        YoYo => {
            o.arm_r = 3 + 2 * sq(t, 1.0);
            o.look = (2, -1);
            o.eyes = if t > 5.0 { Happy } else { Open };
        }
        Rabbit => {
            o.arm_r = if t < 3.0 { 4 + 2 * sq(t, 2.0) } else { 6 };
            o.arm_l = if t < 3.0 { 0 } else { 6 };
            o.look = (2, 0);
            o.eyes = if t < 3.0 { Focus } else { Happy };
        }
        HulaHoop => {
            (o.arm_l, o.arm_r) = (8, 8);
            o.squash = sq(t, 2.0);
            o.look = (wave(t, 1.0, 1.0), 0);
            o.eyes = Happy;
        }
        JumpRope => {
            o.lift = hop(t, 1.5, 7.0);
            (o.arm_l, o.arm_r) = (1, 1);
            o.eyes = Happy;
        }
        Pogo => {
            o.lift = 9 + hop(t, 1.5, 12.0);
            (o.arm_l, o.arm_r) = (0, 0);
            o.eyes = if sq(t, 0.5) == 1 { Wide } else { Happy };
        }
        Meditate => {
            o.sit = 1;
            o.lift = if t < 1.5 || t > 9.0 { 0 } else { 6 + wave(t, 0.4, 1.5) };
            (o.arm_l, o.arm_r) = (-2, -2);
            o.eyes = Closed;
        }
        Handstand => {
            (o.arm_l, o.arm_r) = (8, 8);
            o.legs = if sq(t, 1.5) == 1 { [1, 0, 1, 0] } else { [0, 1, 0, 1] };
            o.eyes = Happy;
        }
        Dominoes => {
            o.look = (2, -2);
            if t < 3.0 {
                (o.arm_r, o.eyes) = (sq(t, 1.5), Focus);
            } else if t < 6.0 {
                (o.arm_r, o.eyes) = (-1, Wide);
            } else {
                (o.arm_l, o.arm_r, o.eyes) = (7, 7, Happy);
            }
        }
        Cube => {
            o.look = (0, -2);
            (o.arm_l, o.arm_r) = (sq(t, 4.0), 1 - sq(t, 4.0));
            o.eyes = if t > 6.4 { Happy } else { Focus };
        }
        Robot => {
            let k = (t * 2.0) as i32 % 4;
            (o.arm_l, o.arm_r) = [(0, 7), (7, 0), (4, 4), (0, 0)][k as usize];
            o.look = ([-2, 2, 0, 0][k as usize], 0);
            o.squash = k / 2;
        }
        Moonwalk => {
            o.legs = if sq(t, 2.5) == 1 { [2, 0, 1, 0] } else { [0, 1, 0, 2] };
            (o.arm_l, o.arm_r) = (0, 5);
            o.eyes = Closed;
        }
        Selfie => {
            o.arm_r = 6;
            o.arm_l = if t > 3.0 { 6 } else { 0 };
            o.look = (2, 1);
            o.eyes = Happy;
            o.mouth = t > 3.0;
        }
        Sneeze => {
            if t < 1.7 {
                (o.eyes, o.mouth, o.lift) = (Closed, true, (t * 1.5) as i32);
                o.look = (0, 2);
            } else if t < 2.0 {
                (o.eyes, o.squash, o.look) = (Focus, 4, (2, -2));
            } else {
                o.eyes = Sleepy;
            }
        }
        _ => games::pose(b, o, t),
    }
}

pub(super) fn back(c: &mut Canvas, b: Bit, o: &Pose, t: f64) {
    let (base, top) = (o.base(), o.top());
    match b {
        Bit::Tree => {
            // Three tiers of branches, ornaments and a star at the end.
            c.rect(24, 0, 4, 4, 'N');
            for (v, half) in [(3, 13), (12, 10), (20, 7)] {
                for i in 0..10 {
                    let k = half - i * half / 11;
                    c.rect(26 - k, v + i, 2 * k, 1, if i == 0 { 'G' } else { 'g' });
                }
            }
            for (i, (u, v)) in [(17, 5), (23, 8), (32, 5), (20, 14), (29, 13), (25, 17), (23, 22), (28, 23), (35, 4)].into_iter().enumerate() {
                if t > 0.8 + i as f64 * 0.7 {
                    let blink = t > 7.5 && (i as i32 + sq(t, 2.0)) % 2 == 0;
                    c.rect(u, v, 2, 2, if blink { 'w' } else { ['r', 'y', 'b', 'm'][i % 4] });
                }
            }
            if t > 7.2 {
                c.sprite(23, 30, &["..yy..", "yyyyyy", ".yyyy.", ".y..y."]);
            }
        }
        Bit::Kite => {
            let (u, v) = (32 + wave(t, 0.4, 4.0), 48 + wave(t, 0.6, 3.0));
            let (hu, hv) = o.hand(true);
            c.line(hu + 2, hv + 2, u, v - 6, 's');
            for i in -6i32..=6 {
                let k = 5 - i.abs() * 5 / 7;
                c.rect(u - k, v + i, k, 1, if i > 0 { 'r' } else { 'y' });
                c.rect(u, v + i, k + 1, 1, if i > 0 { 'y' } else { 'r' });
            }
            for i in 0..4 {
                c.rect(u + wave(t + i as f64 * 0.2, 1.0, 2.0), v - 9 - 3 * i, 2, 2, if i % 2 == 0 { 'b' } else { 'g' });
            }
        }
        Bit::HulaHoop => ring(c, base + 3 + wave(t, 2.0, 1.0), t, true),
        Bit::JumpRope => rope(c, base, t, true),
        Bit::Meditate if t > 1.5 && t < 9.0 => {
            // A calm halo of dots.
            for i in 0..12 {
                let a = i as f64 / 12.0 * TAU + t * 0.5;
                c.rect((a.cos() * 19.0) as i32, base + 6 + (a.sin() * 15.0) as i32, 2, 2, if i % 2 == 0 { 'y' } else { 'c' });
            }
        }
        Bit::Radio => {
            c.sprite(13, 0, &["..ssssssssss..", "..s........s..", "dddddddddddddd", "dSSSdyrgdSSSdd", "dSkSddddSkSddd", "dSSSdssdSSSddd", "dddddddddddddd"]);
        }
        Bit::Sheep => {
            // A fence and a sheep that clears it.
            for u in [-34, -26, 25, 33] {
                c.rect(u, 0, 2, 8, 'n');
            }
            for v in [2, 5] {
                c.rect(-37, v, 14, 1, 't');
                c.rect(22, v, 14, 1, 't');
            }
            let k = (t / 2.4).fract();
            let (u, v) = ((36.0 - 72.0 * k) as i32, (top as f64 - 10.0 + (k * PI).sin() * 24.0) as i32);
            c.sprite(u - 6, v.max(1), &["...wwwwwww..", ".kkwwwwwwww.", "kwkwwwwwwwww", ".kkwwwwwwww.", "...wwwwwww..", "...k.k.k.k.."]);
        }
        Bit::Telescope => {
            for (a, d) in [(20, 13), (20, 20), (20, 27)] {
                c.line(a, 13, d, 0, 'N');
            }
        }
        _ => games::back(c, b, o, t),
    }
}

/// Half of a hula hoop: behind the body or in front of it.
fn ring(c: &mut Canvas, v: i32, t: f64, behind: bool) {
    for i in 0..48 {
        let a = i as f64 / 48.0 * TAU;
        if (a.sin() > 0.0) == behind {
            let ch = if ((a / TAU * 8.0 + t * 6.0) as i32) % 2 == 0 { 'm' } else { 'y' };
            c.rect((a.cos() * 17.0) as i32, v + (a.sin() * 4.0) as i32, 2, 2, ch);
        }
    }
}

/// The rope turns once per hop: overhead at landing, underfoot at the top.
fn rope(c: &mut Canvas, base: i32, t: f64, behind: bool) {
    let a = (t * 1.5).fract() * TAU;
    if (a.sin() > 0.0) != behind {
        return;
    }
    let reach = a.cos() * 22.0;
    let mut last = None;
    for i in 0..=16 {
        let k = i as f64 / 16.0;
        let p = ((-13.0 + 26.0 * k).round() as i32, (base as f64 + 6.0 + reach * (k * PI).sin()).max(0.0) as i32);
        if let Some((u, v)) = last.replace(p) {
            c.line(u, v, p.0, p.1, 'b');
        }
    }
}

pub(super) fn front(c: &mut Canvas, b: Bit, o: &Pose, t: f64) {
    use Bit::*;
    let (base, top, s) = (o.base(), o.top(), o.wide());
    let (hu, hv) = o.hand(true);
    let (lu, lv) = o.hand(false);
    // Paws drawn over whatever they hold.
    let paws = |c: &mut Canvas| {
        c.rect(lu + 2, lv, 3, 3, 'q');
        c.rect(hu - 2, hv, 3, 3, 'q');
    };
    match b {
        Toothbrush => {
            let k = 2 * sq(t, 4.0);
            c.rect(4 + k, base + 3, 10, 1, 'b');
            c.rect(1 + k, base + 3, 4, 2, 'w');
            c.sprite(-3, base + 1, &[".ww.w.", "wwwwww"]);
            c.rect(hu, hv, 3, 3, 'q');
        }
        Pancake => {
            c.rect(hu + 1, hv + 1, 5, 1, 'N');
            c.rect(hu + 6, hv, 11, 2, 'd');
            let k = (t % 1.6 / 1.1).min(1.0);
            let v = hv + 2 + ((k * PI).sin() * 20.0) as i32;
            let flat = (k * 6.0) as i32 % 2 == 0;
            if flat {
                c.sprite(hu + 7, v, &["tttttttt", "YYYYYYYY"]);
            } else {
                c.rect(hu + 10, v, 2, 6, 'Y');
            }
        }
        Newspaper => {
            c.rect(-13, base - 1, 26, 8, 'w');
            c.rect(0, base - 1, 1, 8, 's');
            c.rect(-11, base + 5, 9, 1, 'k');
            for v in [1, 3] {
                c.rect(-11, base + v, 9, 1, 's');
                c.rect(8, base + v, 4, 1, 's');
            }
            c.rect(2, base + 1, 5, 5, 'S');
            if (t % 4.0) > 3.7 {
                c.rect(0, base, 6, 8, 'w');
            }
            c.rect(-15, base + 1, 3, 3, 'q');
            c.rect(12, base + 1, 3, 3, 'q');
        }
        Noodles => {
            c.sprite(-8, 0, &[".yYyYyYyYyYyYy..", "rrrrrrrrrrrrrrrr", ".rrrwwrrrrwwrrr.", "..rrrrrrrrrrrr..", "....RRRRRRRR...."]);
            c.line(hu, hv + 2, 3, 5, 'N');
            c.line(hu, hv + 1, 5, 5, 'n');
            if sq(t, 1.2) == 1 {
                c.rect(2, 5, 1, 5, 'y');
                c.rect(4, 5, 1, 4, 'Y');
            }
            c.rect(hu, hv, 3, 3, 'q');
        }
        Cookies => {
            c.sprite(18, 0, &["wwwwww", "cwwwwc", "cwwwwc", "cwwwwc", "cwwwwc", ".cccc."]);
            let bites = (t / 1.25) as usize % 5;
            let cookie: [&[&str]; 5] = [
                &[".tnnt.", "tnttnt", "tttntt", ".tntt."],
                &["...nt.", "..ttnt", "tttntt", ".tntt."],
                &["......", "...tnt", "..tntt", ".tntt."],
                &["......", "......", "...ntt", "..ntt."],
                &["......"],
            ];
            c.sprite(hu + 1, hv + 1, cookie[bites]);
            c.rect(hu, hv, 3, 3, 'q');
        }
        Popcorn => {
            // 3D glasses and a striped bucket.
            c.rect(-7 + o.look.0, top - 8, 14, 1, 'w');
            c.rect(-6 + o.look.0, top - 7, 5, 4, 'r');
            c.rect(1 + o.look.0, top - 7, 5, 4, 'b');
            c.rect(-6 + o.look.0, top - 4, 12, 1, 'w');
            c.sprite(11, 0, &[".wywwy.", "wywwyww", "rwrwrwr", "rwrwrwr", "rwrwrwr", ".wrwrw."]);
        }
        Candle => {
            c.rect(hu, hv, 7, 1, 'Y');
            c.rect(hu + 2, hv + 1, 3, 6, 'w');
            c.rect(hu + 3, hv + 7, 1, 1, 'k');
            if sq(t, 4.0) == 1 {
                c.sprite(hu + 2, hv + 8, &[".y.", "yyy", "oyo"]);
            } else {
                c.sprite(hu + 2, hv + 8, &["..y", ".yy", "yyo"]);
            }
            c.rect(hu, hv, 2, 2, 'q');
        }
        Telescope => {
            for i in 0..3 {
                c.line(10, 11 + i, 30, 23 + i, if i == 1 { 'B' } else { 'b' });
            }
            c.line(28, 21, 26, 25, 'y');
            c.line(31, 23, 29, 27, 'y');
            c.rect(10, 11, 3, 3, 'q');
        }
        Teddy => {
            c.sprite(-5, base - 1, &["nn......nn", "nnnnnnnnnn", ".nknnnnkn.", ".nnttttnn.", "..ntkktn..", ".nnnnnnnn.", "nnnttttnnn", "nnnttttnnn", ".nn.nn.nn."]);
            c.rect(-8, base + 1, 3, 3, 'q');
            c.rect(5, base + 1, 3, 3, 'q');
        }
        Snowball => {
            let k = t % 2.0;
            if k < 0.9 {
                let n = 2 + (k * 3.5) as i32;
                c.rect(hu + 2, hv, n + 1, n, 'w');
                c.rect(hu + 2, hv, n + 1, 1, 's');
            } else if k < 1.5 {
                let f = (k - 0.9) / 0.6;
                let (u, v) = (hu as f64 + 3.0 + f * 22.0, 14.0 + (f * PI).sin() * 9.0 - f * 7.0);
                c.sprite(u as i32, v as i32, &[".ww.", "wwww", "wwws", ".ss."]);
            }
            // A target that has seen better days.
            c.sprite(34, 0, &[".rrrr.", "rwwwwr", "rwrrwr", "rwrrwr", "rwwwwr", ".rrrr.", "..NN..", "..NN.."]);
            if t > 1.6 {
                c.rect(35, 5, 3, 2, 'w');
            }
        }
        Sled => {
            c.sprite(-16, 0, &["..............................rr", "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr.", ".RRRRRRRRRRRRRRRRRRRRRRRRRRRRR..", "...S........S........S.......S..", ".SSSSSSSSSSSSSSSSSSSSSSSSSSSSSS."]);
        }
        Cocoa => {
            // A blanket up to the chin.
            c.rect(-11 - s, base - 1, 22 + 2 * s, 7, 'r');
            for u in [-7, 0, 7] {
                c.rect(u, base - 1, 1, 7, 'y');
            }
            c.rect(-11 - s, base + 2, 22 + 2 * s, 1, 'R');
            c.sprite(hu + 1, hv, &["wwmwww..", "nnnnnnb.", "bbbbbbbb", "bbbbbb.b", "bbbbbbbb", ".bbbb..."]);
            c.rect(hu, hv, 3, 3, 'q');
        }
        Sparkler => {
            c.line(hu + 1, hv + 1, hu + 9, hv + 7, 'S');
            let k = sq(t, 6.0);
            c.sprite(hu + 7, hv + 5, if k == 1 { &["y.y.y", ".www.", "ywwwy", ".www.", "y.y.y"] } else { &["..y..", ".ywy.", "ywwwy", ".ywy.", "..y.."] });
            c.rect(hu, hv, 3, 3, 'q');
        }
        Knit => {
            let n = 2 + (t * 1.2) as i32;
            // The scarf grows down, then spreads over the floor.
            for i in 0..n {
                let ch = if i / 2 % 2 == 0 { 'm' } else { 'p' };
                if base - i >= 0 {
                    c.rect(-4, base - i, 8, 1, ch);
                } else {
                    c.rect(3 + i - base, 0, 1, 2, ch);
                }
            }
            c.line(-9, base + 5 + sq(t, 2.5), 3, base + 1, 's');
            c.line(9, base + 5 + 1 - sq(t, 2.5), -3, base + 1, 's');
            c.sprite(-24, 0, &[".mmmm.", "mMmmMm", "mmMMmm", "mMmmMm", ".mmmm."]);
            c.line(-19, 1, -4, base, 'm');
            paws(c);
        }
        Butterfly => {
            let (u, v) = if t > 5.5 { (0, top + 1) } else { ((14.0 * (t * 1.6).cos()) as i32, 27 + wave(t, 0.7, 5.0)) };
            let slow = if t > 5.5 { 1.0 } else { 4.0 };
            if sq(t, slow) == 1 {
                c.sprite(u - 4, v, &["pp...pp", "pmpkpmp", ".ppkpp.", ".mpkpm.", "..p.p.."]);
            } else {
                c.sprite(u - 2, v, &["p.p", "pkp", "pkp", "mkm"]);
            }
        }
        RainCloud => {
            let ch = if t > 5.5 { 'w' } else { 's' };
            for (u, v, w, h) in [(-13, 36, 26, 5), (-8, 40, 10, 4), (0, 40, 9, 5)] {
                c.rect(u, v, w, h, ch);
            }
            c.rect(-13, 36, 26, 1, if t > 5.5 { 's' } else { 'S' });
            if t < 5.5 {
                for i in 0..8 {
                    let k = (t * 1.6 + i as f64 * 0.37).fract();
                    let u = -12 + i * 3;
                    c.rect(u, 35 - (k * 12.0) as i32, 1, 2, 'b');
                }
                // The umbrella takes it all.
                c.line(hu + 1, hv, hu - 4, 20, 'N');
                c.sprite(-13, 19, &["..........yy..........", "......rrrrrrrrrr......", "...yyyrrryyyyrrryyy...", ".yyyyrrryyyyyyrrryyyy.", "yy..yrr..yyyy..rry..yy"]);
            } else {
                c.sprite(16, 38, &["..y..y..", ".yyyyyy.", "yyyyyyyy", ".yyyyyy.", "..y..y.."]);
            }
            c.rect(hu, hv, 3, 3, 'q');
        }
        IceCream => {
            let left = 3 - (t / 2.2) as i32;
            c.sprite(hu, hv - 2, &["ttttt", "tntnt", ".tnt.", ".ntn.", "..t.."]);
            for i in 0..left.max(0) {
                c.sprite(hu, hv + 3 + 4 * i, &[[".mmm.", "mmmmm", "mmmmM", "MmMmM"], [".www.", "wwwww", "wwwws", "swsws"], [".ggg.", "ggggg", "ggggG", "GgGgG"]][i as usize % 3]);
            }
            c.rect(hu, hv - 1, 3, 3, 'q');
        }
        Watermelon => {
            let n = (t / 1.4) as i32;
            for i in 0..18i32 {
                // Bites go from the middle outwards.
                let eaten = ((i - 9).abs() < 2 * n + 1) as i32 * (1 + n / 2).min(4);
                let deep = 5 - ((i - 9) * (i - 9) / 18).min(4);
                c.rect(-9 + i, base + 1 + deep.min(2), 1, (4 - eaten).max(1), if i % 4 == 2 { 'k' } else { 'r' });
                c.rect(-9 + i, base - 1 + (5 - deep) / 2, 1, 2, 'w');
                c.rect(-9 + i, base - 2 + (5 - deep) / 2, 1, 2, 'g');
            }
            c.rect(-12, base, 3, 3, 'q');
            c.rect(9, base, 3, 3, 'q');
        }
        Fan => {
            c.rect(20, 0, 9, 2, 'S');
            c.rect(24, 2, 2, 6, 'S');
            c.sprite(18, 7, &["...sssssss...", ".ss.......ss.", "s...........s", "s...........s", "s...........s", "s...........s", "s...........s", ".ss.......ss.", "...sssssss..."]);
            if sq(t, 6.0) == 1 {
                c.rect(20, 11, 9, 2, 'b');
            } else {
                c.rect(23, 8, 2, 7, 'b');
            }
            c.rect(23, 11, 2, 2, 'y');
        }
        Pool => {
            c.rect(-20, 5, 40, 2, 'c');
            c.rect(-21, 1, 42, 4, 'b');
            c.rect(-20, 0, 40, 1, 'B');
            for u in (-18..18).step_by(8) {
                c.rect(u, 2, 3, 2, 'w');
            }
            c.rect(-18 + 3 * sq(t, 1.0), 6, 5, 1, 'w');
            c.sprite(11 + wave(t, 0.3, 2.0), 6, &["..yy.", ".ykyr", "y.yy.", "yyyy.", ".yyy."]);
        }
        SandCastle => {
            let n = (t / 1.4) as i32;
            c.rect(14, 0, 26, 1 + n.min(2), 't');
            if n >= 2 {
                c.rect(17, 3, 20, 5, 't');
                c.rect(25, 0, 4, 5, 'n');
            }
            for (i, u) in [16, 33, 24].into_iter().enumerate() {
                if n >= 3 + i as i32 {
                    let h = if i == 2 { 14 } else { 10 };
                    c.rect(u, 3, 6, h - 3, 't');
                    for k in [0, 2, 4] {
                        c.rect(u + k, h, 1 + (k == 4) as i32, 2, 't');
                    }
                    c.rect(u + 2, h - 4, 2, 2, 'n');
                    c.rect(u, 3, 1, h - 3, 'Y');
                }
            }
            if n >= 5 && t > 8.0 {
                c.rect(27, 15, 1, 8, 'N');
                c.sprite(28, 19, if sq(t, 2.0) == 1 { &["rrr..", "rrrrr", "rrr.."] } else { &["rrrr", "rrr.", "rrrr"] });
            }
            if t < 8.0 {
                c.line(hu + 1, hv + 1, hu + 4, hv - 3, 'N');
                c.rect(hu + 3, hv - 5, 3, 3, 'r');
                c.rect(hu, hv, 3, 3, 'q');
            }
        }
        LeafPile => {
            let deep: i32 = if (0.8..3.0).contains(&t) { 12 } else { 6 };
            for i in 0..deep {
                let half = 20 - i * i / 9;
                for u in -half..half {
                    let k = (u * 7 + i * 13).rem_euclid(11);
                    if i < deep - 2 || k % 3 != 0 {
                        c.rect(u, i, 1, 1, ['r', 'o', 'y', 'o', 'R', 'y', 'o', 'r', 'Y', 'y', 'o'][k as usize]);
                    }
                }
            }
            if (0.8..3.0).contains(&t) {
                // Two eyes peek out.
                let u = wave(t, 0.7, 2.0);
                c.rect(-5 + u, 8, 2, 3, 'k');
                c.rect(3 + u, 8, 2, 3, 'k');
            }
        }
        Mushroom => {
            let n = (1.0 + t * 1.4).min(8.0) as i32;
            c.rect(20 - n / 3, 0, 2 * (n / 3) + 2, n, 'w');
            for i in 0..n {
                let half = 2 + n - i * i / n.max(1);
                c.rect(21 - half, n + i, 2 * half, 1, if i == 0 { 'R' } else { 'r' });
            }
            if n > 3 {
                c.rect(17, n + 2, 2, 2, 'w');
                c.rect(23, n + 1, 2, 2, 'w');
                c.rect(20, n + n / 2, 2, 2, 'w');
            }
        }
        Carve => {
            c.sprite(12, 0, &["......GG......", "...ooooooooo..", ".ooqoooooooOo.", "ooqooooooooOoo", "ooooooooooooOo", "ooooooooooooOo", "ooooooooooooOo", "OooooooooooOOo", ".OOooooooooOO.", "...OOOOOOOO..."]);
            let lit = if t > 6.0 && sq(t, 5.0) == 1 { 'w' } else if t > 6.0 { 'y' } else { 'k' };
            if t > 1.5 {
                c.sprite(15, 5, &[lit_row(".l.", lit).as_str(), lit_row("lll", lit).as_str()]);
            }
            if t > 3.0 {
                c.sprite(21, 5, &[lit_row(".l.", lit).as_str(), lit_row("lll", lit).as_str()]);
            }
            if t > 4.5 {
                c.sprite(14, 2, &[lit_row("l.l.ll.l.l", lit).as_str(), lit_row(".llllllll.", lit).as_str()]);
            }
            if t < 6.0 {
                c.line(hu + 2, hv + 1, hu + 5, hv - 1, 's');
                c.rect(hu, hv, 3, 3, 'q');
            }
        }
        Ghost => {
            // A sheet with holes; the paws lift it at the sides.
            for i in 0..18i32 {
                let half = 12 + s + (i < 6) as i32 - (i > 15) as i32 * (2 * (i - 15));
                c.rect(-half, base - 3 + i, 2 * half, 1, 'w');
            }
            for (i, u) in (-13..13).step_by(4).enumerate() {
                if (i as i32 + sq(t, 2.0)) % 2 == 0 {
                    c.rect(u, base - 5, 3, 2, 'w');
                }
            }
            c.rect(-15, base + 8, 5, 4, 'w');
            c.rect(10, base + 8, 5, 4, 'w');
            c.rect(-12, base - 3, 1, 14, 's');
            c.rect(-5 + o.look.0, base + 5, 3, 5, 'k');
            c.rect(2 + o.look.0, base + 5, 3, 5, 'k');
            c.rect(-2, base + 1, 4, 3, 'k');
        }
        LowBattery => {
            let v = top + 5;
            c.rect(-9, v, 17, 9, 'w');
            c.rect(-8, v + 1, 15, 7, 'd');
            c.rect(8, v + 3, 2, 3, 'w');
            if sq(t, 1.5) == 1 {
                c.rect(-7, v + 2, 2, 5, 'r');
            }
        }
        Extinguisher => {
            // The flame dies down under the foam.
            let f = ((4.4 - t) * 3.0).clamp(0.0, 10.0) as i32;
            for i in 0..f {
                let half = (f - i) / 2 + (i + sq(t, 7.0)) % 2;
                c.rect(36 - half, i, 2 * half + 1, 1, if i < f / 3 { 'y' } else if i < 2 * f / 3 { 'o' } else { 'r' });
            }
            c.sprite(hu - 1, hv - 5, &["..kkkkk", ".kk....", ".rrr...", "rrrrr..", "rwwwr..", "rwwwr..", "rrrrr..", "RRRRR.."]);
            c.rect(hu, hv - 1, 3, 3, 'q');
        }
        Typewriter => {
            let line = (t * 1.5) as i32 % 5;
            c.rect(-6, 8, 12, 3 + line, 'w');
            for i in 0..line {
                c.rect(-5, 9 + i * 2, 9 - i % 3, 1, 's');
            }
            let slide = (t * 7.0) as i32 % 7 - 3;
            c.rect(-11 + slide, 7, 22, 2, 'd');
            c.sprite(-10, 0, &["..GGGGGGGGGGGGGGGG..", ".GGGGGGGGGGGGGGGGGG.", ".GwGwGwGwGwGwGwGwGG.", "GGGwGwGwGwGwGwGwGGGG", "GwGwGwGwGwGwGwGwGwGG", "GGGGGGGGGGGGGGGGGGGG"]);
            c.rect(-8, 1 + sq(t, 7.0), 3, 3, 'q');
            c.rect(5, 2 - sq(t, 7.0), 3, 3, 'q');
        }
        Drums => {
            c.sprite(-8, 0, &["....rrrrrrrr....", "..rrwwwwwwwwrr..", ".rwwwwwwwwwwwwr.", ".rwwwwwyywwwwwr.", ".rwwwwyyyywwwwr.", ".rwwwwwyywwwwwr.", "..rrwwwwwwwwrr..", "....rrrrrrrr...."]);
            for (u, d) in [(-25, 0), (17, 1)] {
                c.rect(u + 4, 0, 1, 15, 'S');
                c.rect(u, 15 - (sq(t, 3.0) == d) as i32, 9, 1, 'y');
            }
            c.sprite(-19, 5, &["bbbbbbbb", "bwbwbwbw", "BBBBBBBB"]);
            c.sprite(11, 5, &["bbbbbbbb", "bwbwbwbw", "BBBBBBBB"]);
            c.line(lu + 1, lv + 1, lu - 5, lv + 5 - 5 * sq(t, 3.0), 't');
            c.line(hu + 1, hv + 1, hu + 7, hv + 5 * sq(t, 3.0), 't');
            c.rect(lu, lv, 3, 3, 'q');
            c.rect(hu, hv, 3, 3, 'q');
        }
        Sax => {
            c.sprite(3, base - 3, &["kkk..........", "..Yy.........", "...yy........", "...Yyk.......", "....yy....yyy", "....Yyk..yyyy", ".....yy..Yyy.", ".....Yyyyyy..", "......YYYY..."]);
            c.rect(6 + sq(t, 3.0), base - 1, 3, 3, 'q');
            c.rect(5, base + 3, 3, 3, 'q');
        }
        Vacuum => {
            c.line(hu + 1, hv + 1, 28, 3, 'S');
            c.line(hu + 1, hv + 2, 28, 4, 's');
            c.sprite(26, 0, &["..rrrrrr..", ".rrrrrrrr.", "RRRRRRRRRR"]);
            c.sprite(-27, 0, &["..rrrrrr..", ".rrwwrrrr.", "rrrwwrrrrr", "rrrrrrrrrr", "RRRRRRRRRR", ".kk....kk."]);
            c.line(-18, 5, -9, base + 1, 'd');
            c.rect(hu, hv, 3, 3, 'q');
        }
        Binoculars => {
            let u = o.look.0;
            for k in [-8, 1] {
                c.rect(k + u, top - 9, 7, 6, 'd');
                c.rect(k + 1 + u, top - 8, 5, 4, 'c');
                c.rect(k + 2 + u, top - 6, 2, 1, 'w');
            }
            c.rect(-1 + u, top - 7, 2, 2, 'k');
            c.rect(-11 + u, top - 9, 3, 4, 'q');
            c.rect(8 + u, top - 9, 3, 4, 'q');
        }
        PaperPlane => {
            if t < 2.0 {
                c.sprite(-5, base, if t < 1.0 { &["wwwwwwwwww", "wwwwwwwwww", "wssssswwww", "wwwwwwwwww", "wwwwwwwwww"] } else { &["....ww....", "...wwsw...", "..wwwswww.", ".wwwwswwww"] });
                paws(c);
            } else {
                // A loop around the canvas and back over the head.
                let k = (t - 2.0) / 5.0;
                let a = k * TAU;
                let (u, v) = (10.0 + a.sin() * 26.0, 38.0 - (a).cos() * 18.0);
                let back = a.cos() < 0.0;
                c.sprite(u as i32 - 5, v as i32, if back { &["......wwww", "..wwwwwws.", "wwwwwwss..", "...sss...."] } else { &["wwww......", ".swwwwww..", "..sswwwwww", "....sss..."] });
            }
        }
        YoYo => {
            let (u, v) = if t < 5.0 {
                (hu + 6, hv - 1 - hop(t, 1.0, (hv - 1) as f64))
            } else {
                let a = t * 7.0;
                (hu + 14 + (a.cos() * 11.0) as i32, hv + 3 + (a.sin() * 11.0) as i32)
            };
            c.line(hu + 2, hv + 1, u, v, 'w');
            c.sprite(u - 2, v - 2, if sq(t, 6.0) == 1 { &[".rrr.", "rrrrr", "rryrr", "rrrrr", ".rrr."] } else { &[".rrr.", "rwrrr", "rryrr", "rrrwr", ".rrr."] });
            c.rect(hu, hv, 3, 3, 'q');
        }
        Rabbit => {
            if t > 3.0 {
                let up = (((t - 3.0) * 14.0) as i32).min(9);
                // The rabbit is drawn first, so the hat hides what is still inside.
                // One ear folds now and then.
                c.sprite(21, up + 4, if (t % 1.5) > 1.2 { &["ww....", "wm..ww", "wm..wm"] } else { &["ww..ww", "wm..wm", "wm..wm"] });
                c.sprite(20, up, &[".wwwwww.", "wwkwwkww", "wwwmmwww", ".wwwwww."]);
            }
            c.rect(17, 0, 13, 8, 'd');
            c.rect(17, 5, 13, 2, 'r');
            c.rect(14, 8, 19, 1, 'd');
            let k = if t < 3.0 { wave(t, 1.5, 3.0) } else { 0 };
            c.line(hu + 1, hv + 1, hu + 7, hv + 5 + k, 'k');
            c.rect(hu + 6, hv + 5 + k, 2, 2, 'w');
            c.rect(hu, hv, 3, 3, 'q');
        }
        HulaHoop => ring(c, base + 3 + wave(t, 2.0, 1.0), t, false),
        JumpRope => {
            rope(c, base, t, false);
            for u in [-14, 12] {
                c.rect(u, base + 5, 2, 4, 'r');
            }
        }
        Pogo => {
            let squeeze = (o.lift < 12) as i32;
            c.rect(-1, 0, 2, o.lift - 4, 'S');
            for v in (1..o.lift - 5).step_by(2) {
                c.rect(-2, v, 4, 1, 's');
            }
            c.rect(-7, o.lift - 1 - squeeze, 14, 2, 'g');
            c.rect(-1, base, 2, 5, 'g');
            c.rect(-9, base + 5, 18, 2, 'G');
            c.rect(-11, base + 4, 3, 3, 'q');
            c.rect(8, base + 4, 3, 3, 'q');
        }
        Dominoes => {
            for i in 0..8 {
                let u = 14 + i * 4;
                let fall = t - 3.0 - i as f64 * 0.28;
                if t < 3.0 && t < i as f64 * 0.33 {
                    continue;
                }
                if fall < 0.0 {
                    c.rect(u, 0, 2, 8, if i % 2 == 0 { 'w' } else { 'k' });
                    c.rect(u, 5, 2, 1, 'r');
                } else if fall < 0.2 {
                    c.line(u, 0, u + 4, 6, if i % 2 == 0 { 'w' } else { 'k' });
                    c.line(u + 1, 0, u + 5, 6, if i % 2 == 0 { 'w' } else { 'k' });
                } else {
                    c.rect(u + 1, i % 2, 7, 2, if i % 2 == 0 { 'w' } else { 'k' });
                }
            }
        }
        Cube => {
            let done = t > 6.4;
            let n = (t * 4.0) as usize;
            c.rect(-5, base - 1, 10, 10, 'k');
            for i in 0..9usize {
                let ch = if done { 'g' } else { ['r', 'y', 'b', 'g', 'w', 'o'][(i * 5 + n * (1 + i / 3)) % 6] };
                c.rect(-4 + 3 * (i % 3) as i32, base + 3 * (i / 3) as i32, 2, 2, ch);
            }
            c.rect(-8, base + 1 + sq(t, 4.0), 3, 3, 'q');
            c.rect(5, base + 2 - sq(t, 4.0), 3, 3, 'q');
        }
        Robot => {
            // A cardboard-silver chest and an aerial.
            c.rect(-9 - s, base, 18 + 2 * s, 4, 's');
            c.rect(-9 - s, base, 18 + 2 * s, 1, 'S');
            for (i, u) in [-6, -2, 2].into_iter().enumerate() {
                let on = (t * 4.0) as usize % 3 == i;
                c.rect(u, base + 2, 2, 1, if on { ['r', 'y', 'g'][i] } else { 'S' });
            }
            c.rect(-1, top, 1, 4, 'S');
            c.rect(-2, top + 4, 3, 2, if sq(t, 2.0) == 1 { 'r' } else { 'R' });
        }
        Moonwalk => {
            c.rect(-11, top - 1, 23, 1, 'd');
            c.rect(-7, top, 14, 5, 'd');
            c.rect(-7, top, 14, 1, 'w');
            c.rect(hu, hv, 3, 3, 'w');
        }
        Selfie => {
            c.rect(hu + 1, hv - 1, 5, 8, 'd');
            c.rect(hu + 1, hv, 1, 6, 'c');
            c.rect(hu, hv, 3, 3, 'q');
            if [2.0, 4.4].iter().any(|f| (0.0..0.25).contains(&(t - f))) {
                c.sprite(hu - 5, hv + 1, &["....w....", "....w....", "..w.w.w..", "...www...", "wwwwwwwww", "...www...", "..w.w.w..", "....w....", "....w...."]);
            }
        }
        Sneeze if t > 2.0 => {
            c.sprite(3, base + 1, &["wwww", "wsww", "wwww"]);
            c.rect(7, base + 1, 3, 3, 'q');
        }
        _ => games::front(c, b, o, t),
    }
}

fn lit_row(r: &str, ch: char) -> String {
    r.replace('l', &ch.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art;
    use crate::pet::{Act, Pet};
    use crate::world::World;
    use std::collections::HashSet;

    /// Nothing is cut off by the canvas, and every scene really moves.
    #[test]
    fn bits_fit_the_canvas_and_move() {
        let mut c = art::pet_canvas();
        let mut bad = vec![];
        for &b in Bit::ALL {
            for facing in [1.0, -1.0] {
                let mut frames = HashSet::new();
                let mut p = Pet::new(0.0, 0.0, 3.0, 1);
                p.act = Act::Bit(b);
                p.facing = facing;
                for i in 0..(b.secs() * 12.0) as i32 {
                    p.t = i as f64 / 12.0;
                    p.clock = 0.0;
                    art::draw(&mut c, &p, &World::default());
                    let edge = |x: i32, y: i32| x == 0 || y == 0 || x == art::W - 1 || y == art::H - 1;
                    if (0..art::H).any(|y| (0..art::W).any(|x| edge(x, y) && c.px[(y * art::W + x) as usize][3] != 0)) {
                        bad.push((b, p.t));
                        break;
                    }
                    frames.insert(c.px.clone());
                }
                assert!(frames.len() >= 2, "{b:?} does not move");
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
}
