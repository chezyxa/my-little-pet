//! The pet's brain and physics. This module knows nothing about macOS: world in, state and effects out.

use crate::finds::Spot;
use crate::bits::{self, Bit};
use crate::places::{self, Place};
use crate::character::{Character, Whim};
use crate::skins::Skin;
use crate::world::{WALL, Seg, Support, World};
use std::f64::consts::TAU;
use std::rc::Rc;

mod chores;
mod extras;
pub use extras::{Nudge, Pep};

const G: f64 = 1500.0;

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
    pub fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[((self.f() * xs.len() as f64) as usize).min(xs.len() - 1)]
    }
    pub fn weighted<T: Copy>(&mut self, xs: &[(f64, T)]) -> Option<T> {
        let total: f64 = xs.iter().map(|x| x.0).sum();
        let mut r = self.f() * total;
        for (w, v) in xs {
            r -= w;
            if r <= 0.0 && *w > 0.0 {
                return Some(*v);
            }
        }
        None
    }
}

macro_rules! choices {
    ($(#[$m:meta])* $name:ident { $($v:ident = $label:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($v),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),*];
            #[allow(dead_code)]
            pub fn label(self) -> &'static str { match self { $($name::$v => $label),* } }
            #[allow(dead_code)]
            pub fn key(self) -> &'static str { match self { $($name::$v => stringify!($v)),* } }
            #[allow(dead_code)]
            pub fn from_key(s: &str) -> Option<Self> { Self::ALL.iter().copied().find(|x| x.key() == s) }
        }
    };
}

pub mod play;

choices!(Costume {
    None = "No costume",
    Santa = "Santa",
    Wizard = "Wizard",
    Pirate = "Pirate",
    Cowboy = "Cowboy",
    Chef = "Chef",
    Ninja = "Ninja",
    Astronaut = "Astronaut",
    Detective = "Detective",
    King = "King",
    Hero = "Superhero",
    Party = "Party",
    Viking = "Viking",
    Bunny = "Bunny",
    Pumpkin = "Pumpkin",
});

choices!(Accessory {
    None = "No accessory",
    Sunglasses = "Sunglasses",
    Glasses = "Round glasses",
    Scarf = "Scarf",
    Bowtie = "Bow tie",
    Flower = "Flower",
    Headphones = "Headphones",
    Mustache = "Moustache",
});

choices!(
    /// Tricks that can be started from the menu.
    Trick {
        Dance = "Dance",
        Flip = "Somersault",
        Guitar = "Guitar",
        Laptop = "Laptop",
        Coffee = "Coffee",
        Book = "Book",
        Skate = "Skateboard",
        Fish = "Fishing",
        Broom = "Sweeping",
        Barbell = "Barbell",
        Juggle = "Juggling",
        Bubbles = "Soap bubbles",
        Snowman = "Snowman",
        Gift = "Gift",
        Place = "App scene",
        Balloon = "Balloon",
        Climb = "Climb a window",
        Sleep = "Sleep",
    }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Idle,
    Walk,
    Run,
    Jump,
    Fall,
    Umbrella,
    Land,
    Held,
    Dizzy,
    Climb,
    Balloon,
    Sit,
    Sleep,
    Wave,
    Love,
    Startle,
    Hop,
    Charge,
    Magnify,
    Trash,
    /// The scene for the app underfoot.
    Place(Place),
    Kick,
    Dance,
    Flip,
    Guitar,
    Laptop,
    Coffee,
    Book,
    Skate,
    Fish,
    Broom,
    Barbell,
    Juggle,
    Bubbles,
    Snowman,
    Gift,
    Build,
    Plant,
    Water,
    /// Shows off a find.
    Show,
    /// Sleeps in the house.
    Home,
    /// Boils the kettle.
    Brew,
    /// Brought the finished tea.
    Serve,
    Unbox,
    Grumble,
    /// Pats the snail.
    Pat,
    /// Yawns and stretches.
    Stretch,
    /// Crouches before a leap.
    Stalk,
    /// Caught the feather.
    Chew,
    Sulk,
    /// Where did it go?
    Puzzled,
    Beg,
    Munch,
    Tickle,
    /// Ducked behind the edge of a window, the Dock or the screen.
    Hide,
    HighFive,
    /// The moment of a high five.
    Clap,
    Bow,
    /// One of the little scenes.
    Bit(Bit),
}

impl Act {
    /// The pet stands on a surface and rides along with it.
    pub fn grounded(self) -> bool {
        !matches!(
            self,
            Act::Jump | Act::Fall | Act::Umbrella | Act::Held | Act::Climb | Act::Balloon | Act::Hide
        )
    }
}

/// What to do on reaching the target.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Next {
    Decide,
    Do(Act, f64),
    JumpTo(f64, f64),
    Climb(u32, f64),
    HopOff,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Heart,
    Note,
    Zzz,
    Sweat,
    Star,
    Dust,
    Spark,
    Confetti(u8),
    Snow,
    Bubble,
    Steam,
    Paper,
    Bang,
    Leaf(u8),
    Petal,
    /// Grumbling.
    Scribble,
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub age: f64,
    pub life: f64,
}

#[derive(Default, Clone, Copy)]
pub struct Ball {
    pub active: bool,
    pub held: bool,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub spin: f64,
    pub bored: f64,
    /// Has just touched something below.
    pub fell: bool,
}

pub struct Pet {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub scale: f64,
    pub facing: f64,
    pub act: Act,
    pub t: f64,
    pub dur: f64,
    pub phase: f64,
    pub clock: f64,
    pub blink: f64,
    pub support: Option<Support>,
    pub costume: Costume,
    /// Costume from a file; while it is worn, `costume` is None.
    pub skin: Option<Rc<Skin>>,
    /// What to choose from when changing on its own.
    pub skins: Vec<Rc<Skin>>,
    pub accessory: Accessory,
    pub auto_costume: bool,
    pub particles: Vec<Particle>,
    pub effects: Vec<crate::home::Event>,
    pub ball: Ball,
    pub rng: Rng,
    pub energy: f64,
    pub look: (f64, f64),
    /// Sits on the edge of a window or the Dock, so the legs can hang.
    pub on_edge: bool,
    pub wobble: f64,
    pub character: Character,
    next: Next,
    target: f64,
    anchor: Option<(f64, f64)>,
    ignore: Option<Support>,
    climb: (u32, f64),
    fall_from: f64,
    emit: f64,
    stroke: f64,
    last_cursor: (f64, f64),
    pokes: f64,
    outfit_in: f64,
    was_charging: Option<bool>,
    was_away: bool,
    was_music: bool,
    /// When it last played an app scene.
    place_at: f64,
    jump_plan: Option<(f64, f64)>,
    pub chore: chores::Chore,
    pub play: play::Play,
    pub quiet: bool,
    pub pep: Pep,
    /// Carrying a box.
    pub cargo: bool,
    /// Tea must be served as soon as it lands.
    tea: bool,
    /// Until when the headphones stay on.
    phones: f64,
    /// There is a sign on its back.
    pub sign: bool,
    season_in: f64,
    /// Little scenes played lately, oldest first.
    recent: Vec<Bit>,
}

impl Pet {
    pub fn new(x: f64, y: f64, scale: f64, seed: u64) -> Self {
        Pet {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            scale,
            facing: 1.0,
            act: Act::Umbrella,
            t: 0.0,
            dur: 99.0,
            phase: 0.0,
            clock: 0.0,
            blink: 2.0,
            support: None,
            costume: Costume::None,
            skin: None,
            skins: vec![],
            accessory: Accessory::None,
            auto_costume: true,
            particles: vec![],
            effects: vec![],
            ball: Ball::default(),
            rng: Rng::new(seed),
            energy: 1.0,
            look: (0.0, 0.0),
            on_edge: false,
            wobble: 0.0,
            character: Character::default(),
            next: Next::Decide,
            target: x,
            anchor: None,
            ignore: None,
            climb: (0, 1.0),
            fall_from: y,
            emit: 0.0,
            stroke: 0.0,
            last_cursor: (0.0, 0.0),
            pokes: 0.0,
            outfit_in: 1.0,
            was_charging: None,
            was_away: false,
            was_music: false,
            place_at: -1e9,
            jump_plan: None,
            chore: Default::default(),
            play: Default::default(),
            quiet: false,
            pep: Pep::Normal,
            cargo: false,
            tea: false,
            phones: 0.0,
            sign: false,
            season_in: 3.0,
            recent: vec![],
        }
    }

    /// Whether the cursor hit the body.
    pub fn hit(&self, x: f64, y: f64) -> bool {
        if self.sunk() > 12 {
            return false;
        }
        let s = self.scale;
        let (cx, cy) = self.center();
        (x - cx).abs() < 12.0 * s && (y - cy).abs() < 10.0 * s
    }

    fn center(&self) -> (f64, f64) {
        let s = self.scale;
        if self.act == Act::Climb && !self.leaping() {
            (self.x - self.climb.1 * 8.0 * s, self.y)
        } else if self.act == Act::Hide {
            // The part that sticks out.
            let (dx, dy) = self.play.nook.way.out();
            (self.x + dx * 6.0 * s, self.y + dy * 6.0 * s)
        } else {
            (self.x, self.y - 8.0 * s)
        }
    }

