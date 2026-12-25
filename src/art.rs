//! All the graphics: body, poses, costumes, accessories and props.

mod places;

use crate::canvas::{Canvas, Rgba, color, rgb};
use crate::bits::Bit;
use crate::character;
use crate::pet::{Accessory, Act, Costume, Kind, Pet};
use crate::world::World;
use std::f64::consts::{PI, TAU};

mod bits;
mod games;
pub use games::STOP;
pub mod egg;
pub mod extras;
pub mod play;
pub mod yard;

/// The pet's canvas and where its feet are on it.
pub const W: i32 = 104;
pub const H: i32 = 104;
pub const FEET_FROM_BOTTOM: i32 = 28;

pub fn pet_canvas() -> Canvas {
    Canvas::new(W, H, W / 2, H - FEET_FROM_BOTTOM)
}

pub const BALL: i32 = 13;

pub fn ball_canvas() -> Canvas {
    Canvas::new(BALL, BALL, 6, BALL - 2)
}

#[derive(Clone, Copy, PartialEq)]
enum Eyes {
    Open,
    Closed,
    Happy,
    Wide,
    Heart,
    Dizzy,
    Focus,
    Sleepy,
}

struct Pose {
    lift: i32,
    squash: i32,
    legs: [i32; 4],
    /// Arm height relative to the middle of the body.
    arm_l: i32,
    arm_r: i32,
    eyes: Eyes,
    look: (i32, i32),
    /// 0: standing, 1: sitting on the floor, 2: legs hanging over an edge.
    sit: u8,
    mouth: bool,
}

/// Square wave 0/1.
fn sq(t: f64, hz: f64) -> i32 {
    ((t * hz).fract() < 0.5) as i32
}

fn wave(t: f64, hz: f64, amp: f64) -> i32 {
    ((t * hz * TAU).sin() * amp).round() as i32
}

pub fn draw_ball(c: &mut Canvas, spin: f64) {
    c.clear();
    c.pivot = 5;
    c.rot = (-(spin / (PI / 2.0)).floor() as i64).rem_euclid(4) as u8;
    c.sprite(
        -5,
        1,
        &[
            "...rrww...",
            ".rrrrwwww.",
            ".rrrrwwww.",
            "rrrrrwwwbb",
            "yyyyywbbbb",
            "yyyyywbbbb",
            "yyyywwgbbb",
            ".yywwwggg.",
            ".wwwwwggg.",
            "...wwgg...",
        ],
    );
    c.outline();
}

pub fn draw(c: &mut Canvas, p: &Pet, w: &World) {
    c.clear();
    // "Animation on twos": the pose changes 12 times a second.
    let t = (p.t * 12.0).floor() / 12.0;
    let clock = (p.clock * 12.0).floor() / 12.0;
    let teleport = p.act == Act::Balloon && p.costume == Costume::Wizard;
    c.flip = p.facing < 0.0;

    if p.act == Act::Climb && !p.leaping() {
        c.rot = if p.climb_side() > 0.0 { 1 } else { 3 };
        c.flip = p.climb_side() < 0.0;
    }
    if p.act == Act::Flip {
        c.pivot = 8;
        let k = ((t / 0.8 * 4.0) as i32).clamp(0, 4) as u8;
        c.rot = if c.flip { k % 4 } else { (4 - k % 4) % 4 };
    }
    if p.act == Act::Bit(Bit::Handstand) && t > 0.4 && t < 4.6 {
        c.pivot = 10;
        c.rot = 2;
    }
    if p.act == Act::Tickle {
        // Rolls on its back.
        c.pivot = 8;
        c.rot = 2;
    }
    if p.act == Act::Hide {
        c.rot = p.play.nook.way as u8;
    }
    if p.act == Act::Fall && (p.vx.abs() > 420.0 || p.play.flip) {
        c.pivot = 8;
        let k = (t * 9.0) as u8 % 4;
        c.rot = if p.vx > 0.0 { (4 - k) % 4 } else { k };
    }

    let pose = pose(p, w, t, clock);
    let blink_out = teleport && (t > 0.35 && sq(t, 12.0) == 0 || t > 0.55) || yard::inside(p);
    if p.sign && extras::sign_up(p) {
        extras::pole(c);
    }
    if !blink_out {
        skin(c, p, &pose, clock, true);
        back(c, p, &pose, t, clock);
        body(c, &pose);
        costume(c, p, &pose, clock);
        skin(c, p, &pose, clock, false);
        accessory(c, p, &pose, clock);
        character::draw(c, p, pose.top() - 7 + pose.look.1, pose.look.0);
        front(c, p, &pose, t);
        play::front(c, p.act, &pose, t);
    }
    if let Some(n) = p.badge() {
        play::badge(c, n);
    }
    c.outline();
    if p.sunk() > 0 {
        play::sink(c, p.sunk(), p.play.nook.way);
    }

    for q in &p.particles {
        let u = ((q.x - p.x) / p.scale).round() as i32;
        let v = ((p.y - q.y) / p.scale).round() as i32;
        particle(c, q.kind, u, v, q.age, q.age / q.life);
    }
}

