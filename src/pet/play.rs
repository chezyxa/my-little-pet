//! Games with the cursor: toys it holds, gestures over the pet, and things to catch.
//! Clicks never go to other apps' windows: everything here only watches where the cursor is.

use super::*;
use crate::finds::{self, Rarity};
use crate::home::Event;

choices!(
    /// What the cursor holds.
    Toy {
        Feather = "Feather wand",
        Laser = "Laser dot",
        Treat = "Treat",
        Soap = "Soap bubbles",
        Keepy = "Keep the ball up",
        Baton = "Teach tricks",
    }
);

choices!(Food {
    Cookie = "cookie",
    Cheese = "cheese",
    Apple = "apple",
    Pizza = "pizza",
    Fish = "fish",
});

choices!(
    /// Drawn with the baton; the label is the trick it stands for.
    Gesture {
        Circle = "somersault",
        Zigzag = "dance",
        Swipe = "jump",
    }
);

/// Bites in one treat.
pub const BITES: u32 = 4;
/// A gesture practised this many times counts as learned.
pub const LEARNED: u32 = 6;
/// What the cursor's records are about; the order matches `Nest::best`.
pub const KEEPY: usize = 0;
pub const FIVES: usize = 1;

/// Length of the feather's string in logical pixels.
const STRING: f64 = 26.0;
const BUBBLES: usize = 6;
/// Seconds from one peek to the next.
const PEEKS: f64 = 3.2;
/// Seconds between the pet's own invitations.
const OFFER_GAP: f64 = 300.0;

/// Which way the pet peeks out of its hiding place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Way {
    #[default]
    Up,
    Left,
    Down,
    Right,
}

impl Way {
    /// The direction on the screen; y grows down.
    pub fn out(self) -> (f64, f64) {
        match self {
            Way::Up => (0.0, -1.0),
            Way::Left => (-1.0, 0.0),
            Way::Down => (0.0, 1.0),
            Way::Right => (1.0, 0.0),
        }
    }
}

/// A place to hide: a point on an edge.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nook {
    pub x: f64,
    pub y: f64,
    pub way: Way,
    pub on: Option<Support>,
}

#[derive(Clone, Copy, Debug)]
pub struct Bubble {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub age: f64,
}

pub struct Play {
    pub toy: Option<Toy>,
    /// The end of the feather's string.
    pub tip: (f64, f64),
    tip_v: (f64, f64),
    /// The feather is in the pet's paws.
    pub caught: bool,
    pouncing: bool,
    /// This leap may end in a catch.
    lucky: bool,
    pounces: u32,
    misses: u32,
    pub food: Food,
    pub eaten: u32,
    bitten: u32,
    food_in: f64,
    pub bubbles: Vec<Bubble>,
    bubble_in: f64,
    popped: u32,
    /// Touches of the ball in the current game.
    pub score: u32,
    touch_in: f64,
    /// The pet's own touches since the last one by the cursor.
    heads: u32,
    /// High fives in a row.
    pub streak: u32,
    /// The number over the head and until when it stays.
    badge: (u32, f64),
    pub star: Option<Bubble>,
    star_in: f64,
    /// The baton's trail: a point and when it was drawn.
    pub trail: Vec<(f64, f64, f64)>,
    rest: f64,
    rub: f64,
    rub_way: f64,
    swing: f64,
    swing_way: f64,
    /// Spins in the air after a good swing.
    pub flip: bool,
    pub nook: Nook,
    /// What to do after landing.
    after: Option<Act>,
    offered: f64,
    /// Something may turn up when this act ends.
    prize: bool,
    last: Option<(f64, f64)>,
}

impl Default for Play {
    fn default() -> Self {
        Play {
            toy: None,
            tip: (0.0, 0.0),
            tip_v: (0.0, 0.0),
            caught: false,
            pouncing: false,
            lucky: false,
            pounces: 0,
            misses: 0,
            food: Food::Cookie,
            eaten: 0,
            bitten: 0,
            food_in: 0.0,
            bubbles: vec![],
            bubble_in: 0.0,
            popped: 0,
            score: 0,
            touch_in: 0.0,
            heads: 0,
            streak: 0,
            badge: (0, 0.0),
            star: None,
            star_in: 500.0,
            trail: vec![],
            rest: 0.0,
            rub: 0.0,
            rub_way: 0.0,
            swing: 0.0,
            swing_way: 0.0,
            flip: false,
            nook: Nook::default(),
            after: None,
            offered: 0.0,
            prize: false,
            last: None,
        }
    }
}

/// How close a point is to the stretch from `a` to `b`: a fast cursor must not skip over things.
fn gap(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let d = (b.0 - a.0, b.1 - a.1);
    let n = d.0 * d.0 + d.1 * d.1;
    let k = if n < 1e-9 { 0.0 } else { (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / n).clamp(0.0, 1.0) };
    (a.0 + d.0 * k - p.0).hypot(a.1 + d.1 * k - p.1)
}

/// Which gesture the points make; y grows down.
pub fn gesture(points: &[(f64, f64)]) -> Option<Gesture> {
    let mut p: Vec<(f64, f64)> = vec![];
    for q in points {
        if p.last().is_none_or(|l| (q.0 - l.0).hypot(q.1 - l.1) >= 10.0) {
            p.push(*q);
        }
    }
    let (a, b) = (*p.first()?, *p.last()?);
    let size = |f: fn(&(f64, f64)) -> f64| {
        let v = p.iter().map(f);
        v.clone().fold(f64::MIN, f64::max) - v.fold(f64::MAX, f64::min)
    };
    let (w, h) = (size(|q| q.0), size(|q| q.1));
    let steps: Vec<(f64, f64)> = p.windows(2).map(|s| (s[1].0 - s[0].0, s[1].1 - s[0].1)).collect();
    let length: f64 = steps.iter().map(|s| s.0.hypot(s.1)).sum();
    let turn: f64 = steps.windows(2).map(|s| (s[0].0 * s[1].1 - s[0].1 * s[1].0).atan2(s[0].0 * s[1].0 + s[0].1 * s[1].1)).sum();
    let ends = (a.0 - b.0).hypot(a.1 - b.1);
    if w.min(h) > 50.0 && w.min(h) > 0.45 * w.max(h) && turn.abs() > 1.6 * std::f64::consts::PI && ends < 0.6 * w.max(h) {
        return Some(Gesture::Circle);
    }
    // Every leg back or forth has to be long enough.
    let (mut turns, mut way, mut far) = (0, 0.0, a.0);
    for q in &p {
        let d = q.0 - far;
        if way == 0.0 && d.abs() > 40.0 {
            (way, far) = (d.signum(), q.0);
        } else if way != 0.0 && d * way > 0.0 {
            far = q.0;
        } else if way != 0.0 && d.abs() > 40.0 {
            (turns, way, far) = (turns + 1, -way, q.0);
        }
    }
    if turns >= 2 {
        return Some(Gesture::Zigzag);
    }
    (a.1 - b.1 > 90.0 && w < 0.6 * h && length < 1.4 * ends).then_some(Gesture::Swipe)
}