    pub fn climb_side(&self) -> f64 {
        self.climb.1
    }

    /// At the start of a climb the pet jumps onto the wall from below.
    pub fn leaping(&self) -> bool {
        self.act == Act::Climb && self.vy < -200.0
    }

    /// Stay exactly here while the menu is open: finish the gesture, but start nothing new.
    /// In the air the pet simply hangs until the menu closes.
    pub fn stand_by(&mut self, dt: f64) {
        self.clock += dt;
        if self.support.is_none() {
            return;
        }
        if matches!(self.act, Act::Walk | Act::Run | Act::Skate | Act::Hop | Act::Kick) {
            self.set(Act::Idle, 1.0);
        }
        self.t = (self.t + dt).min((self.dur - 0.01).max(self.t));
    }

    fn set(&mut self, act: Act, dur: f64) {
        if !matches!(act, Act::Walk | Act::Unbox) {
            self.cargo = false;
        }
        self.act = act;
        self.t = 0.0;
        self.dur = dur;
        self.emit = 0.0;
        if act == Act::Fish {
            self.bite();
        }
        if act.grounded() && !matches!(act, Act::Walk | Act::Run | Act::Skate) {
            self.next = Next::Decide;
        }
    }

    fn puff(&mut self, kind: Kind, n: usize, speed: f64) {
        let (cx, cy) = self.center();
        for _ in 0..n {
            let a = self.rng.range(0.0, TAU);
            let v = self.rng.range(0.3, 1.0) * speed;
            let c = self.rng.range(0.0, 6.0) as u8;
            let kind = if let Kind::Confetti(_) = kind { Kind::Confetti(c) } else { kind };
            let life = self.rng.range(0.6, 1.4);
            self.spawn(kind, cx, cy, a.cos() * v, a.sin() * v - speed * 0.3, life);
        }
    }

    fn spawn(&mut self, kind: Kind, x: f64, y: f64, vx: f64, vy: f64, life: f64) {
        if self.particles.len() < 90 {
            self.particles.push(Particle { kind, x, y, vx, vy, age: 0.0, life });
        }
    }

    /// A particle in logical pixels relative to the feet (respecting direction).
    fn at(&mut self, kind: Kind, u: f64, v: f64, vx: f64, vy: f64, life: f64) {
        let (x, y) = (self.x + u * self.facing * self.scale, self.y - v * self.scale);
        self.spawn(kind, x, y, vx * self.facing, vy, life);
    }

    fn seg(&self, w: &World) -> Option<Seg> {
        let on = self.support?;
        w.segs.iter().copied().find(|s| s.on == on && self.x >= s.x0 - 4.0 && self.x <= s.x1 + 4.0)
    }

    fn go(&mut self, x: f64, run: bool, next: Next) {
        self.set(if run { Act::Run } else { Act::Walk }, 30.0);
        self.target = x;
        self.next = next;
    }

    fn fall(&mut self, ignore: Option<Support>) {
        self.set(Act::Fall, 99.0);
        self.support = None;
        self.ignore = ignore;
        self.fall_from = self.y;
    }

    fn jump_to(&mut self, tx: f64, ty: f64) {
        let apex = (self.y.min(ty) - 34.0).min(self.y - 34.0);
        let vy = -(2.0 * G * (self.y - apex)).sqrt();
        let time = -vy / G + (2.0 * (ty - apex).max(0.0) / G).sqrt();
        self.vx = (tx - self.x) / time;
        self.vy = vy;
        if self.vx.abs() > 5.0 {
            self.facing = self.vx.signum();
        }
        self.at(Kind::Dust, -4.0, 1.0, -20.0, -15.0, 0.4);
        self.at(Kind::Dust, 4.0, 1.0, 20.0, -15.0, 0.4);
        self.set(Act::Jump, 99.0);
        // When hopping down, do not land back on our own window.
        self.ignore = self.support.filter(|s| matches!(s, Support::Window(_)) && ty > self.y + 1.0);
        self.support = None;
        self.fall_from = apex;
    }

    // ---- outside events ----

    pub fn grab(&mut self) {
        self.character.thrown = false;
        self.set(Act::Held, 1e9);
        self.support = None;
        self.vx = 0.0;
        self.vy = 0.0;
    }

    pub fn drag(&mut self, x: f64, y: f64, dt: f64) {
        let (nx, ny) = (x, y + 13.0 * self.scale);
        let k = (dt * 14.0).min(1.0);
        self.vx += ((nx - self.x) / dt.max(0.004) - self.vx) * k;
        self.vy += ((ny - self.y) / dt.max(0.004) - self.vy) * k;
        self.x = nx;
        self.y = ny;
        self.sway(dt);
    }

    pub fn release(&mut self) {
        self.let_go();
        let v = (self.vx.hypot(self.vy)).max(1.0);
        self.character.thrown = v > 900.0;
        let k = (1500.0 / v).min(1.0);
        self.vx *= k;
        self.vy *= k;
        self.fall(None);
    }

    pub fn poke(&mut self) {
        if self.act == Act::Serve {
            return self.love();
        }
        match self.act {
            Act::HighFive => return self.slap(),
            Act::Clap => return,
            Act::Hide => return self.found(),
            _ => {}
        }
        self.pokes += 1.0;
        self.vx = 0.0;
        self.vy = 0.0;
        if self.support.is_none() {
            return self.fall(None);
        }
        if self.pokes > 5.0 {
            self.pokes = 0.0;
            self.puff(Kind::Star, 5, 60.0);
            self.character.hurt();
            return self.set(Act::Dizzy, 2.5);
        }
        let trust = self.character.traits.trust;
        if self.rng.chance(trust.abs() * 0.7) {
            return if trust < 0.0 { self.shy_away(self.x + self.facing) } else { self.love() };
        }
        match self.rng.pick(&[0, 1, 2, 3, 4]) {
            0 => self.set(Act::Wave, 1.8),
            1 => self.set(Act::Hop, 1.4),
            2 => self.set(Act::Flip, 0.9),
            3 => self.love(),
            _ => self.startle(),
        }
    }

    fn love(&mut self) {
        let d = 2.2 + self.character.traits.trust;
        self.set(Act::Love, d);
        self.energy = (self.energy + 0.05).min(1.0);
    }

    fn startle(&mut self) {
        self.set(Act::Startle, 0.9);
        self.at(Kind::Bang, 0.0, 22.0, 0.0, -8.0, 0.8);
    }

    /// Run away from a point and hide the eyes, or hide them in place if there is nowhere to go.
    fn shy_away(&mut self, from: f64) {
        self.at(Kind::Bang, 0.0, 22.0, 0.0, -8.0, 0.8);
        self.character.cower = 1.8;
        self.set(Act::Idle, 1.8);
        self.facing = if self.x < from { 1.0 } else { -1.0 };
    }

    /// Respond to cursor movement: a shy pet hides, a trusting one runs to meet it.
    fn mind_cursor(&mut self, w: &World, dt: f64) {
        let free = !self.quiet
            && self.play.toy.is_none()
            && self.character.traits.trust != 0.0
            && matches!(self.act, Act::Idle | Act::Sit | Act::Walk)
            && self.support.is_some();
        let r = if free { self.rng.f() } else { 0.0 };
        let Some(whim) = self.character.whim(self.center(), w, free, r, dt) else { return };
        let Some(seg) = self.seg(w) else { return };
        let pad = 14.0 * self.scale;
        let (l, r) = (seg.x0 + pad, (seg.x1 - pad).max(seg.x0 + pad));
        let cx = w.cursor.0;
        match whim {
            Whim::Hide => {
                let away = if self.x < cx { -1.0 } else { 1.0 };
                let x = (self.x + away * self.rng.range(130.0, 240.0)).clamp(l, r);
                self.shy_away(cx);
                if (x - self.x) * away > 40.0 {
                    self.character.cower = (x - self.x).abs() / 165.0 + 1.6;
                    self.go(x, true, Next::Do(Act::Idle, 1.6));
                }
            }
            Whim::Greet => {
                let fond = self.character.traits.trust > 0.6;
                self.go(cx.clamp(l, r), true, Next::Do(if fond { Act::Love } else { Act::Hop }, 1.4));
            }
        }
    }

    /// Out of the egg, for the first time.
    pub fn hatch(&mut self, x: f64, y: f64, on: Support) {
        (self.x, self.y, self.vx, self.vy) = (x, y, 0.0, 0.0);
        (self.support, self.anchor, self.ignore) = (Some(on), None, None);
        // Let the owner see who it is before it dresses up.
        self.outfit_in = 90.0;
        self.particles.clear();
        for c in 0..6 {
            self.puff(Kind::Confetti(c), 3, 140.0);
        }
        self.puff(Kind::Star, 8, 90.0);
        self.set(Act::Hop, 2.4);
    }

    pub fn call_to(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
        self.vx = 0.0;
        self.vy = 0.0;
        self.particles.clear();
        self.set(Act::Umbrella, 99.0);
        self.support = None;
        self.ignore = None;
    }

    pub fn wear(&mut self, c: Costume, a: Accessory) {
        if (c, a) != (self.costume, self.accessory) || self.skin.is_some() {
            self.skin = None;
            self.costume = c;
            self.accessory = a;
            self.puff(Kind::Star, 7, 70.0);
            self.puff(Kind::Steam, 8, 45.0);
        }
    }