fn pose(p: &Pet, w: &World, t: f64, clock: f64) -> Pose {
    let flip = if p.facing < 0.0 { -1.0 } else { 1.0 };
    let mut o = Pose {
        lift: 0,
        squash: 0,
        legs: [0; 4],
        arm_l: 0,
        arm_r: 0,
        eyes: Eyes::Open,
        look: ((p.look.0 * flip).round() as i32, p.look.1.round() as i32),
        sit: 0,
        mouth: false,
    };
    let breathe = sq(clock, 0.6);
    let step = |hz: f64| {
        let k = (p.phase / hz) as i64 % 4;
        match k {
            0 => [2, 0, 0, 2],
            2 => [0, 2, 2, 0],
            _ => [0, 0, 0, 0],
        }
    };
    let seat = if p.on_edge { 2 } else { 1 };
    match p.act {
        Act::Idle => {
            o.squash = breathe;
            if p.wobble > 0.0 {
                o.arm_l = 4 + sq(clock, 6.0);
                o.arm_r = 5 - sq(clock, 6.0);
                o.eyes = Eyes::Wide;
            }
            if character::cowering(p) {
                o.squash = 2 + breathe;
                o.eyes = Eyes::Closed;
                o.look = (0, 0);
                (o.arm_l, o.arm_r) = (-1, -1);
            }
        }
        Act::Walk => {
            o.legs = step(4.0);
            o.lift = (o.legs[0] == 0 && o.legs[1] == 0) as i32;
            o.arm_l = o.legs[0] / 2;
            o.arm_r = o.legs[1] / 2;
        }
        Act::Run | Act::Climb => {
            o.legs = step(if p.act == Act::Run { 5.0 } else { 3.5 });
            o.lift = 1 + (o.legs[0] == 0 && o.legs[1] == 0) as i32;
            o.arm_l = o.legs[0];
            o.arm_r = o.legs[1];
            if p.act == Act::Climb {
                o.look = (2, 1);
                if p.leaping() {
                    o.arm_l = 5;
                    o.arm_r = 5;
                }
            }
        }
        Act::Jump | Act::Flip => {
            o.legs = [1, 0, 0, 1];
            o.arm_l = 5;
            o.arm_r = 5;
            o.eyes = if p.act == Act::Flip { Eyes::Happy } else { Eyes::Open };
            if p.act == Act::Flip {
                o.lift = ((t / 0.85).min(1.0) * PI).sin().mul_add(16.0, 0.0) as i32;
            }
        }
        Act::Fall => {
            o.arm_l = 5 + sq(clock, 8.0);
            o.arm_r = 6 - sq(clock, 8.0);
            o.legs = [sq(clock, 8.0), 0, sq(clock, 8.0), 0];
            o.eyes = Eyes::Wide;
            o.mouth = true;
        }
        Act::Umbrella => {
            o.arm_l = 1;
            o.arm_r = 6;
            o.legs = [sq(clock, 1.5), 0, 1 - sq(clock, 1.5), 0];
            o.eyes = Eyes::Happy;
        }
        Act::Balloon => {
            o.arm_r = 6;
            o.legs = [0, sq(clock, 1.5), 0, 1 - sq(clock, 1.5)];
            if p.costume == Costume::Hero {
                o.arm_l = -1;
                o.eyes = Eyes::Focus;
            } else {
                o.eyes = Eyes::Happy;
            }
            if p.costume == Costume::Astronaut {
                o.arm_r = 0;
            }
        }
        Act::Land => {
            o.squash = 3;
            o.arm_l = -1;
            o.arm_r = -1;
        }
        Act::Held => {
            o.arm_l = 5 + sq(clock, 3.0);
            o.arm_r = 6 - sq(clock, 3.0);
            o.legs = [sq(clock, 5.0), 0, 0, sq(clock, 5.0)];
            o.eyes = Eyes::Wide;
        }
        Act::Dizzy => {
            o.eyes = Eyes::Dizzy;
            o.squash = 1 + sq(clock, 2.0);
            o.mouth = true;
        }
        Act::Sit => {
            o.sit = seat;
            o.legs = [sq(clock, 0.8), 0, 1 - sq(clock, 0.8), sq(clock, 0.5)];
            o.squash = breathe;
        }
        Act::Sleep => {
            o.sit = 1;
            o.squash = 2 + sq(clock, 0.35);
            o.eyes = Eyes::Closed;
            o.arm_l = -2;
            o.arm_r = -2;
        }
        Act::Wave => {
            o.arm_r = 4 + 2 * sq(clock, 3.0);
            o.eyes = Eyes::Happy;
        }
        Act::Love => {
            o.eyes = if t < 1.2 { Eyes::Heart } else { Eyes::Happy };
            o.lift = sq(clock, 3.0);
            o.arm_l = 1;
            o.arm_r = 1;
        }
        Act::Startle => {
            o.eyes = Eyes::Wide;
            o.lift = if t < 0.25 { 4 } else { 0 };
            o.arm_l = 5;
            o.arm_r = 5;
        }
        Act::Hop => {
            let k = (t * 2.6 * PI).sin().abs();
            o.lift = (k * 6.0) as i32;
            o.squash = if k < 0.2 { 2 } else { 0 };
            o.arm_l = (k * 6.0) as i32;
            o.arm_r = o.arm_l;
            o.eyes = Eyes::Happy;
        }
        Act::Charge => {
            o.eyes = Eyes::Happy;
            o.lift = sq(clock, 6.0);
        }
        Act::Dance => {
            let b = (t * 4.0) as i64 % 8;
            o.lift = (b % 2) as i32 * 2;
            o.squash = if b % 2 == 0 { 1 } else { 0 };
            (o.arm_l, o.arm_r) = match b / 2 {
                0 => (6, -1),
                1 => (-1, 6),
                2 => (5, 5),
                _ => (0, 0),
            };
            o.legs = if b % 2 == 0 { [0; 4] } else if b < 4 { [2, 0, 0, 0] } else { [0, 0, 0, 2] };
            o.eyes = Eyes::Happy;
        }
        Act::Guitar => {
            o.lift = sq(t, 2.0);
            o.arm_r = 1;
            o.eyes = if sq(t, 0.4) == 1 { Eyes::Happy } else { Eyes::Closed };
        }
        Act::Laptop => {
            o.sit = seat;
            o.look = (wave(t, 0.4, 1.4), -1);
            o.eyes = Eyes::Focus;
        }
        Act::Coffee => {
            let sip = (t % 2.4) > 1.5;
            o.arm_r = if sip { 4 } else { 1 };
            o.eyes = if sip { Eyes::Closed } else { Eyes::Happy };
        }
        Act::Book => {
            o.sit = seat;
            o.look = (wave(t, 0.3, 1.6), -1);
        }
        Act::Skate => {
            o.lift = 4;
            o.arm_l = 3 + sq(t, 1.5);
            o.arm_r = 3 - sq(t, 1.5);
            o.eyes = Eyes::Happy;
            if t < 0.6 {
                o.legs = [-2 * sq(t, 4.0), 0, 0, 0];
            }
        }
        Act::Fish => {
            o.sit = seat;
            o.arm_r = 1 + if t > 9.5 { 2 + sq(t, 6.0) } else { 0 };
            o.look = (2, -1);
            o.eyes = if t > 9.5 { Eyes::Wide } else { Eyes::Open };
        }
        Act::Broom => {
            o.arm_r = sq(t, 2.5);
            o.arm_l = sq(t, 2.5);
            o.look = (2, -1);
        }
        Act::Barbell => {
            let up = (t % 2.4) > 1.0;
            o.arm_l = if up { 7 } else { 1 };
            o.arm_r = o.arm_l;
            o.squash = if up { 0 } else { 2 };
            o.eyes = if up { Eyes::Closed } else { Eyes::Focus };
            o.mouth = up;
        }
        Act::Juggle => {
            o.arm_l = 2 + 2 * sq(t, 2.0);
            o.arm_r = 4 - 2 * sq(t, 2.0);
            o.look = (wave(t, 1.0, 1.5), 1);
        }
        Act::Bubbles => {
            o.arm_r = 3;
            o.look = (2, 1);
            o.mouth = true;
        }
        Act::Snowman => {
            o.arm_r = 1 + 2 * sq(t, 2.0);
            o.look = (2, 0);
            o.eyes = if t > 8.0 { Eyes::Happy } else { Eyes::Open };
        }
        Act::Gift => {
            o.look = (2, 0);
            o.eyes = if t > 2.6 { Eyes::Heart } else { Eyes::Open };
            o.arm_l = if t > 2.6 { 5 } else { 0 };
            o.arm_r = o.arm_l;
            o.lift = if t > 2.6 { 2 * sq(t, 3.0) } else { 0 };
        }
        Act::Magnify => {
            o.arm_r = 3;
            o.look = (wave(t, 0.4, 2.0), 0);
        }
        Act::Trash => {
            o.look = (2, -1);
            o.arm_r = 2 * sq(t, 3.0) - 1;
            o.arm_l = 1 - o.arm_r;
            o.squash = 1;
            o.eyes = Eyes::Focus;
        }
        Act::Kick => {
            o.legs = if t < 0.2 { [0, 0, 0, 1] } else { [0, 0, 0, 3] };
            o.eyes = Eyes::Focus;
        }
        Act::Place(pl) => places::pose(&mut o, pl, t),
        Act::Bit(b) => bits::pose(b, &mut o, t),
        Act::Build | Act::Plant | Act::Water | Act::Show | Act::Home => yard::pose(p.act, &mut o, t),
        Act::Stalk | Act::Chew | Act::Sulk | Act::Puzzled | Act::Beg | Act::Munch | Act::Tickle | Act::Hide | Act::HighFive | Act::Clap | Act::Bow => {
            play::pose(p.act, &mut o, t)
        }
        Act::Brew | Act::Serve | Act::Unbox | Act::Grumble | Act::Pat | Act::Stretch => extras::pose(p.act, &mut o, t),
    }
    if o.eyes == Eyes::Open {
        if (p.tired(w) || character::sleepy(p, w)) && matches!(p.act, Act::Idle | Act::Walk | Act::Sit) {
            o.eyes = Eyes::Sleepy;
        }
        if p.blink < 0.0 {
            o.eyes = Eyes::Closed;
        }
    }
    o
}

