//! Games with the cursor: poses, toys, bubbles and the falling star.

use super::{Eyes, Pose, sq, wave};
use crate::canvas::Canvas;
use crate::pet::play::{BITES, Food, Toy, Way};
use crate::pet::{Act, Pet};

pub(super) fn pose(a: Act, o: &mut Pose, t: f64) {
    match a {
        Act::Stalk => {
            // Crouches and wiggles before the leap.
            o.squash = 4 + sq(t, 5.0);
            o.legs = if t > 0.3 { [sq(t, 5.0), 0, 0, 1 - sq(t, 5.0)] } else { [0; 4] };
            (o.arm_l, o.arm_r) = (-3, -3);
            o.eyes = Eyes::Wide;
            o.look.0 = 2;
        }
        Act::Chew => {
            o.sit = 1;
            o.squash = sq(t, 4.0);
            (o.arm_l, o.arm_r) = (1, 1 + sq(t, 4.0));
            o.eyes = Eyes::Happy;
            o.mouth = sq(t, 4.0) == 1;
        }
        Act::Sulk => {
            o.eyes = if (t % 2.2) > 1.7 { Eyes::Open } else { Eyes::Closed };
            o.look = (if (t % 2.2) > 1.7 { -2 } else { 1 }, 1);
            (o.arm_l, o.arm_r) = (0, 0);
            o.squash = 1 + sq(t, 0.6);
        }
        Act::Puzzled => {
            o.look = (wave(t, 0.9, 2.4), -1);
            o.arm_r = 5 + sq(t, 3.0);
            o.eyes = Eyes::Wide;
        }
        Act::Beg => {
            o.lift = 2 * sq(t, 2.5);
            (o.arm_l, o.arm_r) = (5 + sq(t, 5.0), 6 - sq(t, 5.0));
            o.look.1 = 1;
            o.mouth = true;
        }
        Act::Munch => {
            (o.arm_l, o.arm_r) = (2, 3);
            o.eyes = Eyes::Happy;
            o.squash = sq(t, 3.5);
            o.mouth = sq(t, 3.5) == 1;
        }
        Act::Tickle => {
            o.eyes = Eyes::Happy;
            o.mouth = true;
            let k = sq(t, 6.0);
            o.legs = [2 * k, 2 - 2 * k, 2 * k, 2 - 2 * k];
            (o.arm_l, o.arm_r) = (1 + 2 * k, 3 - 2 * k);
        }
        Act::HighFive => {
            o.arm_r = 8 + sq(t, 1.5);
            o.arm_l = 0;
            o.eyes = Eyes::Happy;
            o.look.0 = 2;
        }
        Act::Clap => {
            o.arm_r = 9;
            o.arm_l = 5;
            o.lift = if t < 0.2 { 3 } else { 1 };
            o.eyes = Eyes::Happy;
            o.mouth = true;
        }
        Act::Bow => {
            let down = (0.3..1.3).contains(&t);
            o.squash = if down { 5 } else { 1 };
            (o.arm_l, o.arm_r) = if down { (-1, 1) } else { (5, 6) };
            o.eyes = if down { Eyes::Closed } else { Eyes::Happy };
        }
        // Hands on the edge, only the eyes above it.
        Act::Hide => {
            (o.arm_l, o.arm_r) = (2, 2);
            o.eyes = Eyes::Wide;
        }
        _ => {}
    }
}

/// Props in front of the body.
pub(super) fn front(c: &mut Canvas, a: Act, o: &Pose, t: f64) {
    let (u, v) = o.hand(true);
    match a {
        Act::Chew => feather(c, u, v - 1),
        Act::HighFive | Act::Clap => {
            // An open paw.
            c.rect(u - 1, v + 2, 5, 3, 'o');
            for i in 0..3 {
                c.rect(u - 1 + 2 * i, v + 5, 1, 2, 'o');
            }
            if a == Act::Clap && t < 0.25 {
                for (du, dv) in [(-4, 9), (1, 11), (6, 9), (8, 4)] {
                    c.rect(u + du, v + dv, 2, 2, 'y');
                }
            }
        }
        Act::Puzzled => c.sprite_raw(-2, o.top() + 5 + sq(t, 1.5), &["yyy.", "...y", "..y.", ".y..", "....", ".y.."]),
        Act::Sulk if t > 0.4 => c.sprite_raw(5, o.top() + 4, &["r.r", "...", "r.r"]),
        _ => {}
    }
}

const DIGITS: [[&str; 5]; 10] = [
    ["www", "w.w", "w.w", "w.w", "www"],
    [".w.", "ww.", ".w.", ".w.", "www"],
    ["www", "..w", "www", "w..", "www"],
    ["www", "..w", ".ww", "..w", "www"],
    ["w.w", "w.w", "www", "..w", "..w"],
    ["www", "w..", "www", "..w", "www"],
    ["www", "w..", "www", "w.w", "www"],
    ["www", "..w", "..w", ".w.", ".w."],
    ["www", "w.w", "www", "w.w", "www"],
    ["www", "w.w", "www", "..w", "www"],
];

/// The score above the head; high enough to clear any hat.
pub(super) fn badge(c: &mut Canvas, n: u32) {
    let s = n.min(999).to_string();
    let w = s.len() as i32 * 4 - 1;
    let v = 36;
    c.rect(-(w / 2) - 3, v - 2, w + 5, 9, 'd');
    for (i, d) in s.bytes().enumerate() {
        c.sprite_raw(-(w / 2) + i as i32 * 4, v, &DIGITS[(d - b'0') as usize]);
    }
}