    pub fn wear_skin(&mut self, s: Rc<Skin>, a: Accessory) {
        if self.skin.as_ref().is_none_or(|old| old.stem != s.stem) || a != self.accessory {
            self.puff(Kind::Star, 7, 70.0);
            self.puff(Kind::Steam, 8, 45.0);
        }
        self.costume = Costume::None;
        self.accessory = a;
        self.skin = Some(s);
    }

    pub fn throw_ball(&mut self, x: f64, y: f64) {
        let vx = self.rng.range(-260.0, 260.0);
        self.ball = Ball { active: true, x, y, vx, vy: -350.0, ..Default::default() };
    }

    /// An app was launched or closed.
    pub fn app_event(&mut self, launched: bool) {
        if !self.quiet && matches!(self.act, Act::Idle | Act::Sit | Act::Walk) {
            self.set(if launched { Act::Hop } else { Act::Wave }, 1.5);
        }
    }

    pub fn trick(&mut self, k: Trick, w: &World) {
        if self.support.is_none() {
            return;
        }
        let d = |a: f64, r: &mut Rng| r.range(a, a * 1.4);
        let (act, dur) = match k {
            Trick::Dance => (Act::Dance, 7.0),
            Trick::Flip => (Act::Flip, 0.9),
            Trick::Guitar => (Act::Guitar, 8.0),
            Trick::Laptop => (Act::Laptop, 9.0),
            Trick::Coffee => (Act::Coffee, 7.0),
            Trick::Book => (Act::Book, 10.0),
            Trick::Skate => return self.skate(w),
            Trick::Fish => return self.go_fishing(w),
            Trick::Broom => (Act::Broom, 6.0),
            Trick::Barbell => (Act::Barbell, 7.0),
            Trick::Juggle => (Act::Juggle, 7.0),
            Trick::Bubbles => (Act::Bubbles, 7.0),
            Trick::Snowman => (Act::Snowman, 11.0),
            Trick::Gift => (Act::Gift, 4.5),
            Trick::Place => return self.play_place(w),
            Trick::Balloon => return self.float_up(w),
            Trick::Climb => {
                if !self.try_climb(w) {
                    self.startle();
                }
                return;
            }
            Trick::Sleep => {
                self.energy = 0.2;
                (Act::Sleep, 40.0)
            }
        };
        let dur = if act == Act::Flip { dur } else { d(dur, &mut self.rng) };
        self.set(act, dur);
    }

    fn skate(&mut self, w: &World) {
        let Some(s) = self.seg(w) else { return };
        let far = if self.x - s.x0 > s.x1 - self.x { s.x0 + 20.0 } else { s.x1 - 20.0 };
        self.set(Act::Skate, 12.0);
        self.target = far.clamp(self.x - 700.0, self.x + 700.0);
        self.next = Next::Do(Act::Hop, 1.0);
    }

    /// App scene; the scenery is wider than the pet, so it first steps away from the edge.
    fn play_place(&mut self, w: &World) {
        let (Some(s), Some(pl)) = (self.seg(w), Place::under(self.support, w)) else {
            return self.startle();
        };
        let pad = (40.0 * self.scale).min((s.x1 - s.x0) / 2.0);
        self.place_at = self.clock;
        self.go(self.x.clamp(s.x0 + pad, s.x1 - pad), false, Next::Do(Act::Place(pl), pl.duration()));
    }

    fn go_fishing(&mut self, w: &World) {
        let Some(s) = self.seg(w) else { return };
        let right = self.x - s.x0 > s.x1 - self.x;
        let x = if right { s.x1 - 6.0 } else { s.x0 + 6.0 };
        self.go(x, false, Next::Do(Act::Fish, 13.0));
    }

    fn float_up(&mut self, w: &World) {
        let s = w.nearest_screen(self.x, self.y);
        let hi = (self.y - 150.0).max(s.y0 + 160.0);
        if hi > self.y - 60.0 {
            return self.startle();
        }
        self.jump_plan = Some((
            self.rng.range(self.x - 320.0, self.x + 320.0).clamp(s.x0 + 50.0, s.x1 - 50.0),
            self.rng.range(s.y0 + 150.0, hi),
        ));
        self.set(Act::Balloon, 25.0);
        self.support = None;
        self.vx = 0.0;
        self.vy = 0.0;
    }