impl Pose {
    fn base(&self) -> i32 {
        self.lift + if self.sit > 0 { 1 } else { 4 }
    }
    /// Top of the head.
    fn top(&self) -> i32 {
        self.base() + 12 - self.squash
    }
    fn hand(&self, right: bool) -> (i32, i32) {
        let v = self.base() + 4 + if right { self.arm_r } else { self.arm_l };
        (if right { 9 + self.wide() } else { -12 - self.wide() }, v)
    }
    fn wide(&self) -> i32 {
        (self.squash + 1) / 2
    }
}

fn body(c: &mut Canvas, o: &Pose) {
    let (b, s) = (o.base(), o.wide());
    for (i, u) in [-8, -4, 2, 6].into_iter().enumerate() {
        let l = o.legs[i];
        match o.sit {
            0 => {
                // A raised leg is shorter; the foot is slightly darker.
                let foot = o.lift.min(0) + l.max(-2) + if o.lift > 1 { o.lift } else { 0 };
                c.rect(u, foot, 2, (b - foot).max(0), 'O');
            }
            1 => c.rect(u + if i < 2 { -1 } else { 1 }, 0, 2, 1, 'O'),
            _ => {
                c.rect(u, -3 + l, 2, b + 3 - l, 'O');
            }
        }
    }
    c.rect(-9 - s, b, 18 + 2 * s, 12 - o.squash, 'o');
    c.rect(-9 - s, b, 18 + 2 * s, 1, 'O');
    c.rect(-8 - s, o.top() - 1, 16 + 2 * s, 1, 'q');
    for r in [false, true] {
        let (u, v) = o.hand(r);
        c.rect(u, v, 3, 3, 'o');
        c.rect(u, v, 3, 1, 'O');
    }

    let (lx, ly) = o.look;
    let v = o.top() - 7 + ly;
    for u in [-5 + lx, 3 + lx] {
        match o.eyes {
            Eyes::Open => c.rect(u, v, 2, 4, 'k'),
            Eyes::Sleepy => c.rect(u, v, 3, 2, 'k'),
            Eyes::Closed => c.rect(u, v + 1, 3, 1, 'k'),
            Eyes::Happy => c.sprite(u - 1, v + 1, &[".kk.", "k..k"]),
            Eyes::Wide => {
                c.rect(u, v, 3, 5, 'k');
                c.rect(u + 1, v + 3, 1, 1, 'w');
            }
            Eyes::Heart => c.sprite(u - 1, v, &["r.r", "rrr", "rrr", ".r."]),
            Eyes::Dizzy => c.sprite(u - 1, v, &["k..k", ".kk.", ".kk.", "k..k"]),
            Eyes::Focus => c.rect(u, v, 2, 3, 'k'),
        }
    }
    if matches!(o.eyes, Eyes::Heart | Eyes::Happy) {
        c.rect(-8, v - 1, 2, 1, 'm');
        c.rect(6, v - 1, 2, 1, 'm');
    }
    if o.mouth {
        c.rect(-1 + lx, v - 2, 2, 2, 'R');
    }
}