impl Pet {
    /// The strongest trait decides the taste.
    pub fn favourite(&self) -> Food {
        let t = &self.character.traits;
        let tastes = [(t.owl, Food::Cheese), (-t.owl, Food::Apple), (t.coder, Food::Pizza), (t.roam, Food::Fish), (0.12, Food::Cookie)];
        tastes.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).map_or(Food::Cookie, |x| x.1)
    }

    /// Take a toy, or put it away.
    pub fn take_toy(&mut self, toy: Option<Toy>, w: &World) {
        if self.play.toy == Some(Toy::Keepy) {
            self.ball.active = false;
        }
        let p = &mut self.play;
        (p.toy, p.tip, p.tip_v) = (toy, w.cursor, (0.0, 0.0));
        (p.caught, p.pouncing, p.pounces, p.misses) = (false, false, 0, 0);
        (p.eaten, p.food_in, p.score, p.popped) = (0, 0.0, 0, 0);
        p.trail.clear();
        self.stroke = 0.0;
        if self.act == Act::Hide {
            self.reveal(Act::Idle);
        }
        if toy == Some(Toy::Treat) {
            self.play.food = self.rng.pick(Food::ALL);
        }
        if toy == Some(Toy::Keepy) {
            self.ball = Ball { active: true, x: w.cursor.0, y: w.cursor.1 - 60.0, vy: -300.0, ..Default::default() };
        }
        if self.act.grounded() && !self.serving() && !self.quiet {
            self.set(Act::Idle, 0.1);
        }
    }

    /// The number to show over the head.
    pub fn badge(&self) -> Option<u32> {
        let p = &self.play;
        match () {
            _ if p.score > 0 => Some(p.score),
            _ if p.streak > 1 => Some(p.streak),
            _ => (self.clock < p.badge.1).then_some(p.badge.0),
        }
    }

    /// How deep the pet has ducked behind the edge, in logical pixels.
    pub fn sunk(&self) -> i32 {
        const DEEP: f64 = 42.0;
        const PEEK: f64 = 8.0;
        if self.act != Act::Hide {
            return 0;
        }
        let d = if self.t < 2.0 {
            (self.t / 0.4).min(1.0) * DEEP
        } else {
            // Peeks out every three seconds or so.
            let k = (self.t - 2.0) % PEEKS;
            let out = ((k - 1.4) / 0.2).clamp(0.0, 1.0) * ((PEEKS - k) / 0.2).clamp(0.0, 1.0);
            DEEP + (PEEK - DEEP) * out
        };
        d as i32
    }

    /// What to chase right now.
    fn lure(&self, w: &World) -> Option<(f64, f64)> {
        let p = &self.play;
        match p.toy? {
            Toy::Feather => (!p.caught).then_some(p.tip),
            Toy::Laser => Some(w.cursor),
            Toy::Treat => (p.eaten < BITES).then_some(w.cursor),
            Toy::Soap => {
                let (x, y) = self.center();
                let far = |b: &&Bubble| ((b.x - x).hypot(b.y - y) * 10.0) as i64;
                p.bubbles.iter().min_by_key(far).map(|b| (b.x, b.y))
            }
            Toy::Keepy => self.ball.active.then_some((self.ball.x, self.ball.y)),
            Toy::Baton => None,
        }
    }

    pub(super) fn focus(&self, w: &World) -> Option<(f64, f64)> {
        self.lure(w).filter(|_| !self.quiet)
    }

    // ---- every frame ----

    pub(super) fn play_frame(&mut self, w: &World, dt: f64) {
        let from = self.play.last.replace(w.cursor).unwrap_or(w.cursor);
        if self.quiet {
            self.play.bubbles.clear();
            self.play.star = None;
            return;
        }
        let d = dt.max(0.004);
        let v = ((w.cursor.0 - from.0) / d, (w.cursor.1 - from.1) / d);
        self.move_bubbles(w, dt);
        self.watch_star(w, from, dt);
        if self.act == Act::Hide {
            self.seek(w);
        }
        let Some(toy) = self.play.toy else { return self.rubbed(w, v, dt) };
        match toy {
            Toy::Feather => self.dangle(w, dt),
            Toy::Laser => {}
            Toy::Treat => self.offer_food(w, dt),
            Toy::Soap => self.blow(w, v, dt),
            Toy::Keepy => self.keep_up(w, from, v, dt),
            Toy::Baton => self.conduct(w, v, dt),
        }
        let Some(l) = self.lure(w) else { return };
        // Drop calm activities and follow a target that moves.
        match (self.act, self.next) {
            (Act::Idle | Act::Sit | Act::Sleep, _) if self.t > 0.25 => self.dur = self.t,
            (Act::Walk, Next::Decide) => self.set(Act::Idle, 0.05),
            (Act::Run, Next::Do(Act::Stalk | Act::Beg | Act::Idle, _)) => {
                if let Some(s) = self.seg(w) {
                    self.target = self.stand_at(l.0, s);
                }
            }
            _ => {}
        }
    }

    /// Where to stop for a lure at x: under food and the ball, a leap away from prey.
    fn stand_at(&self, x: f64, s: Seg) -> f64 {
        let off = if matches!(self.play.toy, Some(Toy::Treat | Toy::Keepy)) { 0.0 } else { 26.0 * self.scale };
        let to = if x < self.x { x + off } else { x - off };
        to.clamp(s.x0 + 12.0, (s.x1 - 12.0).max(s.x0 + 12.0))
    }

    fn near(&self, (x, y): (f64, f64), r: f64) -> bool {
        let (cx, cy) = self.center();
        (x - cx).hypot(y - cy) < r * self.scale
    }

    /// The feather swings on its string.
    fn dangle(&mut self, w: &World, dt: f64) {
        let s = self.scale;
        if self.play.caught {
            self.play.tip = (self.x + self.facing * 9.0 * s, self.y - 8.0 * s);
            self.play.tip_v = (0.0, 0.0);
            return;
        }
        let p = &mut self.play;
        let rest = (w.cursor.0, w.cursor.1 + STRING * s);
        let k = dt.min(0.05);
        p.tip_v.0 += ((rest.0 - p.tip.0) * 70.0 - p.tip_v.0 * 4.0) * k;
        p.tip_v.1 += ((rest.1 - p.tip.1) * 70.0 - p.tip_v.1 * 4.0) * k;
        p.tip.0 += p.tip_v.0 * k;
        p.tip.1 += p.tip_v.1 * k;
        let (dx, dy) = (p.tip.0 - w.cursor.0, p.tip.1 - w.cursor.1);
        let (d, max) = (dx.hypot(dy), STRING * 1.25 * s);
        if d > max {
            p.tip = (w.cursor.0 + dx / d * max, w.cursor.1 + dy / d * max);
        }
        let tip = p.tip;
        if p.pouncing && p.lucky && self.act == Act::Jump && self.near(tip, 13.0) {
            self.play.caught = true;
            self.puff(Kind::Star, 5, 60.0);
        }
    }

    fn offer_food(&mut self, w: &World, dt: f64) {
        if self.play.eaten >= BITES {
            self.play.food_in -= dt;
            if self.play.food_in <= 0.0 {
                self.play.food = self.rng.pick(Food::ALL);
                self.play.eaten = 0;
            }
            return;
        }
        let ready = matches!(self.act, Act::Idle | Act::Sit | Act::Beg | Act::Run | Act::Walk | Act::Hop | Act::Land);
        if self.act == Act::Munch {
            self.play.eaten = (self.play.bitten + (self.t / 0.6) as u32).min(BITES - 1);
            if !self.near(w.cursor, 21.0) {
                // Taken away half eaten.
                self.set(Act::Beg, 1.5);
            }
        } else if ready && self.support.is_some() && self.near(w.cursor, 14.0) {
            self.play.bitten = self.play.eaten;
            self.set(Act::Munch, (BITES - self.play.eaten) as f64 * 0.6);
        }
    }

    fn blow(&mut self, w: &World, v: (f64, f64), dt: f64) {
        self.play.bubble_in -= dt;
        if v.0.hypot(v.1) > 450.0 && self.play.bubble_in <= 0.0 && self.play.bubbles.len() < BUBBLES {
            self.play.bubble_in = 0.16;
            let b = Bubble { x: w.cursor.0, y: w.cursor.1, vx: (v.0 * 0.08).clamp(-90.0, 90.0), vy: self.rng.range(-20.0, 30.0), age: self.rng.range(0.0, 2.0) };
            self.play.bubbles.push(b);
        }
    }

    fn move_bubbles(&mut self, w: &World, dt: f64) {
        if self.play.bubbles.is_empty() {
            return;
        }
        for b in &mut self.play.bubbles {
            b.age += dt;
            b.vx *= 1.0 - (0.6 * dt).min(1.0);
            b.vy += (14.0 - b.vy) * (0.8 * dt).min(1.0);
            b.x += (b.vx + (b.age * 2.0).sin() * 16.0) * dt;
            b.y += b.vy * dt;
        }
        let (c, r) = (self.center(), 14.0 * self.scale);
        let free = self.act != Act::Hide;
        let before = self.play.bubbles.len();
        self.play.bubbles.retain(|b| !free || (b.x - c.0).hypot(b.y - c.1) > r);
        let popped = before - self.play.bubbles.len();
        if popped > 0 {
            self.play.popped += popped as u32;
            self.puff(Kind::Spark, 5, 80.0);
        }
        self.play.bubbles.retain(|b| b.age < 14.0 && b.y < w.nearest_screen(b.x, b.y).y1 - 4.0);
    }

    fn keep_up(&mut self, w: &World, from: (f64, f64), v: (f64, f64), dt: f64) {
        let s = self.scale;
        self.play.touch_in -= dt;
        if !self.ball.active {
            // It got bored of lying around.
            return self.take_toy(None, w);
        }
        if std::mem::take(&mut self.ball.fell) && self.play.score > 0 {
            return self.dropped(w);
        }
        if self.ball.held {
            self.play.score = 0;
            return;
        }
        let top = w.nearest_screen(self.ball.x, self.ball.y).y0 + 40.0;
        if self.ball.y < top {
            self.ball.vy = self.ball.vy.max(0.0);
            return;
        }
        // A cursor left lying around does not play.
        self.play.rest = if v.0.hypot(v.1) > 40.0 { 0.0 } else { self.play.rest + dt };
        if self.play.touch_in > 0.0 || self.ball.vy < -80.0 {
            return;
        }
        let c = (self.ball.x, self.ball.y - 5.0 * s);
        if self.play.rest < 0.3 && gap(c, from, w.cursor) < 9.0 * s {
            self.play.heads = 0;
            self.ball.vy = -560.0;
            self.ball.vx = ((c.0 - w.cursor.0) * 5.0 + v.0 * 0.12).clamp(-240.0, 240.0);
        } else if self.play.score > 0 && self.play.heads < 2 && self.ball.vy > 0.0 && self.near(c, 15.0) && self.act != Act::Held {
            // It helps, but does not play instead of you.
            self.play.heads += 1;
            self.ball.vy = -500.0;
            self.ball.vx = self.rng.range(-70.0, 70.0);
            if matches!(self.act, Act::Idle | Act::Run | Act::Walk | Act::Sit) {
                self.set(Act::Hop, 0.4);
            }
        } else {
            return;
        }
        self.play.touch_in = 0.2;
        self.play.score += 1;
    }

    /// The ball touched the ground: the game is over.
    fn dropped(&mut self, w: &World) {
        let n = std::mem::take(&mut self.play.score);
        self.play.badge = (n, self.clock + 3.0);
        self.character.played();
        let record = n > w.nest.best[KEEPY];
        self.record(KEEPY, n, w);
        if self.support.is_some() && self.act.grounded() && self.act != Act::Serve {
            self.play.prize = n >= 5;
            let good = record && n > 2 || n >= 10;
            self.set(if good { Act::Hop } else { Act::Puzzled }, 1.4);
        }
    }

    fn record(&mut self, what: usize, n: u32, w: &World) {
        if n > w.nest.best[what] {
            self.effects.push(Event::Best(what, n));
            if n > 2 {
                for c in 0..6 {
                    self.puff(Kind::Confetti(c), 2, 130.0);
                }
            }
        }
    }

    /// The baton: remember the line, and once the cursor stops, see what it was.
    fn conduct(&mut self, w: &World, v: (f64, f64), dt: f64) {
        let now = self.clock;
        self.play.trail.retain(|p| now - p.2 < 2.5);
        if v.0.hypot(v.1) > 80.0 {
            self.play.rest = 0.0;
            self.play.trail.push((w.cursor.0, w.cursor.1, now));
            return;
        }
        self.play.rest += dt;
        if self.play.rest < 0.18 || self.play.trail.is_empty() {
            return;
        }
        let line: Vec<_> = self.play.trail.drain(..).map(|p| (p.0, p.1)).collect();
        if let Some(g) = gesture(&line) {
            self.lesson(g, w);
        }
    }

    /// The first tries are often wrong; practice helps.
    fn lesson(&mut self, g: Gesture, w: &World) {
        if self.support.is_none() || !matches!(self.act, Act::Idle | Act::Sit | Act::Walk | Act::Run | Act::Sleep | Act::Puzzled) {
            return;
        }
        let known = w.nest.skill[g as usize];
        let right = self.rng.chance((0.35 + 0.1 * known as f64).min(0.97));
        self.effects.push(Event::Lesson(g as usize));
        let shown = if right { g } else { Gesture::ALL[(g as usize + 1 + self.rng.chance(0.5) as usize) % 3] };
        if !right && self.rng.chance(0.4) {
            return self.set(Act::Puzzled, 1.6);
        }
        match shown {
            Gesture::Circle => self.set(Act::Flip, 0.9),
            Gesture::Zigzag => self.set(Act::Dance, 3.0),
            Gesture::Swipe => self.set(Act::Hop, 1.2),
        }
        if right {
            self.puff(Kind::Star, 6, 70.0);
            self.character.played();
            self.play.prize = true;
        }
    }

    /// Quick strokes back and forth tickle; slow ones are petting.
    fn rubbed(&mut self, w: &World, v: (f64, f64), dt: f64) {
        let p = &mut self.play;
        p.rub = (p.rub - 1.6 * dt).max(0.0);
        if v.0.abs() > 180.0 {
            let turned = std::mem::replace(&mut p.rub_way, v.0.signum()) != v.0.signum();
            if turned && self.hit(w.cursor.0, w.cursor.1) {
                self.play.rub += 1.0;
            }
        }
        if self.play.rub < 4.0 {
            return;
        }
        if self.act == Act::Tickle {
            self.dur = (self.t + 1.2).min(6.0);
        } else if self.support.is_some() && self.act.grounded() && !self.serving() && !matches!(self.act, Act::Hide | Act::HighFive | Act::Clap) {
            self.play.rub = 2.5;
            self.stroke = 0.0;
            self.character.stroked();
            self.play.prize = true;
            self.set(Act::Tickle, 2.4);
        }
    }

    // ---- the falling star ----

    fn watch_star(&mut self, w: &World, from: (f64, f64), dt: f64) {
        let night = !(6..20).contains(&w.hour);
        if let Some(b) = &mut self.play.star {
            b.age += dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            let (at, s) = ((b.x, b.y), w.nearest_screen(b.x, b.y));
            if gap(at, from, w.cursor) < 13.0 * self.scale {
                self.play.star = None;
                self.catch_star();
            } else if !s.contains(at.0, at.1) || at.1 > s.y1 - 50.0 {
                self.play.star = None;
            }
            return;
        }
        if night && w.idle < 20.0 && !w.typing && !w.gaming {
            self.play.star_in -= dt;
            if self.play.star_in <= 0.0 {
                self.play.star_in = self.rng.range(900.0, 2400.0);
                self.drop_star(w);
            }
        }
    }

    pub fn drop_star(&mut self, w: &World) {
        let s = w.nearest_screen(w.cursor.0, w.cursor.1);
        let x = s.x0 + s.w() * self.rng.range(0.2, 0.8);
        let way = if x > (s.x0 + s.x1) / 2.0 { -1.0 } else { 1.0 };
        self.play.star = Some(Bubble { x, y: s.y0 + 40.0, vx: way * self.rng.range(50.0, 110.0), vy: 75.0, age: 0.0 });
    }

    /// A star is always worth something rare.
    fn catch_star(&mut self) {
        self.character.played();
        let from = Spot::Games.range().start;
        let opts: Vec<_> = (from..from + finds::SET)
            .filter(|i| finds::rarity(*i) >= Rarity::Rare)
            .map(|i| (finds::rarity(i).weight() * if self.chore.bag.has(i) { 1.0 } else { 3.0 }, i))
            .collect();
        let i = self.rng.weighted(&opts).unwrap_or(from);
        if self.support.is_some() && self.act.grounded() && !self.serving() {
            self.chore.catch = i;
            self.show_find();
        } else {
            self.effects.push(Event::Found(i));
        }
    }

    // ---- hide and seek, high five ----

    /// Free to invite someone to play: the user is around and not busy.
    pub(super) fn may_offer(&self, w: &World) -> bool {
        self.play.toy.is_none() && self.clock - self.play.offered > OFFER_GAP && w.idle < 8.0 && !w.typing && !w.gaming && self.near(w.cursor, 150.0)
    }

    pub fn high_five(&mut self, w: &World) {
        if self.support.is_none() {
            return;
        }
        (self.play.offered, self.play.streak) = (self.clock, 0);
        self.facing = if w.cursor.0 < self.x { -1.0 } else { 1.0 };
        self.set(Act::HighFive, 4.0);
    }

    /// Clicked with the paw up.
    pub(super) fn slap(&mut self) {
        self.play.streak += 1;
        let n = 4 + self.play.streak.min(8) as usize;
        self.puff(Kind::Star, n, 90.0);
        self.character.played();
        self.set(Act::Clap, 0.4);
    }

    pub fn hide_away(&mut self, w: &World) {
        if self.seg(w).is_none() {
            return;
        }
        self.play.offered = self.clock;
        // Ducks right here first.
        self.play.nook = Nook { x: self.x, y: self.y, way: Way::Up, on: self.support };
        self.set(Act::Hide, 34.0);
    }

    /// Another place to peek out of: away from the last one and from the cursor.
    fn nook(&mut self, w: &World) -> Nook {
        let s = w.nearest_screen(self.x, self.y - 1.0);
        // The body along the edge, and how far it sticks out.
        let (pad, out) = (14.0 * self.scale, 22.0 * self.scale);
        let top = s.y0 + w.menu;
        let mut best = (-1.0, Nook::default());
        for _ in 0..40 {
            let k = self.rng.f();
            let mut spot = |a: f64, b: f64| (b - a > 1.0).then(|| a + (b - a) * self.rng.f());
            let far = |x: f64, y: f64| w.screen_at(x, y).is_none();
            // Tops of windows, the Dock and the floor; sides of the screen; its top; sides of windows.
            let found = if k < 0.3 {
                let i = (k / 0.3 * w.segs.len() as f64) as usize;
                w.segs.get(i).filter(|g| g.y > s.y0 && g.y <= s.y1).and_then(|g| {
                    spot(g.x0 + pad, g.x1 - pad).filter(|x| s.contains(*x, g.y - 1.0)).map(|x| Nook { x, y: g.y, way: Way::Up, on: Some(g.on) })
                })
            } else if k < 0.55 {
                let left = k < 0.425;
                spot(top + pad, s.y1 - pad).and_then(|y| {
                    // A side Dock is an edge as well.
                    let (l, r) = w.span(s, y);
                    let (x, way) = if left { (l, Way::Right) } else { (r, Way::Left) };
                    far(if left { s.x0 - 5.0 } else { s.x1 + 5.0 }, y).then_some(Nook { x, y, way, on: None })
                })
            } else if k < 0.67 {
                spot(s.x0 + pad, s.x1 - pad).filter(|x| far(*x, s.y0 - 5.0)).map(|x| Nook { x, y: top, way: Way::Down, on: None })
            } else {
                let i = ((k - 0.67) / 0.33 * w.windows.len() as f64) as usize;
                w.windows.get(i).and_then(|win| {
                    let left = (k * 1e4) as i64 % 2 == 0;
                    let (x, way, d) = if left { (win.rect.x0, Way::Left, -1.0) } else { (win.rect.x1, Way::Right, 1.0) };
                    let y = spot(win.rect.y0.max(top) + pad, win.rect.y1.min(s.y1) - pad)?;
                    // The edge must be in view, with nothing in front of it.
                    let clear = [-pad, 0.0, pad].iter().all(|v| [-3.0, 3.0].iter().all(|u| !w.windows[..i].iter().any(|f| f.rect.contains(x + u, y + v))));
                    let (l, r) = w.span(s, y);
                    (clear && x + d * out > l && x + d * out < r && x > l && x < r).then_some(Nook { x, y, way, on: Some(Support::Window(win.id)) })
                })
            };
            let Some(n) = found else { continue };
            let room = (n.x - self.x).hypot(n.y - self.y).min((n.x - w.cursor.0).hypot(n.y - w.cursor.1)).min(260.0);
            // Rather a new kind of edge than the same one again.
            let room = room + if n.way != self.play.nook.way { 60.0 } else { 0.0 };
            if room > best.0 {
                best = (room, n);
            }
        }
        best.1
    }

    /// Ducks, moves out of sight and peeks out of a new place every time.
    pub(super) fn hiding(&mut self, w: &World, dt: f64) {
        let n = self.play.nook;
        if n.way == Way::Up {
            if self.follow(w).is_none() {
                return self.reveal(Act::Idle);
            }
        } else if let Some(Support::Window(id)) = n.on {
            // Stays at the edge of its window, wherever that goes.
            let Some(r) = w.window(id).map(|w| w.rect) else { return self.reveal(Act::Idle) };
            let (at, old) = ((r.x0, r.y0), self.anchor.unwrap_or((r.x0, r.y0)));
            self.x = if n.way == Way::Left { r.x0 } else { r.x1 };
            self.y += at.1 - old.1;
            self.anchor = Some(at);
        }
        let turn = |t: f64| ((t - 2.0) / PEEKS).floor();
        let ducked = self.t >= 0.5 && self.t - dt < 0.5;
        if ducked || self.t > 2.0 + PEEKS && turn(self.t) != turn(self.t - dt) {
            let n = self.nook(w);
            self.play.nook = n;
            (self.x, self.y, self.facing, self.anchor) = (n.x, n.y, 1.0, None);
            self.support = n.on.filter(|_| n.way == Way::Up);
        }
        if self.t >= self.dur {
            // Nobody found it.
            self.puff(Kind::Confetti(0), 8, 100.0);
            self.reveal(Act::Wave);
        }
    }

    /// Comes out of hiding: at once, or by jumping down from a side or the top.
    fn reveal(&mut self, act: Act) {
        self.anchor = None;
        if self.support.is_some() {
            return self.set(act, 1.6);
        }
        let ((dx, dy), s) = (self.play.nook.way.out(), self.scale);
        self.x += dx * 13.0 * s;
        self.y += if dy > 0.0 { 20.0 * s } else { 8.0 * s };
        (self.vx, self.vy) = (dx * 150.0, if dy > 0.0 { 0.0 } else { -160.0 });
        self.fall(None);
        self.play.after = Some(act);
    }

    fn seek(&mut self, w: &World) {
        if self.t > 2.2 && self.hit(w.cursor.0, w.cursor.1) {
            self.found();
        }
    }

    pub(super) fn found(&mut self) {
        self.character.played();
        self.puff(Kind::Star, 6, 80.0);
        self.at(Kind::Bang, 0.0, 22.0, 0.0, -8.0, 0.8);
        self.play.prize = true;
        self.reveal(Act::Hop);
    }

    // ---- being held ----

    /// Swinging from side to side in the hand.
    pub(super) fn sway(&mut self, dt: f64) {
        let p = &mut self.play;
        p.swing = (p.swing - 0.9 * dt).max(0.0);
        if self.vx.abs() > 450.0 && p.swing_way != self.vx.signum() {
            p.swing_way = self.vx.signum();
            p.swing += 1.0;
        }
    }

    pub(super) fn let_go(&mut self) {
        self.play.flip = std::mem::take(&mut self.play.swing) >= 3.0;
        self.play.swing_way = 0.0;
        self.play.after = None;
    }

    /// After touching down.
    pub(super) fn landed(&mut self, w: &World) {
        let pounced = std::mem::take(&mut self.play.pouncing);
        let flip = std::mem::take(&mut self.play.flip);
        if let Some(a) = self.play.after.take() {
            return self.set(a, 1.6);
        }
        if self.act == Act::Dizzy {
            self.play.caught = false;
            return;
        }
        if flip {
            self.play.prize = true;
            for c in 0..6 {
                self.puff(Kind::Confetti(c), 1, 110.0);
            }
            return self.set(Act::Bow, 1.8);
        }
        if self.play.caught {
            return self.set(Act::Chew, 2.6);
        }
        if !pounced {
            return;
        }
        match self.play.toy {
            Some(Toy::Feather) => {
                self.play.misses += 1;
                if self.play.pounces >= 7 {
                    // Teased for too long.
                    (self.play.pounces, self.play.misses) = (0, 0);
                    self.facing = if w.cursor.0 < self.x { 1.0 } else { -1.0 };
                    self.set(Act::Sulk, 4.5);
                }
            }
            Some(Toy::Laser) => {
                if self.play.pounces >= 5 {
                    self.play.pounces = 0;
                    self.character.played();
                    self.play.prize = true;
                    self.set(Act::Hop, 1.0);
                } else if self.near(w.cursor, 26.0) {
                    // It was right here!
                    self.set(Act::Puzzled, 1.1);
                }
            }
            Some(Toy::Soap) if self.play.popped >= 5 => {
                self.play.popped = 0;
                self.character.played();
                self.play.prize = true;
                self.set(Act::Hop, 1.0);
            }
            _ => {}
        }
    }

    // ---- decisions ----

    /// Plays with whatever the cursor holds; `false` means there is nothing to do.
    pub(super) fn play_along(&mut self, w: &World, seg: Seg) -> bool {
        let Some(toy) = self.play.toy.filter(|_| !self.quiet) else { return false };
        let s = self.scale;
        let Some(l) = self.lure(w) else {
            if toy == Toy::Soap {
                return false;
            }
            self.facing = if w.cursor.0 < self.x { -1.0 } else { 1.0 };
            self.set(Act::Idle, 0.6);
            return true;
        };
        let dx = l.0 - self.x;
        let up = self.center().1 - l.1;
        let way = if dx < 0.0 { -1.0 } else { 1.0 };
        if toy == Toy::Keepy && self.play.score == 0 {
            // Waits for the first touch.
            self.facing = way;
            self.set(Act::Idle, 0.6);
            return true;
        }
        let beside = l.0 < seg.x0 - 8.0 * s || l.0 > seg.x1 + 8.0 * s;
        let raised = matches!(self.support, Some(Support::Window(_) | Support::Dock));
        if raised && (beside || up < -30.0 * s) {
            let x = if dx < 0.0 { seg.x0 + 8.0 } else { seg.x1 - 8.0 };
            self.facing = way;
            self.go(self.inner_edge(w).unwrap_or(x), true, Next::HopOff);
            return true;
        }
        if beside || (up > 90.0 * s && self.rng.chance(0.5)) {
            if !self.try_jump(w) {
                self.set(Act::Puzzled, 1.2);
            }
            return true;
        }
        let to = self.stand_at(l.0, seg);
        self.facing = way;
        match toy {
            Toy::Keepy | Toy::Treat => {
                let then = if toy == Toy::Treat { Act::Beg } else { Act::Idle };
                if (to - self.x).abs() > 6.0 * s {
                    self.go(to, true, Next::Do(then, 1.2));
                } else {
                    self.set(then, if toy == Toy::Treat { 1.2 } else { 0.2 });
                }
            }
            _ if dx.abs() > 42.0 * s && (to - self.x).abs() > 6.0 * s => self.go(to, true, Next::Do(Act::Stalk, 0.8)),
            _ => {
                let d = self.rng.range(0.5, 1.2);
                self.set(Act::Stalk, d);
            }
        }
        true
    }

    /// Leaps so that the top of the arc is at the prey.
    fn pounce(&mut self, w: &World) {
        let Some(l) = self.lure(w) else { return self.set(Act::Idle, 0.3) };
        let s = self.scale;
        let up = self.center().1 - l.1;
        if up > 80.0 * s {
            return self.set(Act::Hop, 0.8);
        }
        let h = up.max(8.0 * s);
        let vy = (2.0 * G * h).sqrt();
        let vx = ((l.0 - self.x) / (vy / G)).clamp(-560.0, 560.0);
        self.facing = if vx < 0.0 { -1.0 } else { 1.0 };
        self.play.pounces += 1;
        self.play.lucky = self.play.misses >= 3 || self.rng.chance(0.4);
        self.play.pouncing = true;
        self.fall_from = self.y - h;
        self.set(Act::Jump, 99.0);
        (self.vx, self.vy) = (vx, -vy);
        (self.support, self.ignore) = (None, None);
    }

    /// An act of a game has ended; `false` means the usual ending will do.
    pub(super) fn play_over(&mut self, w: &World) -> bool {
        if std::mem::take(&mut self.play.prize) && self.forage(Spot::Games) {
            self.play.streak = 0;
            return true;
        }
        match self.act {
            Act::Stalk => self.pounce(w),
            Act::Chew => {
                (self.play.caught, self.play.pounces, self.play.misses) = (false, 0, 0);
                self.play.prize = true;
                self.character.played();
                self.set(Act::Hop, 1.0);
            }
            Act::Munch => {
                let yummy = self.play.food == self.favourite();
                (self.play.eaten, self.play.food_in) = (BITES, 3.0);
                self.energy = (self.energy + 0.05).min(1.0);
                self.character.played();
                self.play.prize = true;
                self.set(if yummy { Act::Love } else { Act::Hop }, if yummy { 3.0 } else { 1.0 });
            }
            Act::Clap => {
                let d = (3.2 - 0.25 * self.play.streak as f64).max(0.9);
                self.set(Act::HighFive, d);
            }
            Act::HighFive => {
                let n = std::mem::take(&mut self.play.streak);
                if n == 0 {
                    return false;
                }
                self.play.badge = (n, self.clock + 2.5);
                self.record(FIVES, n, w);
                self.play.prize = n >= 3;
                self.set(Act::Hop, 1.0);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::Home;
    use crate::world::{Dock, Rect, Win};

    const DT: f64 = 1.0 / 60.0;

    fn desktop() -> World {
        let mut w = World {
            screens: vec![Rect::new(0.0, 0.0, 1728.0, 1117.0)],
            windows: vec![Win { id: 2, pid: 1, rect: Rect::new(200.0, 300.0, 800.0, 700.0) }],
            dock: Some(Dock { rect: Rect::new(300.0, 1047.0, 1100.0, 70.0), tile: 48.0, magnify: 17.0 }),
            hour: 12,
            cursor: (50.0, 50.0),
            ..Default::default()
        };
        w.rebuild();
        w
    }

    fn pet(seed: u64) -> Pet {
        let mut p = Pet::new(850.0, 1047.0, 3.0, seed * 7919);
        p.auto_costume = false;
        p.support = Some(Support::Dock);
        p.set(Act::Idle, 0.1);
        p
    }

    /// Runs `secs` with the cursor on a path; returns the acts seen and the finds made.
    fn run(p: &mut Pet, w: &mut World, secs: f64, path: impl Fn(f64, &Pet) -> (f64, f64)) -> (Vec<Act>, usize) {
        let (mut acts, mut found) = (vec![], 0);
        for i in 0..(secs / DT) as i32 {
            w.cursor = path(i as f64 * DT, p);
            p.update(w, DT);
            if acts.last() != Some(&p.act) {
                acts.push(p.act);
            }
            found += p.effects.drain(..).filter(|e| matches!(e, Event::Found(_))).count();
            assert!(p.x > -60.0 && p.x < 1790.0 && p.y < 1138.0, "{:?} {} {}", p.act, p.x, p.y);
        }
        (acts, found)
    }

    #[test]
    fn feather_is_caught_and_teasing_offends() {
        let mut w = desktop();
        let mut p = pet(1);
        p.take_toy(Some(Toy::Feather), &w);
        let (acts, found) = run(&mut p, &mut w, 90.0, |t, _| (900.0 + (t * 0.5).sin() * 250.0, 860.0));
        for a in [Act::Run, Act::Stalk, Act::Jump, Act::Chew] {
            assert!(acts.contains(&a), "{a:?} in {acts:?}");
        }
        assert!(found > 0 && !acts.contains(&Act::Sulk));
        // Pulled up at every leap.
        let mut p = pet(2);
        p.take_toy(Some(Toy::Feather), &w);
        let (acts, _) = run(&mut p, &mut w, 60.0, |_, p| (900.0, if p.support.is_none() { 300.0 } else { 860.0 }));
        assert!(acts.contains(&Act::Sulk) && !acts.contains(&Act::Chew), "{acts:?}");
        p.take_toy(None, &w);
        assert!(!p.play.caught && p.lure(&w).is_none());
    }

    #[test]
    fn laser_leads_across_platforms() {
        let mut w = desktop();
        let mut p = pet(3);
        p.take_toy(Some(Toy::Laser), &w);
        let (acts, _) = run(&mut p, &mut w, 30.0, |_, _| (1600.0, 1100.0));
        assert!(p.support.is_none() || (p.x - 1600.0).abs() < 200.0, "{} {acts:?}", p.x);
        assert!(acts.contains(&Act::Jump) && acts.contains(&Act::Puzzled), "{acts:?}");
        run(&mut p, &mut w, 60.0, |_, _| (700.0, 1040.0));
        assert!((p.x - 700.0).abs() < 200.0, "{}", p.x);
    }

    #[test]
    fn treat_is_begged_for_and_eaten() {
        let mut w = desktop();
        let mut p = pet(4);
        p.take_toy(Some(Toy::Treat), &w);
        let (acts, _) = run(&mut p, &mut w, 8.0, |_, _| (1000.0, 900.0));
        assert!(acts.contains(&Act::Beg) && !acts.contains(&Act::Munch), "{acts:?}");
        // The favourite makes it happy.
        p.play.food = p.favourite();
        let (acts, _) = run(&mut p, &mut w, 4.0, |_, _| (1000.0, 1015.0));
        assert!(acts.contains(&Act::Munch) && acts.contains(&Act::Love), "{acts:?}");
        // Taken away: what is left stays half eaten.
        p.play.eaten = 0;
        run(&mut p, &mut w, 9.0, |_, _| (1000.0, 1015.0));
        p.play.eaten = 0;
        p.set(Act::Idle, 1.0);
        run(&mut p, &mut w, 1.6, |_, _| (1000.0, 1015.0));
        run(&mut p, &mut w, 0.5, |_, _| (1300.0, 700.0));
        assert!((1..BITES).contains(&p.play.eaten) && p.act != Act::Munch, "{} {:?}", p.play.eaten, p.act);
        let t = &mut p.character.traits;
        (t.coder, t.owl) = (0.5, -0.8);
        assert_eq!(p.favourite(), Food::Apple);
    }

    #[test]
    fn bubbles_come_from_quick_moves_and_get_popped() {
        let mut w = desktop();
        let mut p = pet(5);
        p.take_toy(Some(Toy::Soap), &w);
        run(&mut p, &mut w, 3.0, |t, _| (850.0 + t * 10.0, 850.0));
        assert!(p.play.bubbles.is_empty(), "slow moves blow nothing");
        let mut popped = 0;
        for i in 0..60 * 60 {
            let t = i as f64 * DT;
            w.cursor = (850.0 + (t * 5.0).sin() * 200.0, 900.0);
            let before = p.play.popped;
            p.update(&w, DT);
            popped += p.play.popped.saturating_sub(before);
            assert!(p.play.bubbles.len() <= BUBBLES);
        }
        assert!(popped >= 5, "{popped}");
        p.take_toy(None, &w);
        run(&mut p, &mut w, 15.0, |_, _| (50.0, 50.0));
        assert!(p.play.bubbles.is_empty());
    }

    #[test]
    fn ball_is_kept_up_until_it_drops() {
        let mut w = desktop();
        let mut p = pet(6);
        p.take_toy(Some(Toy::Keepy), &w);
        let mut best = 0;
        for i in 0..60 * 40 {
            // A careful player for half a minute, then hands off.
            let c = (p.ball.x, p.ball.y + 5.0);
            w.cursor = if i < 60 * 30 && p.ball.y > 600.0 && p.ball.vy > 0.0 { c } else { (50.0, 50.0) };
            p.update(&w, DT);
            best = best.max(p.play.score);
            for e in p.effects.drain(..) {
                if let Event::Best(k, n) = e {
                    assert_eq!(k, KEEPY);
                    w.nest.best[k] = n;
                }
            }
            assert!(p.ball.y > -30.0 && p.ball.y < 1120.0);
        }
        assert!(best >= 10, "{best}");
        assert_eq!((p.play.score, w.nest.best[KEEPY]), (0, best));
        p.take_toy(None, &w);
        assert!(!p.ball.active);
    }

    #[test]
    fn quick_strokes_tickle_and_slow_ones_do_not() {
        let mut w = desktop();
        let still = |p: &Pet| (p.x, p.y - 24.0);
        let mut p = pet(7);
        p.act = Act::Coffee;
        p.dur = 60.0;
        let (acts, _) = run(&mut p, &mut w, 3.0, |t, p| (still(p).0 + (t * 20.0).sin() * 28.0, still(p).1));
        assert!(acts.contains(&Act::Tickle), "{acts:?}");
        let mut p = pet(7);
        p.act = Act::Coffee;
        p.dur = 60.0;
        let (acts, _) = run(&mut p, &mut w, 8.0, |t, p| (still(p).0 + (t * 4.0).sin() * 28.0, still(p).1));
        assert!(acts.contains(&Act::Love) && !acts.contains(&Act::Tickle), "{acts:?}");
    }

    #[test]
    fn hidden_pet_can_be_found_or_wins() {
        let mut w = desktop();
        for seed in 1..=30 {
            let find = seed % 3 > 0;
            let mut p = pet(seed);
            p.hide_away(&w);
            run(&mut p, &mut w, 2.1, |_, _| (50.0, 50.0));
            assert!(p.act == Act::Hide && p.sunk() > 30);
            let c = p.center();
            assert!(!p.hit(c.0, c.1), "out of sight");
            // Some peeks later it is caught, or never is.
            run(&mut p, &mut w, 9.0, |_, _| (50.0, 50.0));
            let (acts, _) = run(&mut p, &mut w, 45.0, |_, p| if find { p.center() } else { (50.0, 50.0) });
            let end = acts.iter().find(|a| matches!(a, Act::Hop | Act::Wave));
            assert_eq!(end, Some(if find { &Act::Hop } else { &Act::Wave }), "{acts:?}");
            assert!(p.sunk() == 0 && p.play.after.is_none());
        }
    }

    /// Every edge gets its turn, always a new place, and the pet never slides in plain sight.
    #[test]
    fn peeks_out_of_every_edge() {
        use crate::world::Edge;
        for side in [None, Some(Edge::Left), Some(Edge::Right)] {
            let (mut ways, mut windows) = ([0; 4], 0);
            for seed in 1..=20 {
                let mut w = desktop();
                w.menu = 33.0;
                w.windows.insert(0, Win { id: 1, pid: 1, rect: Rect::new(900.0, 500.0, 500.0, 400.0) });
                if let Some(e) = side {
                    w.put_dock(w.screens[0], e, 74.0, 700.0, 33.0, (48.0, 0.0));
                }
                w.rebuild();
                let mut p = pet(seed);
                if side.is_some() {
                    (p.y, p.support) = (1117.0, Some(Support::Floor));
                }
                p.hide_away(&w);
                let (mut spots, mut out): (Vec<(f64, f64)>, bool) = (vec![], false);
                while p.act == Act::Hide {
                    // The cursor waits next to where it was seen last.
                    w.cursor = spots.last().map_or((50.0, 50.0), |s| (s.0 + 120.0, s.1));
                    let at = (p.x, p.y);
                    p.update(&w, DT);
                    let shown = p.act == Act::Hide && p.sunk() < 12 && p.t > 1.0;
                    assert!(!shown || (p.x, p.y) == at);
                    if shown && !out {
                        let (n, c) = (p.play.nook, p.center());
                        assert!(c.0 > 0.0 && c.0 < 1728.0 && c.1 > 33.0 && c.1 < 1117.0, "{n:?}");
                        let covered = w.windows[0].rect.contains(c.0, c.1) && n.on == Some(Support::Window(2));
                        assert!(!covered, "peeks out over a window in front: {n:?}");
                        ways[n.way as usize] += 1;
                        windows += (n.way != Way::Up && n.on.is_some()) as u32;
                        spots.push((p.x, p.y));
                    }
                    out = shown;
                }
                let new = |s: &[(f64, f64)]| (s[0].0 - s[1].0).hypot(s[0].1 - s[1].1) > 60.0;
                assert!(spots.len() >= 8 && spots.windows(2).all(new), "{spots:?}");
            }
            println!("{side:?}: up, left, down, right {ways:?}, window sides {windows}");
            assert!(ways.iter().all(|n| *n >= 10) && windows >= 10, "{ways:?} {windows}");
        }
    }

    /// The window it hides behind moves, then closes.
    #[test]
    fn hides_behind_a_moving_window() {
        let mut w = desktop();
        let mut p = pet(1);
        p.hide_away(&w);
        run(&mut p, &mut w, 2.5, |_, _| (50.0, 50.0));
        p.play.nook = Nook { x: 1000.0, y: 600.0, way: Way::Right, on: Some(Support::Window(2)) };
        (p.x, p.y, p.support, p.anchor) = (1000.0, 600.0, None, None);
        p.update(&w, DT);
        let r = &mut w.windows[0].rect;
        (r.x0, r.x1, r.y0, r.y1) = (r.x0 + 50.0, r.x1 + 50.0, r.y0 + 20.0, r.y1 + 20.0);
        w.rebuild();
        p.update(&w, DT);
        assert_eq!((p.x, p.y), (1050.0, 620.0));
        w.windows.clear();
        w.rebuild();
        run(&mut p, &mut w, 6.0, |_, _| (50.0, 50.0));
        assert!(p.act != Act::Hide && p.support == Some(Support::Dock), "{:?} {:?}", p.act, p.support);
    }

    #[test]
    fn high_fives_in_a_row() {
        let w = desktop();
        let mut p = pet(8);
        p.high_five(&w);
        for n in 1..=5 {
            while p.act != Act::HighFive {
                p.update(&w, DT);
            }
            p.poke();
            assert_eq!((p.act, p.play.streak), (Act::Clap, n));
        }
        for _ in 0..60 * 6 {
            p.update(&w, DT);
        }
        assert!(p.play.streak == 0 && p.effects.contains(&Event::Best(FIVES, 5)));
        // Left hanging: no record, no fuss.
        let mut p = pet(9);
        p.high_five(&w);
        for _ in 0..60 * 5 {
            p.update(&w, DT);
        }
        assert!(p.act != Act::HighFive && !p.effects.iter().any(|e| matches!(e, Event::Best(..))));
    }

    #[test]
    fn a_good_swing_ends_with_a_bow() {
        let w = desktop();
        for (swings, bow) in [(true, true), (false, false)] {
            let mut p = pet(10);
            p.grab();
            for i in 0..90 {
                let t = i as f64 * DT;
                p.drag(850.0 + if swings { (t * 14.0).sin() * 90.0 } else { t * 20.0 }, 900.0, DT);
            }
            p.release();
            (p.vx, p.vy) = (0.0, 0.0);
            let mut seen = false;
            for _ in 0..60 * 3 {
                p.update(&w, DT);
                seen |= p.act == Act::Bow;
            }
            assert!(seen == bow && !p.play.flip, "{swings}");
        }
    }

    #[test]
    fn star_falls_at_night_and_gives_a_rare_find() {
        let mut w = desktop();
        let mut p = pet(11);
        p.play.star_in = 1.0;
        run(&mut p, &mut w, 5.0, |_, _| (50.0, 1000.0));
        assert!(p.play.star.is_none(), "not by day");
        w.hour = 23;
        let mut got = vec![];
        for _ in 0..60 * 40 {
            w.cursor = p.play.star.filter(|b| b.age > 2.0).map_or((50.0, 1000.0), |b| (b.x, b.y));
            p.update(&w, DT);
            got.extend(p.effects.drain(..).filter_map(|e| if let Event::Found(i) = e { Some(i) } else { None }));
            if !got.is_empty() {
                break;
            }
        }
        assert_eq!(got.len(), 1);
        assert!(finds::spot(got[0]) == Spot::Games && finds::rarity(got[0]) >= Rarity::Rare);
        // Missed: it goes away by itself.
        p.drop_star(&w);
        run(&mut p, &mut w, 25.0, |_, _| (50.0, 1000.0));
        assert!(p.play.star.is_none());
    }

    #[test]
    fn gestures_are_told_apart() {
        let circle = |r: f64, turns: f64| (0..40).map(|i| i as f64 / 39.0 * turns * TAU).map(|a| (500.0 + a.cos() * r, 500.0 + a.sin() * r * 0.8)).collect::<Vec<_>>();
        assert_eq!(gesture(&circle(70.0, 1.0)), Some(Gesture::Circle));
        assert_eq!(gesture(&circle(120.0, -1.1)), Some(Gesture::Circle));
        assert_eq!(gesture(&circle(70.0, 0.5)), None);
        let zigzag: Vec<_> = (0..60).map(|i| i as f64).map(|i| (500.0 + (i / 60.0 * 2.0 * TAU).sin() * 90.0, 500.0 + i * 0.8)).collect();
        assert_eq!(gesture(&zigzag), Some(Gesture::Zigzag));
        let up: Vec<_> = (0..20).map(|i| (500.0 + (i % 3) as f64, 600.0 - i as f64 * 12.0)).collect();
        assert_eq!(gesture(&up), Some(Gesture::Swipe));
        let down: Vec<_> = up.iter().rev().copied().collect();
        assert_eq!(gesture(&down), None);
        assert_eq!(gesture(&[]), None);
        assert_eq!(gesture(&[(1.0, 1.0); 30]), None);
    }

    #[test]
    fn practice_makes_perfect() {
        let score = |skill: u32| {
            let mut w = desktop();
            w.nest.skill = [skill; 3];
            let mut p = pet(12);
            (0..300)
                .filter(|_| {
                    p.set(Act::Idle, 1.0);
                    p.lesson(Gesture::Circle, &w);
                    p.act == Act::Flip
                })
                .count()
        };
        let (new, old) = (score(0), score(LEARNED + 1));
        assert!((70..150).contains(&new) && old > 280, "{new} {old}");
    }

    /// The baton from the cursor to the trick, and what is remembered afterwards.
    #[test]
    fn baton_teaches() {
        let mut w = desktop();
        w.nest.skill = [20; 3];
        let mut p = pet(13);
        p.take_toy(Some(Toy::Baton), &w);
        let mut home = Home::parse("");
        for i in 0..60 * 3 {
            let a = (i as f64 / 45.0).min(1.0) * TAU;
            w.cursor = (900.0 + a.cos() * 80.0, 700.0 + a.sin() * 80.0);
            p.update(&w, DT);
            for e in p.effects.drain(..) {
                home.apply(e, 0);
            }
        }
        assert_eq!(home.nest(&w, 3.0, 0).skill, [1, 0, 0]);
    }

    /// Quiet mode and typing are not interrupted, and invitations are rare.
    #[test]
    fn does_not_impose() {
        let mut w = desktop();
        w.cursor = (900.0, 950.0);
        let mut p = pet(14);
        let count = |p: &mut Pet, w: &World| {
            let (mut n, mut was) = (0, p.act);
            for _ in 0..60 * 60 * 30 {
                p.update(w, DT);
                n += (p.act != was && (p.act == Act::Hide || p.act == Act::HighFive)) as u32;
                was = p.act;
            }
            n
        };
        let n = count(&mut p, &w);
        assert!((1..=6).contains(&n), "{n} invitations in half an hour");
        w.typing = true;
        assert_eq!(count(&mut pet(15), &w), 0);
        w.typing = false;
        let mut p = pet(16);
        p.quiet = true;
        p.take_toy(Some(Toy::Laser), &w);
        assert_eq!(count(&mut p, &w), 0);
        assert!(p.play.pounces == 0);
    }

    /// Any toy, any Dock, a wild cursor: nobody gets stuck or leaves the screen.
    #[test]
    fn every_toy_survives_a_wild_cursor() {
        use crate::world::Edge;
        for toy in Toy::ALL {
            for (k, edge) in [None, Some(Edge::Left), Some(Edge::Right)].into_iter().enumerate() {
                let mut w = desktop();
                if let Some(e) = edge {
                    w.put_dock(w.screens[0], e, 74.0, 900.0, 33.0, (48.0, 0.0));
                    w.rebuild();
                }
                let mut p = Pet::new(850.0, 500.0, 3.0, 100 + k as u64);
                p.take_toy(Some(*toy), &w);
                let mut airborne = 0.0;
                for i in 0..60 * 120 {
                    let t = i as f64 * DT;
                    w.cursor = (864.0 + (t * 1.3).sin() * 860.0, 560.0 + (t * 0.9).cos() * 555.0);
                    p.update(&w, DT);
                    p.effects.clear();
                    airborne = if p.support.is_none() { airborne + DT } else { 0.0 };
                    assert!(airborne < 60.0, "{toy:?} {edge:?}: stuck in {:?}", p.act);
                    assert!(p.x > -60.0 && p.x < 1790.0 && p.y > -300.0 && p.y < 1138.0, "{toy:?} {:?} {} {}", p.act, p.x, p.y);
                }
            }
        }
    }
}