    fn try_climb(&mut self, w: &World) -> bool {
        let Some(here) = self.seg(w) else { return false };
        let mut best: Option<(f64, u32, f64, f64)> = None;
        for win in w.windows.iter().chain(&w.side) {
            // A side Dock can be climbed even if there is no room to sit on it.
            let wall = win.id == WALL;
            if self.support == Some(Support::Window(win.id)) {
                continue;
            }
            for side in [1.0, -1.0] {
                // side = 1: the pet is left of the window and climbs its left wall.
                let x = if side > 0.0 { win.rect.x0 } else { win.rect.x1 };
                let screen = w.nearest_screen(self.x, self.y - 1.0);
                let corner = w.segs.iter().any(|s| {
                    s.on == Support::Window(win.id)
                        && if side > 0.0 { s.x0 < x + 20.0 } else { s.x1 > x - 20.0 }
                });
                if (corner || wall)
                    && x - 36.0 * side > screen.x0
                    && x - 36.0 * side < screen.x1
                    && x >= here.x0 - 90.0
                    && x <= here.x1 + 90.0
                    && win.rect.y0 < self.y - 60.0
                    && win.rect.y1 > self.y - if wall { 400.0 } else { 150.0 }
                {
                    let d = (x - self.x).abs();
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, win.id, side, x));
                    }
                }
            }
        }
        if let Some((d, id, side, x)) = best {
            self.go(x.clamp(here.x0 + 4.0, here.x1 - 4.0), d > 500.0, Next::Climb(id, side));
            true
        } else {
            false
        }
    }

    fn try_jump(&mut self, w: &World) -> bool {
        let mut opts = vec![];
        for s in &w.segs {
            if Some(s.on) == self.support && (s.y - self.y).abs() < 1.0 && self.x >= s.x0 - 5.0 && self.x <= s.x1 + 5.0 {
                continue;
            }
            if s.x1 - s.x0 < 50.0 {
                continue;
            }
            let near = self.x.clamp(s.x0 + 20.0, s.x1 - 20.0);
            let tx = (near + self.rng.range(-90.0, 90.0)).clamp(s.x0 + 20.0, s.x1 - 20.0);
            let rise = self.y - s.y;
            if rise < 280.0 && rise > -500.0 && (tx - self.x).abs() < 380.0 {
                opts.push((1.0 + if rise > 20.0 { 1.0 } else { 0.0 }, (tx, s.y)));
            }
        }
        if let Some((x, y)) = self.rng.weighted(&opts) {
            self.jump_to(x, y);
            return true;
        }
        // The Dock or another stretch of floor can be reached on foot.
        let Some(here) = self.seg(w) else { return false };
        let edges: Vec<(f64, (f64, f64, f64))> = w
            .segs
            .iter()
            .filter(|s| s.x1 - s.x0 > 50.0 && (self.y - s.y).abs() < 120.0 && (s.y - self.y).abs() > 1.0)
            .map(|s| {
                let from = if s.x0 > here.x1 - 1.0 { here.x1 - 24.0 } else { here.x0 + 24.0 };
                let to = from.clamp(s.x0 + 25.0, s.x1 - 25.0);
                (1.0, (from, to, s.y))
            })
            .filter(|(_, (a, b, _))| (a - b).abs() < 200.0)
            .collect();
        if let Some((from, tx, ty)) = self.rng.weighted(&edges) {
            self.go(from, false, Next::JumpTo(tx, ty));
            return true;
        }
        false
    }

    fn decide(&mut self, w: &World) {
        let Some(seg) = self.seg(w) else {
            return self.fall(None);
        };
        if std::mem::take(&mut self.tea) {
            return self.set(Act::Serve, 45.0);
        }
        if self.play_along(w, seg) {
            return;
        }
        if self.run_errand(w) {
            return;
        }
        if self.quiet {
            return self.settle_down(seg, w);
        }
        // Important reasons outrank mood.
        if w.idle > 180.0 || self.energy < 0.12 {
            if self.go_home(w) {
                return;
            }
            let d = self.rng.range(35.0, 70.0);
            return self.set(Act::Sleep, d);
        }
        let ch = self.character.traits;
        if w.typing && self.rng.chance(0.6 + 0.3 * ch.coder) {
            return self.set(Act::Laptop, 7.0);
        }
        if w.music && self.rng.chance(0.4 + 0.4 * ch.musical) {
            let a = self.rng.pick(&[Act::Dance, Act::Guitar]);
            return self.set(a, 7.0);
        }
        if self.ball.active && !self.ball.held && self.rng.chance(0.85) && self.chase_ball(w, seg) {
            return;
        }
        if self.chores(w) {
            return;
        }

        #[derive(Clone, Copy, PartialEq)]
        enum Plan {
            Stand,
            Wander,
            Jump,
            Climb,
            Float,
            HopOff,
            EdgeSit,
            Chase,
            Trash,
            Theme,
            Magnify,
            Nap,
            Snail,
            Scene,
            Five,
            Hide,
            Play(Trick),
        }
        use Plan::*;
        let on_win = matches!(self.support, Some(Support::Window(_)));
        let on_dock = self.support == Some(Support::Dock);
        // Without a Dock underfoot the Trash is reached from the floor.
        let dig = w.trash.filter(|x| seg.on == Support::Floor && *x > seg.x0 - 5.0 && *x < seg.x1 + 5.0);
        let is = |c: Costume| if self.costume == c { 1.0 } else { 0.0 };
        let winter = matches!(w.month, 12 | 1 | 2);
        // Repeating a scene it has just played is boring.
        let theme = match Place::under(self.support, w) {
            None => 0.0,
            Some(_) if self.clock - self.place_at < 60.0 => 1.0,
            Some(_) => if on_win { 10.0 } else { 3.0 },
        };
        let calm = ch.vigor(w);
        let invite = if self.may_offer(w) { 2.0 } else { 0.0 };
        let plans = [
            (2.0, Stand),
            (4.0, Wander),
            (3.0 * calm, Jump),
            (2.5 * calm, Climb),
            (0.8 + 1.5 * is(Costume::Astronaut) + 1.5 * is(Costume::Hero) + 2.0 * is(Costume::Wizard), Float),
            (if on_win { 1.2 } else { 0.0 }, HopOff),
            (if on_win || on_dock { 1.6 } else { 0.5 }, EdgeSit),
            (if w.idle < 3.0 { 1.3 } else { 0.0 }, Chase),
            (if on_dock || dig.is_some() { 1.4 } else { 0.0 }, Trash),
            (theme, Theme),
            (0.3 + 3.0 * is(Costume::Detective), Magnify),
            (ch.nap(w.hour, self.energy), Nap),
            (if w.nest.snail.is_some() && seg.on == Support::Floor { 1.2 } else { 0.0 }, Snail),
            (5.0, Scene),
            (invite, Five),
            (invite, Hide),
            (0.7 + 2.0 * is(Costume::Party), Play(Trick::Dance)),
            (0.6 + 2.0 * is(Costume::Ninja), Play(Trick::Flip)),
            (0.7 + 1.0 * is(Costume::Cowboy), Play(Trick::Guitar)),
            (0.4, Play(Trick::Laptop)),
            (0.6 + if (7..11).contains(&w.hour) { 1.2 } else { 0.0 } + 1.5 * is(Costume::Chef), Play(Trick::Coffee)),
            (0.5 + 1.0 * is(Costume::King), Play(Trick::Book)),
            (0.8, Play(Trick::Skate)),
            (if on_win || on_dock { 1.0 + 2.5 * is(Costume::Pirate) } else if w.dock.is_none() { 0.4 } else { 0.0 }, Play(Trick::Fish)),
            (if on_dock { 1.6 } else { 0.3 }, Play(Trick::Broom)),
            (0.5 + 2.0 * is(Costume::Viking), Play(Trick::Barbell)),
            (0.6, Play(Trick::Juggle)),
            (0.5, Play(Trick::Bubbles)),
            (if winter { 0.8 } else { 0.0 }, Play(Trick::Snowman)),
            (0.1 + 2.0 * is(Costume::Santa), Play(Trick::Gift)),
        ];
        // Character biases the choice but forbids nothing.
        let plans = plans.map(|(k, p)| {
            let bias = match p {
                Wander | Jump | Climb | Float | HopOff => ch.roaming() * self.pep.roam(),
                Stand | EdgeSit => ch.cosy() * self.pep.cosy(),
                Nap => self.pep.cosy(),
                Chase => ch.chasing() * self.pep.roam(),
                Play(t) => ch.trick(t),
                _ => 1.0,
            };
            (k * bias, p)
        });
        // Leave room at the screen edge so the whole pet stays visible.
        let pad = if seg.on == Support::Floor && seg.x1 - seg.x0 > 160.0 { 14.0 * self.scale } else { 12.0 };
        let (l, r) = (seg.x0 + pad, (seg.x1 - pad).max(seg.x0 + pad));
        match self.rng.weighted(&plans).unwrap_or(Stand) {
            Stand => {
                let d = self.rng.range(1.0, 3.5) * ch.linger() * self.pep.rest();
                self.set(Act::Idle, d);
            }
            Wander => {
                let d = self.rng.range(80.0, 420.0) * self.rng.pick(&[-1.0, 1.0]);
                let run = self.rng.chance(0.25);
                self.go((self.x + d).clamp(l, r), run, Next::Decide);
            }
            Jump => {
                if !self.try_jump(w) {
                    self.set(Act::Hop, 1.0);
                }
            }
            Climb => {
                if !self.try_climb(w) {
                    self.set(Act::Idle, 1.0);
                }
            }
            Float => self.float_up(w),
            Five => self.high_five(w),
            Hide => self.hide_away(w),
            HopOff => {
                let x = if self.x - l < r - self.x { l } else { r };
                self.go(self.inner_edge(w).unwrap_or(x), false, Next::HopOff);
            }
            EdgeSit => {
                let d = self.rng.range(6.0, 14.0);
                self.set(Act::Sit, d);
            }
            Chase => {
                let x = w.cursor.0.clamp(l, r);
                let next = if (w.cursor.1 - self.y).abs() < 220.0 { Next::Do(Act::Hop, 1.4) } else { Next::Do(Act::Wave, 1.8) };
                self.go(x, true, next);
            }
            Trash => self.go(dig.map_or(r - 14.0, |x| x.clamp(l, r)), false, Next::Do(Act::Trash, 5.0)),
            Theme => self.play_place(w),
            Magnify => self.set(Act::Magnify, 6.0),
            Snail => {
                if !self.visit_snail(seg, w) {
                    self.set(Act::Idle, 1.0);
                }
            }
            Scene => self.play_bit(w),
            Nap if self.go_home(w) => {}
            Nap => {
                let d = self.rng.range(25.0, 50.0);
                self.set(Act::Sleep, d);
            }
            Play(k) => self.trick(k, w),
        }
    }

    fn chase_ball(&mut self, w: &World, seg: Seg) -> bool {
        let b = self.ball;
        if (b.y - self.y).abs() < 30.0 && b.x > seg.x0 && b.x < seg.x1 {
            let side = if self.x < b.x { -1.0 } else { 1.0 };
            self.go((b.x + side * 13.0 * self.scale).clamp(seg.x0, seg.x1), true, Next::Do(Act::Kick, 0.5));
            return true;
        }
        if b.y > self.y + 30.0 && matches!(self.support, Some(Support::Window(_))) {
            let x = if b.x < self.x { seg.x0 } else { seg.x1 };
            self.go(self.inner_edge(w).unwrap_or(x), true, Next::HopOff);
            return true;
        }
        b.y < self.y - 30.0 && self.try_jump(w)
    }

    fn next_outfit(&mut self, w: &World) {
        let holiday = match (w.month, w.day) {
            (12, _) | (1, 1..=8) => Some(Costume::Santa),
            (10, 24..=31) => Some(Costume::Pumpkin),
            _ => None,
        };
        let c = match holiday {
            Some(h) if self.costume != h && self.rng.chance(0.6) => h,
            // No costume is an outfit too, but we exclude it from the automatic ones.
            _ => self.rng.pick(&Costume::ALL[1..]),
        };
        let a = if self.rng.chance(0.5) { self.rng.pick(Accessory::ALL) } else { Accessory::None };
        // Costumes from files are on a par with built-in ones, but at most half the time.
        let n = self.skins.len() as f64;
        if n > 0.0 && holiday != Some(c) && self.rng.chance((n / (n + Costume::ALL.len() as f64 - 1.0)).min(0.5)) {
            let s = self.skins[(self.rng.f() * n) as usize % self.skins.len()].clone();
            return self.wear_skin(s, a);
        }
        self.wear(c, a);
    }

    // ---- frame ----

    pub fn update(&mut self, w: &World, dt: f64) {
        self.t += dt;
        self.clock += dt;
        self.blink -= dt;
        if self.blink < -0.13 {
            self.blink = self.rng.range(1.5, 5.0);
        }
        self.wobble = (self.wobble - dt).max(0.0);
        self.pokes = (self.pokes - dt * 0.7).max(0.0);
        self.energy = (self.energy + if matches!(self.act, Act::Sleep | Act::Home) { dt / 60.0 } else { -dt / 1500.0 }).clamp(0.0, 1.0);

        self.outfit_in -= dt;
        if self.auto_costume && self.outfit_in <= 0.0 && !matches!(self.act, Act::Sleep | Act::Home) {
            self.outfit_in = self.rng.range(240.0, 540.0);
            self.next_outfit(w);
        }

        self.update_ball(w, dt);
        self.update_look(w, dt);
        self.react(w);
        self.mind_cursor(w, dt);
        self.look_around(w);
        self.play_frame(w, dt);

        match self.act {
            Act::Held => self.y = self.y.min(w.nearest_screen(self.x, self.y).y1 + 20.0),
            Act::Jump | Act::Fall | Act::Umbrella => self.air(w, dt),
            Act::Climb => self.climbing(w, dt),
            Act::Balloon => self.floating(w, dt),
            Act::Hide => self.hiding(w, dt),
            _ => self.ground(w, dt),
        }
        self.on_edge = matches!(self.support, Some(Support::Window(_) | Support::Dock));
        self.tick_particles(w, dt);
    }

    pub fn tick_particles(&mut self, w: &World, dt: f64) {
        self.emit_particles(w, dt);
        for p in &mut self.particles {
            p.age += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            match p.kind {
                Kind::Paper | Kind::Confetti(_) | Kind::Spark => p.vy += 260.0 * dt,
                Kind::Star | Kind::Dust | Kind::Steam => {
                    p.vx *= 1.0 - 2.0 * dt;
                    p.vy *= 1.0 - 2.0 * dt;
                }
                Kind::Note | Kind::Heart | Kind::Bubble | Kind::Snow | Kind::Leaf(_) | Kind::Petal => {
                    p.x += (p.age * 5.0).sin() * 14.0 * dt;
                }
                _ => {}
            }
        }
        self.particles.retain(|p| p.age < p.life);
    }

    fn update_look(&mut self, w: &World, dt: f64) {
        let (cx, cy) = self.center();
        let focus = if self.ball.active && !matches!(self.act, Act::Love) { (self.ball.x, self.ball.y) } else { self.focus(w).unwrap_or(w.cursor) };
        let (dx, dy) = (focus.0 - cx, cy - focus.1);
        let d = dx.hypot(dy);
        self.look = if matches!(self.act, Act::Walk | Act::Run | Act::Skate) {
            (self.facing * 2.0, 0.0)
        } else if d > 1.0 && d < 700.0 && w.idle < 20.0 {
            (dx / d * 2.0, dy / d * 1.4)
        } else {
            let k = (self.clock * 0.5).sin();
            (k * 2.0, 0.0)
        };
        if self.act == Act::Hide {
            // The head is turned, so the eyes are too.
            let (x, y) = self.look;
            self.look = match self.play.nook.way {
                play::Way::Up => (x, y),
                play::Way::Left => (y, -x),
                play::Way::Down => (-x, -y),
                play::Way::Right => (-y, x),
            };
        }
        // Petting: the cursor moves over the body without a button pressed.
        let (mx, my) = w.cursor;
        if self.hit(mx, my) && self.play.toy.is_none() {
            self.stroke += (mx - self.last_cursor.0).hypot(my - self.last_cursor.1).min(40.0);
        }
        self.stroke = (self.stroke - 40.0 * dt).max(0.0);
        self.last_cursor = w.cursor;
        if self.stroke > 170.0 {
            self.stroke = 0.0;
            if self.act.grounded() && !matches!(self.act, Act::Love | Act::Tickle | Act::Hide | Act::HighFive | Act::Clap) {
                self.character.stroked();
                self.love();
            }
        }
    }

    fn react(&mut self, w: &World) {
        if self.quiet {
            // Ignore events and keep sleeping until released.
            self.was_charging = Some(w.charging);
            (self.was_away, self.was_music) = (w.idle > 180.0, w.music);
            if matches!(self.act, Act::Sleep | Act::Home) {
                self.dur = self.t + 5.0;
            }
            return;
        }
        if self.was_charging.replace(w.charging) == Some(false) && w.charging && self.act.grounded() && !self.serving() {
            self.set(Act::Charge, 4.0);
        }
        let away = w.idle > 180.0;
        if self.was_away && !away && self.act.grounded() && !self.serving() {
            self.at(Kind::Bang, 0.0, 22.0, 0.0, -8.0, 0.8);
            self.set(Act::Wave, 2.5);
        }
        self.was_away = away;
        if w.music && !self.was_music && matches!(self.act, Act::Idle | Act::Walk | Act::Sit) {
            self.set(Act::Dance, 7.0);
        }
        self.was_music = w.music;
        // The ball is near: drop calm activities.
        if self.ball.active && self.ball.bored < 0.2 && matches!(self.act, Act::Idle | Act::Sit) && self.t > 0.6 {
            self.dur = self.t;
        }
        if matches!(self.act, Act::Sleep | Act::Home) && w.idle > 60.0 {
            self.dur = self.t + 5.0;
        }
    }

    fn follow(&mut self, w: &World) -> Option<Seg> {
        // Ride along with the window if it is being moved.
        if let Some(Support::Window(id)) = self.support {
            if let Some(win) = w.window(id) {
                let now = (win.rect.x0, win.rect.y0);
                if let Some(old) = self.anchor {
                    let (dx, dy) = (now.0 - old.0, now.1 - old.1);
                    if dx.abs() + dy.abs() > 0.1 {
                        self.wobble = 0.35;
                    }
                    self.x += dx;
                    self.y += dy;
                    self.target += dx;
                }
                self.anchor = Some(now);
            }
        } else {
            self.anchor = None;
        }
        let seg = self.seg(w)?;
        self.y = seg.y - if seg.on == Support::Dock { w.dock_lift(self.x) } else { 0.0 };
        Some(seg)
    }

    fn ground(&mut self, w: &World, dt: f64) {
        let Some(seg) = self.follow(w) else {
            // The support vanished: the window was closed, minimised or covered by another.
            self.at(Kind::Bang, 0.0, 22.0, 0.0, -8.0, 0.8);
            self.vx = 0.0;
            self.vy = 0.0;
            self.anchor = None;
            return self.fall(None);
        };
        match self.act {
            Act::Walk | Act::Run | Act::Skate => {
                let speed = match self.act {
                    Act::Walk => 55.0,
                    Act::Run => 165.0,
                    _ => (60.0 + self.t * 160.0).min(270.0),
                } * (self.scale / 3.0).max(0.8) * self.character.traits.speed();
                let tx = self.target.clamp(seg.x0 + 2.0, (seg.x1 - 2.0).max(seg.x0 + 2.0));
                let d = tx - self.x;
                let step = speed * dt;
                self.phase += step / self.scale;
                if d.abs() <= step {
                    self.x = tx;
                    return self.arrive(w);
                }
                self.facing = d.signum();
                self.x += self.facing * step;
            }
            Act::Bit(b) => {
                let v = b.drift(self.t) * self.scale * self.facing;
                if v != 0.0 {
                    let pad = 14.0 * self.scale;
                    let (l, r) = (seg.x0 + pad, (seg.x1 - pad).max(seg.x0 + pad));
                    // Already past the edge: do not jerk back.
                    self.x = (self.x + v * dt).clamp(l.min(self.x), r.max(self.x));
                }
            }
            Act::Home | Act::Build if !self.at_house(w) => return self.set(Act::Idle, 0.5),
            Act::Kick => {
                if self.t > 0.2 && self.ball.active && !self.ball.held {
                    let near = (self.ball.x - self.x).abs() < 22.0 * self.scale
                        && (self.ball.y - self.y).abs() < 30.0;
                    if near && self.ball.vy.abs() < 60.0 {
                        self.facing = if self.ball.x < self.x { -1.0 } else { 1.0 };
                        self.ball.vx = self.facing * self.rng.range(180.0, 480.0);
                        self.ball.vy = -self.rng.range(250.0, 620.0);
                        self.ball.y -= 2.0;
                    }
                }
            }
            _ => {}
        }
        if self.t >= self.dur {
            if self.play_over(w) {
                return;
            }
            let spot = match self.act {
                Act::Trash => Some(Spot::Trash),
                Act::Place(p) => Some(Spot::of_place(p)),
                Act::Bit(b) => Spot::of_bit(b),
                _ => None,
            };
            if spot.is_some_and(|s| self.forage(s)) {
                return;
            }
            match self.act {
                Act::Gift | Act::Snowman => {
                    self.puff(Kind::Confetti(0), 10, 110.0);
                    self.set(Act::Hop, 1.2);
                }
                Act::Fish => self.show_find(),
                Act::Build | Act::Plant | Act::Water => self.finish_chore(),
                Act::Idle => self.decide(w),
                _ => {
                    let d = self.rng.range(0.4, 2.0) * self.character.traits.linger() * self.pep.rest();
                    self.set(Act::Idle, d);
                }
            }
        }
    }

    fn arrive(&mut self, w: &World) {
        let seg = self.seg(w);
        match self.next {
            Next::Decide => {
                let d = self.rng.range(0.3, 1.8);
                self.set(Act::Idle, d);
            }
            Next::Do(a, d) => {
                if let (Act::Fish, Some(s)) = (a, seg) {
                    self.facing = if self.x - s.x0 > s.x1 - self.x { 1.0 } else { -1.0 };
                }
                if let (Act::Trash, Some(x)) = (a, w.trash) {
                    let s = w.nearest_screen(self.x, self.y - 1.0);
                    self.facing = if x < (s.x0 + s.x1) / 2.0 { -1.0 } else { 1.0 };
                }
                self.face_chore(a, w);
                self.set(a, d);
            }
            Next::JumpTo(x, y) => self.jump_to(x, y),
            Next::Climb(id, side) => {
                let ok = w.window(id).is_some_and(|win| {
                    let x = if side > 0.0 { win.rect.x0 } else { win.rect.x1 };
                    (x - self.x).abs() < 100.0
                });
                if ok {
                    self.climb = (id, side);
                    self.facing = side;
                    self.set(Act::Climb, 60.0);
                    self.support = None;
                    self.anchor = None;
                    self.vy = -400.0;
                } else {
                    self.set(Act::Idle, 0.6);
                }
            }
            Next::HopOff => {
                self.vx = self.facing * 110.0;
                self.vy = -230.0;
                if let Some(x) = self.inner_edge(w) {
                    // From a side Dock: away from the screen edge and clear of the wall.
                    self.facing = if x > w.nearest_screen(x, self.y).x0 + 200.0 { -1.0 } else { 1.0 };
                    self.vx = self.facing * 260.0;
                }
                let from = self.support;
                self.at(Kind::Dust, -3.0, 1.0, -20.0, -10.0, 0.4);
                self.fall(from);
            }
        }
    }

    fn climbing(&mut self, w: &World, dt: f64) {
        let (id, side) = self.climb;
        let Some(win) = w.window(id) else {
            self.vy = 0.0;
            return self.fall(None);
        };
        // Jump to the wall: smooth at first, then hold on to it exactly.
        let wall = if side > 0.0 { win.rect.x0 } else { win.rect.x1 };
        let reach = if self.t < 0.3 { 420.0 * dt } else { f64::INFINITY };
        self.x += (wall - self.x).clamp(-reach, reach);
        self.vy = if self.y > win.rect.y1 - 30.0 { -400.0 } else { -75.0 };
        self.y += self.vy * dt;
        self.phase += self.vy.abs() * dt / self.scale;
        if id == WALL && !w.segs.iter().any(|s| s.on == Support::Window(WALL)) {
            // No room on top: climb almost to the menu bar, then let go.
            let top = w.nearest_screen(self.x, self.y - 1.0).y0 + 0.25 * win.rect.h();
            if self.y <= top.max(win.rect.y0) {
                (self.vx, self.vy) = (-side * 160.0, -120.0);
                return self.fall(None);
            }
        }
        if self.y <= win.rect.y0 {
            self.y = win.rect.y0;
            self.x += side * 10.0;
            self.support = Some(Support::Window(id));
            self.anchor = Some((win.rect.x0, win.rect.y0));
            self.set(Act::Hop, 0.8);
        } else if self.t > self.dur {
            self.vy = 0.0;
            self.fall(None);
        }
    }

    /// On a side Dock: the edge that faces the desktop.
    fn inner_edge(&self, w: &World) -> Option<f64> {
        let d = w.side.filter(|_| self.support == Some(Support::Window(WALL)))?.rect;
        let s = w.nearest_screen(d.x0 + 1.0, d.y0);
        Some(if d.x0 <= s.x0 { d.x1 - 8.0 } else { d.x0 + 8.0 })
    }

    fn floating(&mut self, w: &World, dt: f64) {
        if self.costume == Costume::Wizard {
            // The wizard does not fly but vanishes into stars.
            if self.t < 0.02 {
                self.puff(Kind::Star, 12, 90.0);
            }
            if self.t > 0.7 {
                return self.finish_teleport(w);
            }
            return;
        }
        let (tx, ty) = self.jump_plan.unwrap_or((self.x, self.y - 200.0));
        let up = if matches!(self.costume, Costume::Astronaut | Costume::Hero) { 190.0 } else { 85.0 };
        self.vy += (-up - self.vy) * dt * 2.0;
        let vx = ((tx - self.x) * 0.6).clamp(-90.0, 90.0) + (self.t * 1.7).sin() * 22.0;
        self.vx += (vx - self.vx) * dt * 2.0;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        if (tx - self.x).abs() > 25.0 {
            self.facing = (tx - self.x).signum();
        }
        if self.y <= ty || self.t > self.dur {
            if up < 100.0 {
                self.puff(Kind::Spark, 8, 120.0);
            }
            self.fall(None);
        }
    }

    fn finish_teleport(&mut self, w: &World) {
        let opts: Vec<(f64, Seg)> = w.segs.iter().filter(|s| s.x1 - s.x0 > 60.0).map(|s| (s.x1 - s.x0, *s)).collect();
        if let Some(s) = self.rng.weighted(&opts) {
            self.x = self.rng.range(s.x0 + 25.0, s.x1 - 25.0);
            self.y = s.y;
            self.support = Some(s.on);
            self.anchor = None;
            self.puff(Kind::Star, 12, 90.0);
            self.set(Act::Wave, 1.4);
        } else {
            self.fall(None);
        }
    }

    fn air(&mut self, w: &World, dt: f64) {
        self.vy += G * dt;
        if self.act == Act::Umbrella {
            self.vy = self.vy.min(110.0);
            self.vx = (self.t * 2.2).sin() * 45.0;
        } else if self.act == Act::Fall && self.vy > 520.0 && self.y - self.fall_from > 170.0 {
            let s = w.nearest_screen(self.x, self.y);
            if s.y1 - self.y > 180.0 {
                self.vy = 200.0;
                self.set(Act::Umbrella, 99.0);
            }
        }
        let y0 = self.y;
        self.x += self.vx * dt;
        self.y += self.vy * dt;

        let s = w.nearest_screen(self.x, y0.min(self.y));
        let m = 13.0 * self.scale;
        let open = |x: f64| w.screen_at(x, (y0 - 5.0).max(s.y0)).is_some_and(|o| o != s);
        if self.x < s.x0 + m && !open(s.x0 - 5.0) {
            self.x = s.x0 + m;
            self.vx = self.vx.abs() * 0.5;
        }
        if self.x > s.x1 - m && !open(s.x1 + 5.0) {
            self.x = s.x1 - m;
            self.vx = -self.vx.abs() * 0.5;
        }
        // A side Dock is solid: whoever got inside is pushed out.
        let (l, r) = w.span(s, y0);
        if l > s.x0 && self.x < l + m {
            self.x = (self.x + 420.0 * dt).min(l + m);
            self.vx = self.vx.abs();
        }
        if r < s.x1 && self.x > r - m {
            self.x = (self.x - 420.0 * dt).max(r - m);
            self.vx = -self.vx.abs();
        }
        if self.vy <= 0.0 {
            return;
        }
        let mut hit: Option<Seg> = None;
        for g in &w.segs {
            if self.x < g.x0 || self.x > g.x1 || Some(g.on) == self.ignore {
                continue;
            }
            if y0 <= g.y + 0.5 && self.y >= g.y && hit.is_none_or(|h| g.y < h.y) {
                hit = Some(*g);
            }
        }
        if hit.is_none() && self.y >= s.y1 {
            // Never below the floor; inside the Dock, push it up on top.
            hit = w
                .segs
                .iter()
                .copied()
                .filter(|g| matches!(g.on, Support::Floor | Support::Dock) && self.x >= g.x0 && self.x <= g.x1 && (g.y - s.y1).abs() < 200.0)
                .next();
            if hit.is_none() && w.side.is_some() {
                // Behind a side Dock there is no floor: come out next to it.
                hit = w.segs.iter().copied().find(|g| g.on == Support::Floor && g.y == s.y1 && g.x0 >= s.x0 && g.x1 <= s.x1);
                if let Some(g) = hit {
                    self.x = self.x.clamp(g.x0, g.x1);
                }
            }
        }
        if let Some(g) = hit {
            let v = self.vy;
            let soft = matches!(self.act, Act::Umbrella | Act::Jump);
            self.y = g.y;
            self.support = Some(g.on);
            self.anchor = None;
            self.ignore = None;
            let throw = self.vx.abs();
            let thrown = std::mem::take(&mut self.character.thrown);
            self.vx = 0.0;
            self.vy = 0.0;
            for d in [-1.0, 1.0] {
                self.at(Kind::Dust, 7.0 * d, 1.0, 40.0 * d, -14.0, 0.45);
            }
            if !soft && (v > 950.0 || throw > 700.0) {
                if thrown {
                    self.character.hurt();
                }
                self.puff(Kind::Star, 5, 60.0);
                self.set(Act::Dizzy, 2.4);
            } else {
                self.set(Act::Land, 0.25);
            }
            self.landed(w);
        }
    }

    fn update_ball(&mut self, w: &World, dt: f64) {
        let r = 4.5 * self.scale;
        let b = &mut self.ball;
        if !b.active || b.held {
            b.bored = 0.0;
            return;
        }
        // Slower while it is being kept up, so there is time to react.
        b.vy += G * if self.play.toy == Some(play::Toy::Keepy) { 0.4 } else { 0.8 } * dt;
        let y0 = b.y;
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        b.spin += b.vx * dt / r;
        let s = w.nearest_screen(b.x, y0.min(b.y));
        if b.x < s.x0 + r && w.screen_at(s.x0 - 5.0, y0 - 5.0).is_none() {
            b.x = s.x0 + r;
            b.vx = b.vx.abs() * 0.7;
        }
        if b.x > s.x1 - r && w.screen_at(s.x1 + 5.0, y0 - 5.0).is_none() {
            b.x = s.x1 - r;
            b.vx = -b.vx.abs() * 0.7;
        }
        let (l, r1) = w.span(s, y0);
        if l > s.x0 && b.x < l + r {
            (b.x, b.vx) = (l + r, b.vx.abs() * 0.7);
        }
        if r1 < s.x1 && b.x > r1 - r {
            (b.x, b.vx) = (r1 - r, -b.vx.abs() * 0.7);
        }
        if b.vy > 0.0 {
            let floor = w
                .segs
                .iter()
                .filter(|g| b.x >= g.x0 && b.x <= g.x1 && y0 <= g.y + 1.0 && b.y >= g.y)
                .map(|g| g.y)
                .fold(f64::INFINITY, f64::min);
            let floor = if floor.is_finite() {
                floor
            } else if b.y >= s.y1 {
                w.segs
                    .iter()
                    .filter(|g| !matches!(g.on, Support::Window(_)) && b.x >= g.x0 && b.x <= g.x1)
                    .map(|g| g.y)
                    .fold(s.y1, f64::min)
            } else {
                f64::INFINITY
            };
            if floor.is_finite() {
                b.y = floor;
                b.fell = true;
                b.vy = if b.vy > 90.0 { -b.vy * 0.62 } else { 0.0 };
                b.vx *= 1.0 - (1.1 * dt).min(1.0);
            }
        }
        b.bored = if b.vx.abs() + b.vy.abs() > 60.0 { 0.0 } else { b.bored + dt };
        if b.bored > 60.0 {
            b.active = false;
        }
    }

    fn emit_particles(&mut self, w: &World, dt: f64) {
        self.season_in -= dt;
        if self.season_in <= 0.0 {
            let r = self.rng.range(-1.0, 1.0);
            self.season_in = if matches!(self.act, Act::Idle | Act::Sit | Act::Broom) { self.season_particle(w, r) } else { 1.0 };
        }
        self.emit -= dt;
        if self.emit > 0.0 {
            return;
        }
        let r = self.rng.range(-1.0, 1.0);
        self.emit = match self.act {
            Act::Sleep => {
                self.at(Kind::Zzz, 7.0, 16.0, 10.0, -16.0, 2.4);
                1.3
            }
            Act::Love => {
                self.at(Kind::Heart, r * 9.0, 17.0, r * 12.0, -32.0, 1.4);
                0.25 / (1.0 + self.character.traits.trust)
            }
            Act::Dance | Act::Guitar => {
                self.at(Kind::Note, r * 12.0, 17.0, r * 16.0, -30.0, 1.6);
                0.5
            }
            Act::Run => {
                self.at(Kind::Dust, -9.0, 1.0, -24.0, -10.0, 0.4);
                0.16
            }
            Act::Coffee => {
                self.at(Kind::Steam, 11.0, 15.0, r * 3.0, -14.0, 1.1);
                0.35
            }
            Act::Barbell => {
                self.at(Kind::Sweat, r * 9.0, 17.0, r * 30.0, -20.0, 0.6);
                0.6
            }
            Act::Bubbles => {
                self.at(Kind::Bubble, 16.0, 13.0, 22.0 + r * 12.0, -22.0 + r * 8.0, 2.6);
                0.3
            }
            Act::Snowman => {
                self.at(Kind::Snow, r * 26.0, 40.0, 4.0, 34.0, 3.2);
                0.16
            }
            Act::Broom => {
                self.at(Kind::Dust, 14.0, 1.0, 30.0 + r * 12.0, -18.0, 0.6);
                0.2
            }
            Act::Trash => {
                self.at(Kind::Paper, 5.0, 8.0, r * 90.0, -150.0 + r * 30.0, 1.2);
                0.35
            }
            Act::Place(pl) => {
                let (wait, bits) = places::emit(pl, self.t, &mut self.rng);
                for (kind, u, v, vx, vy, life) in bits {
                    self.at(kind, u, v, vx, vy, life);
                }
                wait
            }
            Act::Charge => {
                self.at(Kind::Spark, -14.0, 8.0, r * 60.0, -60.0, 0.6);
                0.12
            }
            Act::Gift if self.t > 2.6 => {
                let c = self.rng.range(0.0, 6.0) as u8;
                self.at(Kind::Confetti(c), 14.0, 9.0, r * 90.0, -190.0, 1.3);
                0.05
            }
            Act::Balloon if self.costume == Costume::Astronaut => {
                self.at(Kind::Spark, -11.0 + r, 2.0, -10.0, 90.0, 0.4);
                0.05
            }
            Act::Balloon if self.costume == Costume::Hero => {
                self.at(Kind::Star, r * 6.0, -1.0, 0.0, 40.0, 0.5);
                0.15
            }
            Act::Build | Act::Water | Act::Show | Act::Home => self.chore_particles(w, r),
            Act::Bit(b) => {
                let (wait, bits) = b.emit(self.t, &mut self.rng);
                for (kind, u, v, vx, vy, life) in bits {
                    self.at(kind, u, v, vx, vy, life);
                }
                wait
            }
            Act::Brew | Act::Serve | Act::Unbox | Act::Grumble | Act::Pat => self.extra_particles(r),
            Act::Dizzy => {
                self.at(Kind::Star, r * 10.0, 20.0, r * 10.0, -6.0, 0.6);
                0.3
            }
            // The computer is working hard, so the pet is hot.
            Act::Idle | Act::Walk if w.load > 1.2 => {
                self.at(Kind::Sweat, r * 9.0, 16.0, r * 26.0, -22.0, 0.6);
                0.8
            }
            _ => 0.2,
        };
    }

    /// What is on the head or neck now: the owner's headphones outrank the outfit.
    pub fn worn(&self) -> Accessory {
        if self.clock < self.phones { Accessory::Headphones } else { self.accessory }
    }

    pub fn tired(&self, w: &World) -> bool {
        self.energy < 0.25 || (!w.charging && w.battery.is_some_and(|b| b < 0.15))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Dock, Rect, Win};
    use std::collections::HashSet;

    fn desktop() -> World {
        let mut w = World {
            screens: vec![Rect::new(0.0, 0.0, 1728.0, 1117.0)],
            windows: vec![
                Win { id: 1, pid: 1, rect: Rect::new(900.0, 500.0, 500.0, 400.0) },
                Win { id: 2, pid: 1, rect: Rect::new(200.0, 300.0, 800.0, 700.0) },
            ],
            dock: Some(Dock { rect: Rect::new(300.0, 1047.0, 1100.0, 70.0), tile: 48.0, magnify: 17.0 }),
            hour: 12,
            month: 12,
            day: 22,
            ..Default::default()
        };
        w.rebuild();
        w
    }

    /// A long life with random events: never gets stuck, never flies away and tries everything.
    #[test]
    fn stands_still_while_the_menu_is_open() {
        let w = desktop();
        for seed in 1..=12u64 {
            let mut p = Pet::new(800.0, 200.0, 3.0, seed * 7919);
            // Whatever it was doing, on the ground or in the air.
            for _ in 0..400 + seed * 211 {
                p.update(&w, 1.0 / 60.0);
            }
            if seed % 3 == 0 && p.support.is_some() {
                p.act = Act::Run;
                p.target = p.x + 400.0;
            }
            let (x, y, on) = (p.x, p.y, p.support);
            for _ in 0..60 * 30 {
                p.stand_by(1.0 / 60.0);
                assert_eq!((p.x, p.y, p.support), (x, y, on), "{:?}", p.act);
                assert!(!matches!(p.act, Act::Walk | Act::Run));
            }
            // Afterwards life goes on.
            let mut moved = false;
            for _ in 0..60 * 240 {
                p.update(&w, 1.0 / 60.0);
                moved |= (p.x - x).abs() > 20.0;
            }
            assert!(moved, "seed {seed}: stuck in {:?}", p.act);
        }
    }

    #[test]
    fn long_life_stays_on_screen_and_is_varied() {
        let mut seen = HashSet::new();
        for seed in 1..=24u64 {
            let mut w = desktop();
            let mut p = Pet::new(800.0, 200.0, 3.0, seed * 7919);
            let mut airborne = 0.0;
            // Even seeds get a finished house; one second of play is five minutes outside.
            let mut home = crate::home::Home::parse(if seed % 2 == 0 { "sessions=11" } else { "" });
            for i in 0..60 * 60 * 15 {
                let t = i as f64 / 60.0;
                // Windows move, close and open; the user moves the mouse and throws the ball.
                if i % 1800 == 0 {
                    w = desktop();
                    if i % 3600 == 0 {
                        w.windows.remove(0);
                    }
                }
                if let Some(a) = w.windows.first_mut() {
                    let dx = (t * 0.7).cos() * 1.5;
                    a.rect.x0 += dx;
                    a.rect.x1 += dx;
                }
                w.cursor = (864.0 + (t * 0.3).sin() * 800.0, 600.0 + (t * 0.41).cos() * 500.0);
                w.hour = if seed % 2 == 0 { 2 } else { 12 };
                w.rebuild();
                let now = 1_790_000_000 + t as i64 * 300;
                w.nest = home.nest(&w, 3.0, now);
                if i % 5000 == 0 {
                    p.throw_ball(600.0, 300.0);
                }
                if i % 7000 == 6990 {
                    p.grab();
                }
                if p.act == Act::Held {
                    p.drag(w.cursor.0, w.cursor.1, 1.0 / 60.0);
                    if i % 7000 == 60 {
                        p.release();
                    }
                }
                p.update(&w, 1.0 / 60.0);
                for e in p.effects.drain(..) {
                    home.apply(e, now);
                }
                seen.insert(format!("{:?}", p.act));
                assert!(p.x.is_finite() && p.y.is_finite());
                if p.act != Act::Held {
                    assert!(p.x > -60.0 && p.x < 1790.0, "seed {seed} t {t} {:?} x={}", p.act, p.x);
                    assert!(p.y > -80.0 && p.y < 1138.0, "seed {seed} t {t} {:?} y={}", p.act, p.y);
                }
                airborne = if p.support.is_none() { airborne + 1.0 / 60.0 } else { 0.0 };
                assert!(airborne < 140.0, "seed {seed}: stuck in {:?}", p.act);
                assert!(!p.ball.active || (p.ball.y < 1120.0 && p.ball.x > -30.0 && p.ball.x < 1760.0));
            }
        }
        for a in ["Walk", "Run", "Jump", "Climb", "Balloon", "Umbrella", "Fish", "Trash", "Skate", "Kick", "Sleep", "Sit", "Build", "Plant", "Water", "Show", "Home"] {
            assert!(seen.contains(a), "never happened: {a}; seen {seen:?}");
        }
    }

    /// The Dock on a side or hidden: all the same life, nothing gets stuck, nobody walks through the Dock.
    #[test]
    fn life_with_every_kind_of_dock() {
        use crate::world::Edge;
        for (edge, depth, len) in [(Edge::Left, 74.0, 900.0), (Edge::Right, 74.0, 900.0), (Edge::Left, 74.0, 500.0), (Edge::Left, 74.0, 1010.0), (Edge::Right, 74.0, 5000.0), (Edge::Left, 0.0, 900.0), (Edge::Bottom, 0.0, 900.0)] {
            let name = format!("{edge:?} {depth} {len}");
            let (mut seen, mut climbed, mut sat) = (HashSet::new(), false, false);
            for seed in 1..=8u64 {
                let mut w = desktop();
                let s = w.screens[0];
                w.put_dock(s, edge, depth, len, 33.0, (48.0, 0.0));
                w.rebuild();
                let mut home = crate::home::Home::parse("sessions=11");
                let mut p = Pet::new(800.0, 200.0, 3.0, seed * 7919);
                let mut airborne = 0.0;
                for i in 0..30 * 60 * 20 {
                    let now = 1_790_000_000 + i / 30 * 60;
                    if i % 30 == 0 {
                        w.nest = home.nest(&w, 3.0, now);
                    }
                    p.update(&w, 1.0 / 30.0);
                    for e in p.effects.drain(..) {
                        home.apply(e, now);
                    }
                    climbed |= p.act == Act::Climb && p.climb.0 == WALL;
                    sat |= p.support == Some(Support::Window(WALL));
                    if seen.insert(format!("{:?}", p.act)) && p.act == Act::Trash {
                        assert_eq!(p.support, Some(Support::Floor));
                    }
                    if p.support == Some(Support::Floor) {
                        let (l, r) = w.span(s, s.y1);
                        assert!(p.x >= l - 4.0 && p.x <= r + 4.0, "{name}: inside the Dock at {}", p.x);
                    }
                    assert!(p.y < s.y1 + 21.0 && p.x > -60.0 && p.x < s.x1 + 60.0, "{name}: {:?} {} {}", p.act, p.x, p.y);
                    airborne = if p.support.is_none() { airborne + 1.0 / 30.0 } else { 0.0 };
                    assert!(airborne < 140.0, "{name}: stuck in {:?}", p.act);
                }
            }
            for a in ["Trash", "Plant", "Water", "Fish", "Home", "Climb"] {
                assert!(seen.contains(a), "{name}: never {a}");
            }
            let side = depth > 0.0;
            assert_eq!(climbed, side, "{name}: climbing");
            assert_eq!(sat, side && len < 1050.0, "{name}: sitting on top");
        }
    }

    /// Dropped onto a side Dock, the pet and the ball come out next to it.
    #[test]
    fn side_dock_pushes_out() {
        let mut w = desktop();
        w.windows.clear();
        w.put_dock(w.screens[0], crate::world::Edge::Left, 74.0, 1010.0, 33.0, (48.0, 0.0));
        w.rebuild();
        for x in [2.0, 30.0, 69.0] {
            let mut p = Pet::new(x, 600.0, 3.0, 3);
            p.throw_ball(x, 600.0);
            let mut landed = false;
            for _ in 0..60 * 8 {
                p.update(&w, 1.0 / 60.0);
                landed |= p.support == Some(Support::Floor);
            }
            assert!(landed && p.x >= 66.0, "{x}: {:?} {}", p.support, p.x);
            assert!(p.ball.x >= 70.0, "ball at {}", p.ball.x);
        }
    }

    #[test]
    fn climbs_big_window_from_dock() {
        let mut w = desktop();
        w.windows = vec![Win { id: 9, pid: 1, rect: Rect::new(39.0, 44.0, 1420.0, 929.0) }];
        w.rebuild();
        let mut p = Pet::new(1300.0, 1047.0, 3.0, 5);
        p.auto_costume = false;
        p.support = Some(Support::Dock);
        p.set(Act::Idle, 9.0);
        p.trick(Trick::Climb, &w);
        for _ in 0..60 * 30 {
            p.update(&w, 1.0 / 60.0);
            if p.support == Some(Support::Window(9)) {
                assert_eq!(p.y, 44.0);
                return;
            }
        }
        panic!("did not climb: {:?} {} {}", p.act, p.x, p.y);
    }

    #[test]
    fn jump_lands_where_aimed() {
        let w = desktop();
        for (x, y) in [(500.0, 300.0), (1200.0, 500.0), (700.0, 1047.0)] {
            let mut p = Pet::new(1100.0, 500.0, 3.0, 5);
            p.auto_costume = false;
            p.support = Some(Support::Window(1));
            p.jump_to(x, y);
            for _ in 0..600 {
                p.update(&w, 1.0 / 60.0);
                if p.act == Act::Land {
                    break;
                }
            }
            assert_eq!(p.act, Act::Land);
            assert!((p.x - x).abs() < 25.0 && (p.y - y).abs() < 1.0, "{} {} instead of {x} {y}", p.x, p.y);
        }
    }

    #[test]
    fn rides_window_and_falls_when_it_closes() {
        let mut w = desktop();
        let mut p = Pet::new(1200.0, 500.0, 3.0, 5);
        p.auto_costume = false;
        p.support = Some(Support::Window(1));
        p.set(Act::Sit, 100.0);
        p.update(&w, 1.0 / 60.0);
        w.windows[0].rect = Rect::new(950.0, 450.0, 500.0, 400.0);
        w.rebuild();
        p.update(&w, 1.0 / 60.0);
        assert_eq!((p.x, p.y), (1250.0, 450.0));
        w.windows.remove(0);
        w.rebuild();
        p.update(&w, 1.0 / 60.0);
        assert_eq!(p.act, Act::Fall);
    }

    fn with_app(mut w: World, bundle: &str) -> World {
        w.places.sync(&[1], |_| Some(bundle.to_string()));
        w
    }

    #[test]
    fn plays_the_scene_of_the_window_often_but_not_nonstop() {
        let w = with_app(desktop(), "com.apple.Terminal");
        let (mut scenes, mut share) = (0, 0.0);
        for seed in 1..=20u64 {
            let mut p = Pet::new(600.0, 300.0, 3.0, seed * 7919);
            p.auto_costume = false;
            p.support = Some(Support::Window(2));
            p.set(Act::Idle, 0.1);
            let mut was = p.act;
            for _ in 0..60 * 120 {
                p.update(&w, 1.0 / 60.0);
                p.effects.clear();
                if let Act::Place(pl) = p.act {
                    // There is no active app on the floor, so the scene is only on the window.
                    assert_eq!(pl, Place::Mine);
                    assert!(matches!(p.support, Some(Support::Window(_))));
                    share += 1.0 / 60.0;
                    scenes += (was != p.act) as i32;
                }
                was = p.act;
            }
        }
        assert!(scenes >= 10, "only {scenes} scenes");
        assert!(share < 20.0 * 120.0 * 0.5, "too long: {share}");
    }

    #[test]
    fn scene_moves_away_from_the_edge_and_ends() {
        let w = with_app(desktop(), "com.apple.iCal");
        let mut p = Pet::new(210.0, 300.0, 3.0, 5);
        p.auto_costume = false;
        p.support = Some(Support::Window(2));
        p.set(Act::Idle, 9.0);
        p.trick(Trick::Place, &w);
        let mut at = None;
        for _ in 0..60 * 30 {
            p.update(&w, 1.0 / 60.0);
            if p.act == Act::Place(Place::Camp) {
                // Stays put: the main loop can lower the frame rate.
                assert_eq!(*at.get_or_insert(p.x), p.x);
            } else if at.is_some() {
                break;
            }
        }
        assert!(at.is_some_and(|x| x >= 206.0 + 120.0), "{at:?}");
        // It may have found something there.
        assert!(matches!(p.act, Act::Idle | Act::Show), "{:?}", p.act);
    }

    #[test]
    fn floor_scene_follows_front_app_and_unknown_app_has_none() {
        let mut w = with_app(desktop(), "com.example.unknown");
        let mut p = Pet::new(150.0, 1117.0, 3.0, 5);
        p.auto_costume = false;
        p.support = Some(Support::Floor);
        p.trick(Trick::Place, &w);
        assert_eq!(p.act, Act::Startle);
        w.front_place = Some(Place::Trail);
        p.trick(Trick::Place, &w);
        for _ in 0..60 {
            p.update(&w, 1.0 / 60.0);
        }
        assert_eq!(p.act, Act::Place(Place::Trail));
    }
}