/// Things behind the body.
fn back(c: &mut Canvas, p: &Pet, o: &Pose, t: f64, clock: f64) {
    let (b, top) = (o.base(), o.top());
    let moving = matches!(p.act, Act::Run | Act::Skate | Act::Balloon | Act::Fall);
    match p.costume {
        Costume::Hero | Costume::King => {
            let (a, d) = if p.costume == Costume::Hero { ('r', 'R') } else { ('p', 'P') };
            if moving {
                // The cape flutters backwards.
                for i in 0..13 {
                    let y = top - 4 - i / 3 + wave(clock + i as f64 * 0.09, 2.0, 1.4);
                    c.rect(-9 - i, y - 6, 1, 8, if i % 4 == 3 { d } else { a });
                }
            } else {
                let s = sq(clock, 0.7);
                c.rect(-11, b - 2, 22, top - b, a);
                c.rect(-12 + s, b - 3, 22, 2, d);
            }
        }
        Costume::Astronaut => {
            c.rect(-13, b + 1, 5, 9, 's');
            c.rect(-13, b + 1, 5, 2, 'S');
            c.rect(-12, b + 7, 2, 1, 'r');
            if p.act == Act::Balloon {
                c.rect(-12, b - 2 - sq(clock, 8.0), 3, 3, 'y');
                c.rect(-11, b - 4 - sq(clock, 8.0), 1, 3, 'r');
            }
        }
        Costume::Bunny => c.rect(-12, b + 1, 4, 4, 'w'),
        _ => {}
    }
    let (hu, hv) = o.hand(true);
    match p.act {
        Act::Umbrella => {
            c.rect(hu + 1, hv, 1, 18, 'N');
            let u = hu - 12;
            c.sprite(
                u,
                hv + 15,
                &[
                    "............k.............",
                    ".........rrrwwwr..........",
                    "......rrrrrwwwwwrrrr......",
                    "...wwrrrrrrwwwwwrrrrrww...",
                    "..wwwrrrrrwwwwwwwrrrrwww..",
                    ".wwwwrrrrrwwwwwwwrrrrwwww.",
                    ".ww.w.rr.r.ww.ww.r.rr.w.w.",
                ],
            );
        }
        Act::Balloon if !matches!(p.costume, Costume::Astronaut | Costume::Hero | Costume::Wizard) => {
            let s = wave(clock, 0.4, 1.6);
            c.line(hu + 1, hv + 2, hu + 1 + s, hv + 17, 'S');
            c.sprite(
                hu - 6 + s,
                hv + 16,
                &[
                    "....rrrrrr....",
                    "..rrrrrrrrrr..",
                    ".rrwwrrrrrrrr.",
                    ".rwwrrrrrrrrr.",
                    "rrwrrrrrrrrrrr",
                    "rrrrrrrrrrrrrr",
                    "rrrrrrrrrrrrrr",
                    ".rrrrrrrrrrrR.",
                    ".rrrrrrrrrrRR.",
                    "..rrrrrrrrRR..",
                    "...rrrrrRRR...",
                    "....RRRRRR....",
                    "......RR......",
                ],
            );
        }
        Act::Place(pl) => places::back(c, pl, o, t),
        Act::Bit(b) => bits::back(c, b, o, t),
        Act::Snowman => {
            let u = 15;
            if t > 0.8 {
                c.sprite(u, 0, &["..wwwwwwww..", ".wwwwwwwwww.", "wwwwwwwwwwww", "wwwwwwwwwwww", "wwwwwwwwwwws", "wwwwwwwwwwss", ".wwwwwwwsss.", "..ssssssss.."]);
            }
            if t > 3.0 {
                c.sprite(u + 1, 7, &["..wwwwww..", ".wwwwwwww.", "wwwwkwwwww", "wwwwwwwwws", "wwwwkwwwss", ".wwwwwsss."]);
            }
            if t > 5.0 {
                c.sprite(u + 2, 12, &["..wwww..", ".wwwwww.", ".wkwwkw.", ".wwyyyyy", ".wwwwws.", "..rrrr.."]);
                c.rect(u + 2, 12, 8, 1, 'r');
            }
            if t > 6.6 {
                c.sprite(u + 2, 17, &["..kkkk..", "..kkkk..", "..rrrr..", "kkkkkkkk"]);
                c.line(u, 10, u - 3, 14, 'N');
                c.line(u + 11, 10, u + 14, 14, 'N');
            }
        }
        _ => {}
    }
}