/// Ducked behind an edge: whatever is on the other side of it is out of sight.
pub(super) fn sink(c: &mut Canvas, n: i32, way: Way) {
    let (feet, mid) = (super::H - super::FEET_FROM_BOTTOM, super::W / 2);
    let (dx, dy) = way.out();
    let (dx, dy) = (dx as i32 * n, dy as i32 * n);
    let src = std::mem::replace(&mut c.px, vec![[0; 4]; (c.w * c.h) as usize]);
    for y in 0..c.h {
        for x in 0..c.w {
            let seen = match way {
                Way::Up => y < feet,
                Way::Down => y >= feet,
                Way::Left => x < mid,
                Way::Right => x >= mid,
            };
            let (u, v) = (x + dx, y + dy);
            if seen && (0..c.w).contains(&u) && (0..c.h).contains(&v) {
                c.px[(y * c.w + x) as usize] = src[(v * c.w + u) as usize];
            }
        }
    }
}

/// The canvas of whatever the cursor holds; the cursor is in the middle.
pub const HAND: i32 = 92;
/// The canvas of a bubble or a star.
pub const SMALL: i32 = 27;

pub fn hand_canvas() -> Canvas {
    Canvas::new(HAND, HAND, HAND / 2, HAND / 2)
}

pub fn small_canvas() -> Canvas {
    Canvas::new(SMALL, SMALL, SMALL / 2, SMALL / 2 + 1)
}

fn feather(c: &mut Canvas, u: i32, v: i32) {
    c.sprite(u - 2, v - 8, &["..s..", ".cbc.", "cbsbc", "cbsbc", "mpspm", "mpspm", ".msm.", "..m.."]);
}

fn food(f: Food) -> &'static [&'static str] {
    match f {
        Food::Cookie => &["..tttt..", ".ttNttt.", "tttttNtt", "tNtttttt", "ttttNttt", "ttNttttt", ".tttttN.", "..tttt.."],
        Food::Cheese => &["......yy", "....yyyy", "..yyyYyy", "yyyyyyyy", "yYyyyyyy", "yyyyyYyy", "yyYyyyyy"],
        Food::Apple => &["...N.g..", "...Ngg..", ".rrrrrr.", "rwrrrrrr", "rwrrrrrR", "rrrrrrrR", ".rrrrrR.", "..rRRR.."],
        Food::Pizza => &["tttttttt", "nttttttn", ".yyryyy.", ".yyyyry.", "..yryy..", "..yyyy..", "...yy...", "...y...."],
        Food::Fish => &["..bbbb.b", ".bbbbbbb", "bkbbcbbb", "bbbbcbbb", ".bbbbbbb", "..bbbb.b"],
    }
}

/// What the cursor holds. The ball is a window of its own.
pub fn hand(c: &mut Canvas, p: &Pet, cursor: (f64, f64)) {
    c.clear();
    let at = |x: f64, y: f64| (((x - cursor.0) / p.scale).round() as i32, ((cursor.1 - y) / p.scale).round() as i32);
    let play = &p.play;
    match play.toy {
        Some(Toy::Feather) if !play.caught => {
            let (u, v) = at(play.tip.0, play.tip.1);
            c.line(0, 0, u, v, 's');
            feather(c, u, v);
        }
        Some(Toy::Laser) => {
            let r = 2 + sq(p.clock, 4.0);
            c.rect(-r, -r + 1, 2 * r + 1, 2 * r - 1, 'r');
            c.rect(-r + 1, -r, 2 * r - 1, 2 * r + 1, 'r');
            c.rect(-1, -1, 3, 3, 'm');
            c.rect(0, 0, 1, 1, 'w');
        }
        Some(Toy::Treat) if play.eaten < BITES => {
            // Bites come off the right side, leaving a ragged edge.
            let rows = food(play.food);
            for (j, row) in rows.iter().enumerate() {
                let left = 8 - 2 * play.eaten as usize - if play.eaten > 0 { j % 2 } else { 0 };
                c.sprite(-4, rows.len() as i32 / 2 - 1 - j as i32, &[&row[..left]]);
            }
        }
        Some(Toy::Soap) => {
            c.line(-3, -3, 3, -10, 'm');
            c.sprite(-8, -4, &[".mmmm.", "m.ccwm", "m.cccm", "mccccm", "mcccgm", ".mmmm."]);
        }
        Some(Toy::Baton) => {
            for (i, (x, y, born)) in play.trail.iter().enumerate() {
                if p.clock - born < 1.2 {
                    let (u, v) = at(*x, *y);
                    c.rect(u, v, 2, 2, if i % 3 == 0 { 'w' } else { 'y' });
                }
            }
            c.line(0, -1, 7, -8, 'n');
            c.sprite(-3, -2, &["..y..", "yywyy", ".yyy.", "yy.yy"]);
        }
        _ => {}
    }
    c.outline();
}

pub fn bubble(c: &mut Canvas, age: f64) {
    c.clear();
    let k = sq(age, 0.7);
    c.sprite(-4, -4 + k, &["..cccc..", ".c....c.", "c.ww...c", "c.w....c", "c......m", "c.....mm", ".c...mm.", "..cmmm.."]);
}

pub fn star(c: &mut Canvas, age: f64, right: bool) {
    c.clear();
    c.flip = !right;
    // The tail points back along the way.
    for i in 1..8 {
        if (i + (age * 10.0) as i32) % 3 != 0 {
            c.rect(-2 - i, 1 + i, 2, 2, if i < 4 { 'y' } else { 'w' });
        }
    }
    c.sprite(-3, -3 + sq(age, 3.0), &["...y...", "..yyy..", "yywwyyy", ".ywwyy.", "..yyy..", ".yy.yy.", ".y...y."]);
    c.outline();
}