fn costume(c: &mut Canvas, p: &Pet, o: &Pose, clock: f64) {
    let (b, top, s) = (o.base(), o.top(), o.wide());
    if p.act == Act::Sleep {
        // The nightcap outranks any costume.
        c.sprite(
            -10,
            top - 1,
            &[
                "......bbbbb.........",
                "....bbbbbbbbbb......",
                "...bbybbbbbbbbbb....",
                "..bbbbbbbybbb.bbb...",
                ".bbybbbbbbbbb..bbww.",
                ".bbbbbbybbbbbb..www.",
                ".wwwwwwwwwwwwww.ww..",
            ],
        );
        return;
    }
    if let Act::Place(pl) = p.act {
        return places::hat(c, pl, o);
    }
    match p.costume {
        Costume::None => {}
        Costume::Santa => {
            c.rect(-9 - s, b, 18 + 2 * s, 3, 'r');
            c.rect(-9 - s, b + 3, 18 + 2 * s, 1, 'w');
            c.rect(-1, b, 2, 3, 'y');
            c.sprite(
                -10,
                top - 1,
                &[
                    "......rrrrrr........",
                    "....rrrrrrrrrrr.....",
                    "...rrrrrrrrrrrrrr...",
                    "..rrrrrrrrrrrR.rrr..",
                    "..rrrrrrrrrrRR..www.",
                    ".rrrrrrrrrrrrrr.www.",
                    "wwwwwwwwwwwwwwwwwww.",
                    "wwwwwwwwwwwwwwwwwwww",
                ],
            );
        }
        Costume::Wizard => {
            c.sprite(
                -12,
                top - 1,
                &[
                    "..............PP........",
                    "...........pppPP........",
                    "..........pppp..........",
                    ".........ppppp..........",
                    "........ppyppPp.........",
                    ".......ppyyyppPp........",
                    "......ppppyppppPp.......",
                    ".....ppppppppyppPp......",
                    ".....yyyyyyyyyyyyy......",
                    "pppppppppppppppppppppppp",
                    "..PPPPPPPPPPPPPPPPPPPP..",
                ],
            );
            // Beard.
            c.sprite(-5, b - 1, &["wwwwwwwwww", ".wwwwwwww.", "..wwwsww..", "...wwww..."]);
        }
        Costume::Pirate => {
            c.sprite(
                -12,
                top - 2,
                &[
                    "........dddddddd........",
                    "......dddddddddddd......",
                    "....ddddddwwwwdddddd....",
                    "...dddddddkwwkddddddd...",
                    "..ddddddddwwwwdddddddd..",
                    ".ddddddddddwwddddddddd..",
                    "yyyyyyyyyyyyyyyyyyyyyyyy",
                    ".rrrrrrrrrrrrrrrrrrrrrr.",
                ],
            );
            // Eye patch.
            let v = top - 7 + o.look.1;
            c.rect(2 + o.look.0, v, 4, 4, 'k');
            c.line(3 + o.look.0, v + 3, 8, top - 3, 'k');
        }
        Costume::Cowboy => {
            c.sprite(
                -13,
                top - 1,
                &[
                    "........nnn....nnn........",
                    ".......nnnnnnnnnnnn.......",
                    ".......nnnnnnnnnnnn.......",
                    ".......nnnnnnnnnnnN.......",
                    "n......RRRRRyyRRRRR......n",
                    "nn....nnnnnnnnnnnnnn....nn",
                    ".nnnnnnnnnnnnnnnnnnnnnnnn.",
                    "...NNNNNNNNNNNNNNNNNNNN...",
                ],
            );
            c.sprite(-7, b + 1, &["rrrrrrrrrrrrrr", "..rwrrwrrwrr..", ".....rrrr....."]);
        }
        Costume::Chef => {
            c.sprite(
                -10,
                top - 1,
                &[
                    "....wwwww..wwww.....",
                    "..wwwwwwwwwwwwwww...",
                    ".wwwwwwwwwwwwwwwwww.",
                    ".wwwwwwwwwwwwwwwwww.",
                    ".wwwwswwwwswwwswwww.",
                    "..wwwswwwwswwwswww..",
                    "...wwwwwwwwwwwwww...",
                    "...ssssssssssssss...",
                    "...wwwwwwwwwwwwww...",
                ],
            );
            c.rect(-6, b, 12, 4, 'w');
            c.rect(-2, b + 4, 4, 1, 'r');
        }
        Costume::Ninja => {
            // Mask with an eye slit.
            c.rect(-9 - s, top - 3, 18 + 2 * s, 3, 'd');
            c.rect(-9 - s, b, 18 + 2 * s, 5 - o.squash.min(3), 'd');
            c.rect(-9 - s, top - 2, 18 + 2 * s, 1, 'r');
            let k = wave(clock, 1.5, 1.4);
            c.line(-10 - s, top - 2, -15, top - 1 + k, 'r');
            c.line(-10 - s, top - 3, -14, top - 5 - k, 'r');
        }
        Costume::Astronaut => {
            // Transparent helmet: a rim around the head.
            let (l, r) = (-11 - s, 10 + s);
            c.rect(l + 2, top + 2, r - l - 3, 1, 'w');
            c.rect(l, b + 5, 1, top - b - 5, 'w');
            c.rect(r, b + 5, 1, top - b - 5, 'w');
            c.rect(l + 1, top, 1, 2, 'w');
            c.rect(r - 1, top, 1, 2, 'w');
            c.rect(r - 3, top - 2, 1, 2, 'c');
            c.rect(r - 4, top, 2, 1, 'c');
            c.rect(-9 - s, b, 18 + 2 * s, 4, 'w');
            c.rect(-9 - s, b, 18 + 2 * s, 1, 's');
            c.rect(-4, b + 1, 2, 2, 'r');
            c.rect(-1, b + 1, 2, 2, 'b');
            c.rect(2, b + 1, 2, 2, if sq(clock, 1.0) == 1 { 'g' } else { 'G' });
            c.rect(6, top + 3, 1, 3, 's');
            c.rect(5, top + 6, 3, 2, 'r');
        }
        Costume::Detective => {
            c.sprite(
                -12,
                top - 1,
                &[
                    "..........nn............",
                    ".......ttntntntt........",
                    ".....tntntntntntnt......",
                    "....ntntntntntntntn.....",
                    "....tntntntntntntnt.....",
                    "....NNNNNNNNNNNNNNN.....",
                    ".nnnnnnnnnnnnnnnnnnnnnn.",
                    "nnnn................nnnn",
                ],
            );
        }
        Costume::King => {
            c.sprite(
                -8,
                top - 1,
                &[
                    "y......yy......y",
                    "yy....yyyy....yy",
                    "yyy..yyyyyy..yyy",
                    "yyyyyyyyyyyyyyyy",
                    "yyryyyybbyyyyryy",
                    "YYYYYYYYYYYYYYYY",
                ],
            );
        }
        Costume::Hero => {
            // The eye mask is drawn over the face; the pupils are white slits.
            let v = top - 7;
            c.rect(-9 - s, v - 1, 18 + 2 * s, 6, 'B');
            c.rect(-6 + o.look.0, v + 1 + o.look.1, 3, 2, 'w');
            c.rect(3 + o.look.0, v + 1 + o.look.1, 3, 2, 'w');
            c.sprite(-3, b, &["yyyyyy", "yyrryy", ".yryy.", "..yy.."]);
        }
        Costume::Party => {
            c.sprite(
                -6,
                top - 1,
                &[
                    ".....yy.....",
                    "....yyyy....",
                    ".....mm.....",
                    "....mmcc....",
                    "....mccm....",
                    "...mccmmc...",
                    "...ccmmcc...",
                    "..ccmmccmm..",
                    "..cmmccmmc..",
                    ".mmmccmmccc.",
                ],
            );
        }
        Costume::Viking => {
            c.sprite(
                -13,
                top - 2,
                &[
                    ".ww....................ww.",
                    "ww.....................www",
                    "www......ssssssss......www",
                    "wwww...ssssssssssss...wwww",
                    ".wwwwssssssssssssssswwwww.",
                    "..wwwssssssssssssssswwww..",
                    "....YYYYYYYYYYYYYYYYYY....",
                    "....yYyYyYyYyYyYyYyYyY....",
                ],
            );
            c.sprite(-7, b - 1, &["yyy........yyy", "yYyyyyyyyyyyYy", ".yyyYyyyyYyyy.", "..yyy.yy.yyy.."]);
        }
        Costume::Bunny => {
            let k = sq(clock, 0.5);
            c.sprite(
                -7,
                top - 1 - k,
                &[
                    ".www......www.",
                    "wwmww....wwmww",
                    "wmmmw....wmmmw",
                    "wmmmw....wmmmw",
                    "wmmmw....wmmmw",
                    "wmmmw....wmmmw",
                    "wmmmw....wmmmw",
                    "wwmww....wwmww",
                    ".www......www.",
                ],
            );
            c.rect(-1 + o.look.0, top - 8, 2, 1, 'M');
            c.rect(-1, b + 1, 2, 2, 'w');
        }
        Costume::Pumpkin => {
            c.sprite(
                -11,
                top - 2,
                &[
                    "...........GG.........",
                    "..........GG..........",
                    ".....YYYyyGGyyYYY.....",
                    "...YYYYYyyyyyyYYYYY...",
                    "..YYYYYyyyyyyyyYYYYY..",
                    "..YYYYyyyyyyyyyyYYYY..",
                    ".YYYYY..yYYYYy..YYYYY.",
                ],
            );
            c.rect(-9 - s, b, 18 + 2 * s, 2, 'g');
        }
    }
}

/// A costume from a file: layers behind or in front of the body.
fn skin(c: &mut Canvas, p: &Pet, o: &Pose, clock: f64, behind: bool) {
    if let Some(s) = &p.skin {
        // The nightcap and scene hats outrank a costume from a file.
        let asleep = matches!(p.act, Act::Sleep | Act::Place(_));
        let fit = crate::skins::Fit { base: o.base(), squash: o.squash, wide: o.wide(), look: o.look, asleep };
        s.draw(c, &fit, clock, behind);
    }
}

fn accessory(c: &mut Canvas, p: &Pet, o: &Pose, clock: f64) {
    let (b, top, s) = (o.base(), o.top(), o.wide());
    let (lx, ly) = o.look;
    let v = top - 7 + ly.min(0);
    match p.worn() {
        Accessory::None => {}
        Accessory::Sunglasses => {
            c.rect(-9 - s, v + 3, 18 + 2 * s, 1, 'k');
            for u in [-7, 2] {
                c.rect(u + lx.min(1), v, 6, 4, 'k');
                c.rect(u + 1 + lx.min(1), v + 2, 2, 1, 'S');
            }
        }
        Accessory::Glasses => {
            for u in [-8 + lx, 1 + lx] {
                c.rect(u + 1, v + 5, 5, 1, 'd');
                c.rect(u + 1, v - 1, 5, 1, 'd');
                c.rect(u, v, 1, 5, 'd');
                c.rect(u + 6, v, 1, 5, 'd');
            }
            c.rect(-1 + lx, v + 2, 2, 1, 'd');
        }
        Accessory::Scarf => {
            c.rect(-10 - s, b + 1, 20 + 2 * s, 3, 'g');
            for i in 0..5 {
                c.rect(-9 + i * 4, b + 1, 2, 3, 'w');
            }
            let k = wave(clock, 0.8, 1.0);
            c.rect(-8 + k.min(0), b - 4, 4, 5, 'g');
            c.rect(-8 + k.min(0), b - 4, 4, 1, 'w');
        }
        Accessory::Bowtie => c.sprite(-5, b, &["bb......bb", "bbbbBBbbbb", "bbbbBBbbbb", "bb......bb"]),
        Accessory::Flower => {
            c.sprite(-11, top - 3, &["..mm..", "mmmmmm", ".myym.", ".myym.", "mmmmmm", "..mm.."]);
        }
        Accessory::Headphones => {
            c.rect(-9 - s, top, 18 + 2 * s, 2, 'd');
            for u in [-12 - s, 9 + s] {
                c.rect(u, top - 8, 3, 7, 'b');
                c.rect(u, top - 8, 3, 1, 'B');
            }
            c.rect(-10 - s, top - 2, 1, 3, 'd');
            c.rect(9 + s, top - 2, 1, 3, 'd');
        }
        Accessory::Mustache => {
            c.sprite(-6 + lx, top - 10, &[".NNNN..NNNN.", "NNNNNNNNNNNN", "N..NN..NN..N"]);
        }
    }
}

/// Props in the hands and in front of the body.
fn front(c: &mut Canvas, p: &Pet, o: &Pose, t: f64) {
    let (b, top) = (o.base(), o.top());
    let (hu, hv) = o.hand(true);
    match p.act {
        Act::Place(pl) => places::front(c, pl, o, t),
        Act::Bit(b) => bits::front(c, b, o, t),
        Act::Laptop => {
            c.rect(-9, 0, 18, 1, 'S');
            c.rect(-8, 1, 16, 8, 's');
            c.rect(-8, 8, 16, 1, 'w');
            c.rect(-1, 4, 2, 2, 'o');
            // The hands tap the keys.
            c.rect(-11, 1 + sq(t, 7.0), 3, 3, 'q');
            c.rect(8, 2 - sq(t, 7.0), 3, 3, 'q');
        }
        Act::Guitar => {
            c.line(2, b + 4, 14, b + 11, 'N');
            c.line(2, b + 3, 14, b + 10, 'N');
            c.rect(14, b + 10, 3, 3, 'k');
            c.sprite(-9, b - 2, &["...RRRRR.....", ".RrrrrrrRRR..", "RrrrrrrrrrrR.", "RrrrkkkrrrrrR", "RrrrkkkrrrrrR", "RrrrrrrrrrrR.", ".RrrrrrrRRR..", "...RRRRR....."]);
            c.rect(-5 + 2 * sq(t, 5.0), b + 1 + 2 * sq(t, 5.0), 3, 3, 'q');
            c.rect(10, b + 7, 3, 3, 'q');
        }
        Act::Coffee => {
            c.sprite(hu, hv, &["nnnnnn..", "wwwwwwww", "wwwwww.w", "wwwwwwww", "swwwws.."]);
            c.rect(hu, hv, 2, 3, 'q');
        }
        Act::Book => {
            let turn = (t % 2.5) > 2.2;
            c.sprite(-9, b, &["wwwwwwww..wwwwwwww", "bwwwwwwwwwwwwwwwwb", "bwssssswwsssssswwb", "bwwwwwwwwwwwwwwwwb", "bwsssswwwssssswwwb", "bbbbbbbbbbbbbbbbbb"]);
            if turn {
                c.rect(0, b + 2, 3, 6, 'w');
            }
            c.rect(-11, b + 1, 3, 3, 'q');
            c.rect(8, b + 1, 3, 3, 'q');
        }
        Act::Skate => {
            c.sprite(-13, 0, &["bb......................bb", ".bbbbbbbbbbbbbbbbbbbbbbbb.", "....kkk............kkk....", "....kwk............kwk...."]);
        }
        Act::Fish => {
            let bite = t > 9.5;
            let bend = if bite { 2 + sq(t, 6.0) } else { 0 };
            let (tu, tv) = (hu + 15, hv + 9 - bend);
            c.line(hu + 1, hv + 1, tu, tv, 'N');
            // On an edge the line drops below it; on the floor it stays above.
            let deep = if p.on_edge { -20 } else { 2 };
            let down = if t < 1.2 {
                tv - ((tv - deep) as f64 * t / 1.2) as i32
            } else if t > 11.0 {
                deep + ((t - 11.0) / 1.6 * (tv - 9 - deep) as f64) as i32
            } else {
                deep + wave(t, if bite { 4.0 } else { 0.4 }, 1.0)
            };
            c.line(tu, tv, tu, down, 'w');
            if t > 11.0 {
                yard::hang(c, p.chore.catch, tu, down);
            } else {
                c.rect(tu - 1, down, 3, 2, 'r');
                c.rect(tu - 1, down - 1, 3, 1, 'w');
            }
        }
        Act::Broom => {
            let k = 3 * sq(t, 2.5);
            c.line(7, b + 11, 12 + k, 5, 'n');
            c.line(8, b + 11, 13 + k, 5, 'n');
            c.sprite(8 + k, 0, &["..rrrrr..", "..yyyyy..", ".yyYyYyy.", ".yYyyYyy.", "yyYyYyYyy"]);
            c.rect(8, b + 6, 3, 3, 'q');
        }
        Act::Barbell => {
            let v = hv + 2;
            c.rect(-19, v, 38, 1, 'S');
            for (u, h) in [(-19, 9), (-17, 7), (15, 7), (17, 9)] {
                c.rect(u, v - h / 2, 2, h, if h == 9 { 'k' } else { 'r' });
            }
            let (lu, lv) = o.hand(false);
            c.rect(lu, lv + 1, 3, 3, 'q');
            c.rect(hu, hv + 1, 3, 3, 'q');
        }
        Act::Juggle => {
            for (i, ch) in ['r', 'y', 'b', 'g'].into_iter().enumerate() {
                let k = (t * 0.9 + i as f64 / 4.0).fract();
                let u = (-(k * TAU).cos() * 11.0) as i32;
                let v = b + 7 + if k < 0.5 { ((k * TAU).sin() * 24.0) as i32 } else { 0 };
                if k < 0.5 {
                    c.rect(u - 1, v + 1, 4, 2, ch);
                    c.rect(u, v, 2, 4, ch);
                } else {
                    c.rect(u, v + 1, 3, 3, ch);
                }
            }
        }
        Act::Bubbles => {
            c.rect(hu + 1, hv, 1, 6, 'g');
            c.sprite(hu - 1, hv + 5, &[".ggg.", "g...g", "g...g", ".ggg."]);
        }
        Act::Magnify => {
            let u = hu - 10 + wave(t, 0.4, 3.0);
            c.sprite(u, top - 9, &["..yyyyy..", ".ycccccy.", "yccwcccc", "yccccccy", "ycckkccy", "ycckkccy", ".yccccy..", "..yyyyn..", ".......nn", "........n"]);
            c.rect(u + 8, top - 10, 3, 3, 'q');
        }
        Act::Gift => {
            let open = t > 2.6;
            let shake = if t > 1.4 && !open { wave(t, 6.0, 1.2) } else { 0 };
            let u = 11 + shake;
            c.sprite(u, 0, &["ggggyyyggggg", "ggggyyyggggg", "ggggyyyggggg", "yyyyyyyyyyyy", "ggggyyyggggg", "GGGGYYYGGGGG"]);
            let v = if open { 15 + sq(t, 2.0) } else { 6 };
            c.sprite(u - 1, v, &["...yy....yy...", "..y..yyyy..y..", "gggggyyyyggggg", "GGGGGYYYYGGGGG"]);
        }
        Act::Charge => {
            let (lu, lv) = o.hand(false);
            c.line(lu - 12, lv - 5, lu - 3, lv + 1, 'd');
            c.sprite(lu - 4, lv - 1, &["..ss.", "sswww", "..www", "sswww", "..ss."]);
            c.sprite(-3, b + 1, &["...yy", "..yy.", ".yyyy", "..yy.", ".yy.."]);
        }
        Act::Trash => {
            c.sprite(9, 0, &[".ssssssss.", "sSsSsSsSss", ".sSsSsSss.", ".sSsSsSss.", ".sSsSsSss.", "..sSsSss..", "..ssssss.."]);
        }
        Act::Build | Act::Plant | Act::Water | Act::Show => yard::front(c, p, o, t),
        Act::Brew | Act::Serve | Act::Unbox => extras::front(c, p.act, o, t),
        Act::Walk if p.cargo => extras::cargo(c, o),
        _ => {}
    }
}

fn particle(c: &mut Canvas, k: Kind, u: i32, v: i32, age: f64, life: f64) {
    let one = |c: &mut Canvas, col: Option<Rgba>| {
        if let Some(col) = col {
            c.raw(u, v, col);
        }
    };
    match k {
        Kind::Heart => {
            if life > 0.75 {
                c.sprite_raw(u - 1, v, &["r.r", "rrr", ".r."]);
            } else {
                c.sprite_raw(u - 2, v, &["rr.rr", "rwrrr", "rrrrr", ".rrr.", "..r.."]);
            }
        }
        Kind::Note => {
            let ch: &[&str] = if (u + 60) % 2 == 0 {
                &["..pp.", "..p.p", "..p..", "ppp..", "ppp.."]
            } else {
                &["bbbbb", "b...b", "b...b", "bb.bb", "bb.bb"]
            };
            c.sprite_raw(u - 2, v, ch);
        }
        Kind::Zzz => {
            if life < 0.35 {
                c.sprite_raw(u, v, &["bbb", ".b.", "bbb"]);
            } else {
                c.sprite_raw(u, v, &["bbbbb", "...b.", "..b..", ".b...", "bbbbb"]);
            }
        }
        Kind::Sweat => c.sprite_raw(u, v, &["c.", "cc", "bb"]),
        Kind::Star => {
            if life > 0.65 {
                one(c, color('y'));
            } else {
                c.sprite_raw(u - 1, v - 1, &[".y.", "ywy", ".y."]);
            }
        }
        Kind::Dust => {
            let a = ((1.0 - life) * 200.0) as u8;
            let m = |x: u8| (x as u16 * a as u16 / 255) as u8;
            let n = if life < 0.4 { 3 } else { 2 };
            for i in 0..n {
                for j in 0..n {
                    c.raw(u + i, v + j, [m(214), m(203), m(190), a]);
                }
            }
        }
        Kind::Steam => {
            let a = ((1.0 - life) * 170.0) as u8;
            for (i, j) in [(0, 0), (1, 1), (0, 2), (1, 0)] {
                c.raw(u + i, v + j, [a, a, a, a]);
            }
        }
        Kind::Spark => {
            one(c, color(if sq(age, 10.0) == 1 { 'y' } else { 'r' }));
            c.raw(u + 1, v, rgb(0xf8cb4a));
        }
        Kind::Confetti(i) => {
            let ch = ['r', 'y', 'g', 'b', 'm', 'c'][i as usize % 6];
            c.sprite_raw(u, v, &[&ch.to_string().repeat(1 + sq(age, 4.0) as usize)]);
            c.sprite_raw(u, v - 1, &[&ch.to_string()]);
        }
        Kind::Snow => c.sprite_raw(u, v, &["ww", "ws"]),
        Kind::Bubble => {
            if life > 0.92 {
                c.sprite_raw(u - 2, v, &["c...c", ".....", "c...c"]);
            } else {
                c.sprite_raw(u - 2, v, &[".cbc.", "cw..c", "b...b", "c...m", ".cbm."]);
            }
        }
        Kind::Paper => c.sprite_raw(u - 1, v, &["www", "wsw", "www", "wsw"]),
        Kind::Leaf(i) => c.sprite_raw(u - 1, v, &extras::leaf(i, sq(age, 1.3) == 1)),
        Kind::Petal => c.sprite_raw(u, v, if sq(age, 1.5) == 1 { &["mm", ".m"] } else { &["m.", "mm"] }),
        Kind::Scribble => c.sprite_raw(u - 3, v, if sq(age, 5.0) == 1 { &["r.r.r", ".rrr.", "rrrrr", ".rrr.", "r.r.r"] } else { &["..r..", "r.r.r", ".rRr.", "r.r.r", "..r.."] }),
        Kind::Bang => c.sprite_raw(u - 1, v, &["yyy", "yyy", "yyy", ".y.", "...", ".y."]),
    }
}
