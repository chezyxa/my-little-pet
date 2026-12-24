//! The visit scene: leaving past the screen edge, entering from it, and games for two pets.
//! Connects the state machine in `guests.rs` with an ordinary `Pet`; independent of macOS.

use crate::guests::{Out, Status, Visit, secret};
use crate::net::{Net, Udp};
use crate::pet::{Act, Pet};
use crate::world::{Rect, Seg, Support, World};

/// Patience: look for a way on foot this long, then fly by balloon or come down by umbrella.
const PATIENCE: f64 = 18.0;

fn bottom(s: &Seg) -> bool {
    !matches!(s.on, Support::Window(_))
}

/// A screen edge with no other screen beyond it.
fn outer(w: &World, s: &Rect, side: f64, y: f64) -> bool {
    let x = if side < 0.0 { s.x0 - 5.0 } else { s.x1 + 5.0 };
    w.screen_at(x, y - 5.0).is_none()
}

fn under(p: &Pet, w: &World) -> Option<Seg> {
    let on = p.support?;
    w.segs.iter().copied().find(|s| s.on == on && p.x >= s.x0 - 4.0 && p.x <= s.x1 + 4.0)
}

/// A step outside normal physics: there is no support past the screen edge.
fn glide(p: &mut Pet, w: &World, dx: f64, dy: f64, dt: f64) {
    p.t += dt;
    p.clock += dt;
    p.x += dx * dt;
    p.y += dy * dt;
    p.phase += dx.abs() * dt / p.scale;
    if dx != 0.0 {
        p.facing = dx.signum();
    }
    p.tick_particles(w, dt);
}

fn pace(p: &Pet) -> f64 {
    165.0 * (p.scale / 3.0).max(0.8)
}

/// Let small reactions finish, interrupt everything else.
fn passing(a: Act) -> bool {
    matches!(
        a,
        Act::Idle | Act::Walk | Act::Run | Act::Land | Act::Dizzy | Act::Hop | Act::Wave | Act::Love | Act::Startle | Act::Flip
    )
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    /// The pet lives as usual, `Pet::update` is needed.
    Free,
    /// The frame has already been handled here.
    Driven,
    Over,
}

/// Leaving the screen.
#[derive(Default)]
struct Exit {
    t: f64,
    out: Option<f64>,
    fly: bool,
}

impl Exit {
    fn start(p: &mut Pet) -> Exit {
        if p.support.is_some() && p.act != Act::Held {
            p.perform(Act::Wave, 1.6);
        }
        Exit::default()
    }

    fn step(&mut self, p: &mut Pet, w: &World, dt: f64) -> Step {
        self.t += dt;
        let own_way = (self.out.is_none() || p.act == Act::Run) && (!self.fly || p.act == Act::Balloon);
        if p.act == Act::Held || !own_way {
            // It was picked up or called: start leading it again.
            (self.out, self.fly) = (None, false);
            return Step::Free;
        }
        if self.fly {
            glide(p, w, 0.0, -260.0, dt);
            let top = w.screens.iter().map(|s| s.y0).fold(f64::INFINITY, f64::min);
            return if !top.is_finite() || p.y < top - 12.0 * p.scale { Step::Over } else { Step::Driven };
        }
        if let Some(dir) = self.out {
            glide(p, w, dir * pace(p), 0.0, dt);
            let off = w.screen_at(p.x - dir * 28.0 * p.scale, p.y - 5.0).is_none();
            return if off { Step::Over } else { Step::Driven };
        }
        if self.t > PATIENCE {
            self.take_off(p);
            return Step::Driven;
        }
        let Some(seg) = under(p, w) else { return Step::Free };
        if !passing(p.act) {
            p.perform(Act::Idle, 3.0);
        }
        if !matches!(p.act, Act::Idle | Act::Walk | Act::Run) {
            return Step::Free;
        }
        let s = w.nearest_screen(p.x, p.y - 1.0);
        let left = (seg.x0 <= s.x0 + 30.0 && outer(w, &s, -1.0, p.y)).then_some((-1.0, seg.x0));
        let right = (seg.x1 >= s.x1 - 30.0 && outer(w, &s, 1.0, p.y)).then_some((1.0, seg.x1));
        let near = [left, right].into_iter().flatten().min_by(|a, b| (a.1 - p.x).abs().total_cmp(&(b.1 - p.x).abs()));
        if let Some((dir, edge)) = near {
            if (edge - p.x).abs() < 30.0 {
                p.perform(Act::Run, 99.0);
                self.out = Some(dir);
                return Step::Driven;
            }
            walk(p, edge);
        } else if matches!(seg.on, Support::Window(_)) {
            if p.act == Act::Idle {
                p.hop_off(if p.x - seg.x0 < seg.x1 - p.x { seg.x0 + 8.0 } else { seg.x1 - 8.0 });
            }
        } else {
            // From the Dock to the floor beside it.
            let floor = w.segs.iter().copied().filter(|f| f.on == Support::Floor && seg.on == Support::Dock);
            let floor = floor.filter(|f| f.x1 - f.x0 > 40.0 && (f.y - seg.y).abs() < 250.0);
            match floor.min_by(|a, b| gap(a, p.x).total_cmp(&gap(b, p.x))) {
                Some(f) => cross(p, &seg, &f),
                None => {
                    self.take_off(p);
                    return Step::Driven;
                }
            }
        }
        Step::Free
    }

    fn take_off(&mut self, p: &mut Pet) {
        p.perform(Act::Balloon, 99.0);
        p.support = None;
        self.fly = true;
    }
}

fn gap(s: &Seg, x: f64) -> f64 {
    (s.x0 - x).max(x - s.x1).max(0.0)
}

/// Run to a point; the target is refreshed rarely so as not to break the gait.
fn walk(p: &mut Pet, x: f64) {
    if p.act == Act::Idle || p.t > 0.4 {
        p.stroll(x);
    }
}

/// Move to the neighbouring segment: run to the joint and jump.
fn cross(p: &mut Pet, from: &Seg, to: &Seg) {
    let a = ((to.x0 + to.x1) / 2.0).clamp(from.x0 + 12.0, (from.x1 - 12.0).max(from.x0 + 12.0));
    let b = a.clamp(to.x0 + 20.0, (to.x1 - 20.0).max(to.x0 + 20.0));
    if (p.x - a).abs() < 10.0 {
        p.leap(b, to.y);
    } else {
        walk(p, a);
    }
}

/// Entering from past the screen edge.
struct Entrance {
    dir: f64,
    stop: f64,
}

impl Entrance {
    /// Puts the pet past the edge; if there is no edge, lowers it by umbrella.
    fn start(p: &mut Pet, w: &World, near: (f64, f64)) -> Option<Entrance> {
        let s = w.nearest_screen(near.0, near.1 - 1.0);
        p.particles.clear();
        p.perform(Act::Run, 99.0);
        let mut best: Option<(f64, f64, Seg)> = None;
        for g in w.segs.iter().filter(|g| bottom(g) && g.x1 - g.x0 > 30.0 && g.x0 >= s.x0 - 1.0 && g.x1 <= s.x1 + 1.0) {
            for (dir, edge, end) in [(1.0, s.x0, g.x0), (-1.0, s.x1, g.x1)] {
                if (edge - end).abs() < 30.0 && outer(w, &s, -dir, g.y) {
                    // Closer to the host, so they meet sooner.
                    let d = (edge - near.0).abs();
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, dir, *g));
                    }
                }
            }
        }
        let Some((_, dir, g)) = best else {
            p.call_to((s.x0 + s.x1) / 2.0, s.y0 + 60.0);
            return None;
        };
        let edge = if dir > 0.0 { s.x0 } else { s.x1 };
        let inside = (20.0 * p.scale).min((g.x1 - g.x0) / 2.0);
        (p.x, p.y, p.vx, p.vy) = (edge - dir * 28.0 * p.scale, g.y, 0.0, 0.0);
        p.support = Some(g.on);
        p.facing = dir;
        Some(Entrance { dir, stop: (if dir > 0.0 { g.x0 } else { g.x1 }) + dir * inside })
    }

    fn step(&self, p: &mut Pet, w: &World, dt: f64) -> Step {
        // It was picked up or called: normal physics from here on.
        if p.act != Act::Run {
            return Step::Over;
        }
        glide(p, w, self.dir * pace(p), 0.0, dt);
        if (p.x - self.stop) * self.dir >= 0.0 {
            p.perform(Act::Wave, 1.6);
            return Step::Over;
        }
        Step::Driven
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scene {
    Hello,
    Hop,
    Dance,
    Ball,
    Swap,
    Duet,
    /// Until the end of the visit each is on its own.
    Free,
}

const SCENES: [Scene; 7] = [Scene::Hello, Scene::Hop, Scene::Dance, Scene::Ball, Scene::Swap, Scene::Duet, Scene::Free];

/// Meeting script: come together, perform, move on.
struct Party {
    scene: usize,
    t: f64,
    /// Already performing; before that they come together.
    playing: bool,
    /// Where they meet: the segment and the guest's and host's spots.
    spot: Option<(Support, f64, f64)>,
    dropped: bool,
}

impl Party {
    fn new() -> Party {
        Party { scene: 0, t: 0.0, playing: false, spot: None, dropped: false }
    }

    fn scene(&self) -> Scene {
        SCENES[self.scene]
    }

    fn next(&mut self) {
        *self = Party { scene: (self.scene + 1).min(SCENES.len() - 1), ..Party::new() };
    }

    /// Returns the guest's new outfit if they swapped hats.
    fn step(&mut self, own: &mut Pet, guest: &mut Pet, w: &World, dt: f64) -> bool {
        self.t += dt;
        if self.scene() == Scene::Free {
            return false;
        }
        if self.playing {
            let long = match self.scene() {
                Scene::Hello => 2.2,
                Scene::Hop | Scene::Swap => 1.6,
                Scene::Dance | Scene::Duet => 8.0,
                Scene::Ball => 24.0,
                Scene::Free => 0.0,
            };
            if self.scene() == Scene::Ball {
                let flying = own.ball.active && own.ball.vy.abs() > 60.0;
                play_ball(own, flying);
                play_ball(guest, flying);
            }
            if self.t > long {
                self.next();
            }
            return false;
        }
        if self.t <= dt {
            // The gathering starts: earlier walks no longer matter.
            for p in [&mut *own, &mut *guest] {
                if p.support.is_some() && matches!(p.act, Act::Walk | Act::Run) {
                    p.perform(Act::Idle, 3.0);
                }
            }
        }
        let on_screen = |g: &Seg| bottom(g) && w.nearest_screen(guest.x, guest.y - 1.0).contains((g.x0 + g.x1) / 2.0, g.y - 1.0);
        if self.spot.is_some_and(|s| !w.segs.iter().any(|g| g.on == s.0 && s.1 > g.x0 && s.1 < g.x1)) {
            self.spot = None;
        }
        if self.spot.is_none() {
            let g = w.segs.iter().filter(|g| on_screen(g)).max_by(|a, b| (a.x1 - a.x0).total_cmp(&(b.x1 - b.x0)));
            let Some(g) = g else {
                if self.t > PATIENCE {
                    self.next();
                }
                return false;
            };
            let half = 21.0 * own.scale;
            let side = if guest.x <= own.x { -1.0 } else { 1.0 };
            let pad = (half + 14.0 * own.scale).min((g.x1 - g.x0) / 2.0);
            let mid = ((own.x + guest.x) / 2.0).clamp(g.x0 + pad, g.x1 - pad);
            let place = |k: f64| (mid + k * half).clamp(g.x0 + 3.0, g.x1 - 3.0);
            self.spot = Some((g.on, place(side), place(-side)));
        }
        let Some((on, gx, ox)) = self.spot else { return false };
        let ready = [gather(guest, w, on, gx, ox), gather(own, w, on, ox, gx)];
        if self.t > PATIENCE && !self.dropped {
            // Walking did not work out: the late one comes down by umbrella.
            self.dropped = true;
            let y = w.segs.iter().find(|g| g.on == on).map_or(own.y, |g| g.y);
            for (p, ok, x) in [(&mut *guest, ready[0], gx), (&mut *own, ready[1], ox)] {
                if !ok && p.act != Act::Held {
                    p.call_to(x, y - 160.0);
                }
            }
        }
        if ready == [true, true] || self.t > PATIENCE + 7.0 {
            self.playing = true;
            self.t = 0.0;
            return self.perform(own, guest);
        }
        false
    }

    fn perform(&mut self, own: &mut Pet, guest: &mut Pet) -> bool {
        let pair = match self.scene() {
            Scene::Hello => (Act::Wave, Act::Wave, 2.2),
            Scene::Hop | Scene::Swap => (Act::Hop, Act::Hop, 1.4),
            Scene::Dance => (Act::Dance, Act::Dance, 7.8),
            Scene::Duet => (Act::Guitar, Act::Dance, 7.8),
            Scene::Ball | Scene::Free => (Act::Hop, Act::Hop, 0.8),
        };
        for (p, act) in [(&mut *own, pair.0), (&mut *guest, pair.1)] {
            if p.support.is_some() && p.act != Act::Held {
                p.perform(act, pair.2);
            }
        }
        if self.scene() == Scene::Ball && !own.ball.active {
            own.throw_ball((own.x + guest.x) / 2.0, own.y - 150.0);
        }
        // Leave alone an outfit the owner chose by hand.
        if self.scene() == Scene::Swap && own.auto_costume && own.costume != guest.costume {
            let (c, a) = (own.costume, own.accessory);
            own.wear(guest.costume, a);
            guest.wear(c, guest.accessory);
            return true;
        }
        false
    }
}

/// Do not get distracted during the game: wait for the ball to drop and run after it at once.
fn play_ball(p: &mut Pet, flying: bool) {
    if p.support.is_none() || p.act == Act::Held {
        return;
    }
    if !passing(p.act) && p.act != Act::Kick {
        p.perform(Act::Idle, 0.3);
    }
    if p.act == Act::Idle {
        (p.t, p.dur) = if flying { (0.0, 0.3) } else { (p.t, p.dur.min(0.3)) };
    }
}

/// Leads the pet to the meeting spot; true means it stands there facing its friend.
fn gather(p: &mut Pet, w: &World, on: Support, x: f64, friend: f64) -> bool {
    let Some(seg) = under(p, w).filter(|_| p.act.grounded()) else { return false };
    if !passing(p.act) {
        p.perform(Act::Idle, 3.0);
    }
    if !matches!(p.act, Act::Idle | Act::Walk | Act::Run) {
        return false;
    }
    if seg.on == on && x >= seg.x0 && x <= seg.x1 {
        if (p.x - x).abs() < 5.0 {
            if p.act != Act::Idle {
                p.perform(Act::Idle, 3.0);
            }
            // Stand until the friend arrives: it does not look for things to do.
            (p.t, p.dur) = (0.0, 3.0);
            p.facing = if friend < p.x { -1.0 } else { 1.0 };
            return true;
        }
        walk(p, x);
    } else if matches!(seg.on, Support::Window(_)) {
        if p.act == Act::Idle {
            p.hop_off(if (x - seg.x0).abs() < (x - seg.x1).abs() { seg.x0 + 8.0 } else { seg.x1 - 8.0 });
        }
    } else if let Some(to) = w.segs.iter().find(|g| g.on == on && x >= g.x0 && x <= g.x1) {
        if gap(to, (seg.x0 + seg.x1) / 2.0) < (seg.x1 - seg.x0) / 2.0 + 60.0 && (to.y - seg.y).abs() < 250.0 {
            cross(p, &seg, to);
        } else if p.act == Act::Idle {
            (p.t, p.dur) = (0.0, 3.0);
        }
    }
    false
}

/// A guest on our desktop.
pub struct Guest {
    pub pet: Pet,
    /// Has not come on stage yet.
    fresh: bool,
    entrance: Option<Entrance>,
    party: Party,
    exit: Option<Exit>,
}

/// For the menu: what is going on with guests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Info {
    pub on: bool,
    pub online: bool,
    pub peers: usize,
    pub status: Status,
}

/// Everything about guests in the app. While off, there is no socket and no work.
pub struct Guests<N: Net = Udp> {
    on: bool,
    open: fn(f64) -> std::io::Result<N>,
    rand: fn() -> u64,
    net: Option<N>,
    retry: f64,
    polled: f64,
    visit: Visit,
    exit: Option<Exit>,
    entrance: Option<Entrance>,
    /// It is back but has not come on stage yet.
    returning: bool,
    pub guest: Option<Guest>,
}

impl Guests<Udp> {
    pub fn new() -> Self {
        Guests::with(Udp::open, secret)
    }
}

impl<N: Net> Guests<N> {
    fn with(open: fn(f64) -> std::io::Result<N>, rand: fn() -> u64) -> Self {
        Guests {
            on: false,
            open,
            rand,
            net: None,
            retry: f64::NEG_INFINITY,
            polled: f64::NEG_INFINITY,
            visit: Visit::new(rand),
            exit: None,
            entrance: None,
            returning: false,
            guest: None,
        }
    }

    /// Turn on or off; turning off sends everyone home at once and closes the socket.
    pub fn enable(&mut self, on: bool, now: f64, pet: &mut Pet) {
        if on == self.on {
            return;
        }
        self.on = on;
        self.retry = f64::NEG_INFINITY;
        self.polled = f64::NEG_INFINITY;
        if on {
            // A new number each time it is turned on, so the pet cannot be tracked by it.
            self.visit = Visit::new(self.rand);
        } else if let Some(mut net) = self.net.take() {
            let out = self.visit.close(now, &mut net);
            self.apply(out, pet);
        }
    }

    pub fn info(&self) -> Info {
        Info { on: self.on, online: self.net.is_some(), peers: self.visit.free_peers(), status: self.visit.status() }
    }

    /// Our own pet is not on the desktop.
    pub fn away(&self) -> bool {
        self.visit.status() == Status::Away
    }

    /// Frequent frames are needed.
    pub fn lively(&self) -> bool {
        let moving = |p: &Pet| !p.act.grounded() || matches!(p.act, Act::Walk | Act::Run | Act::Skate | Act::Kick);
        self.exit.is_some() || self.entrance.is_some() || self.guest.as_ref().is_some_and(|g| g.entrance.is_some() || moving(&g.pet))
    }

    pub fn go(&mut self, now: f64, pet: &Pet) {
        if self.net.is_some() && self.guest.is_none() && self.visit.ask(now) {
            self.visit.outfit = (pet.costume, pet.accessory);
        }
    }

    pub fn recall(&mut self, now: f64) {
        self.visit.recall(now);
        self.polled = f64::NEG_INFINITY;
    }

    pub fn see_off(&mut self, now: f64) {
        self.visit.see_off(now);
        self.polled = f64::NEG_INFINITY;
    }

    /// Network and agreements: several times a second, even when the pet is hidden.
    pub fn poll(&mut self, now: f64, pet: &mut Pet, hidden: bool) {
        if !self.on || now - self.polled < 0.24 {
            return;
        }
        self.polled = now;
        if self.net.is_none() && now - self.retry >= 30.0 {
            self.retry = now;
            self.net = (self.open)(now).ok();
        }
        let Some(net) = &mut self.net else { return };
        if hidden {
            // Hidden: the guest leaves at once, ours goes nowhere.
            if self.guest.take().is_some() {
                self.visit.guest_departed(now);
            }
            if self.visit.status() == Status::Leaving {
                self.visit.recall(now);
            }
        }
        let out = self.visit.poll(now, net, !hidden && pet.act != Act::Held);
        self.apply(out, pet);
    }

    fn apply(&mut self, out: Vec<Out>, pet: &mut Pet) {
        for o in out {
            match o {
                Out::Leave => {
                    self.entrance = None;
                    self.exit = Some(Exit::start(pet));
                }
                Out::Stay => {
                    self.exit = None;
                    if pet.support.is_some() && pet.act != Act::Held {
                        pet.perform(Act::Startle, 0.9);
                    } else if pet.act == Act::Balloon {
                        pet.release();
                    }
                }
                Out::Return((c, a)) => {
                    self.exit = None;
                    self.returning = true;
                    if pet.auto_costume {
                        // It swapped outfits: the costume from a file stayed with the neighbour.
                        if c != pet.costume {
                            pet.skin = None;
                        }
                        (pet.costume, pet.accessory) = (c, a);
                    }
                }
                Out::GuestCame((c, a)) => {
                    let mut p = Pet::new(pet.x, pet.y, pet.scale, (self.rand)());
                    p.auto_costume = false;
                    p.no_chores();
                    (p.costume, p.accessory) = (c, a);
                    self.guest = Some(Guest { pet: p, fresh: true, entrance: None, party: Party::new(), exit: None });
                }
                Out::GuestLeave => {
                    if let Some(g) = &mut self.guest {
                        g.entrance = None;
                        g.exit = Some(Exit::start(&mut g.pet));
                        if pet.support.is_some() && pet.act != Act::Held {
                            pet.perform(Act::Wave, 2.5);
                        }
                    }
                }
                Out::GuestGone => self.guest = None,
            }
        }
    }

    /// A stage frame. True means our pet was driven here this frame and `Pet::update` is not needed.
    pub fn frame(&mut self, now: f64, dt: f64, pet: &mut Pet, w: &mut World) -> bool {
        if self.returning && !self.away() {
            self.returning = false;
            pet.ball.active = false;
            let near = (pet.x, pet.y);
            self.entrance = Entrance::start(pet, w, near);
        }
        let mut driven = false;
        if let Some(e) = &self.entrance {
            match e.step(pet, w, dt) {
                Step::Driven => driven = true,
                _ => self.entrance = None,
            }
        }
        if let Some(e) = &mut self.exit {
            match e.step(pet, w, dt) {
                Step::Free => {}
                Step::Driven => driven = true,
                Step::Over => {
                    self.exit = None;
                    self.visit.outfit = (pet.costume, pet.accessory);
                    self.visit.departed(now);
                    pet.particles.clear();
                    pet.ball.active = false;
                    driven = true;
                }
            }
        }
        if self.guest.is_some() {
            self.host(now, dt, pet, w, driven);
        }
        driven
    }

    fn host(&mut self, now: f64, dt: f64, pet: &mut Pet, w: &mut World, busy: bool) {
        let Some(g) = &mut self.guest else { return };
        g.pet.scale = pet.scale;
        let mut step = Step::Free;
        if std::mem::take(&mut g.fresh) {
            g.entrance = Entrance::start(&mut g.pet, w, (pet.x, pet.y));
        }
        if let Some(e) = &g.entrance {
            step = e.step(&mut g.pet, w, dt);
            if step == Step::Over {
                g.entrance = None;
            }
        } else if let Some(e) = &mut g.exit {
            step = e.step(&mut g.pet, w, dt);
            if step == Step::Over {
                self.guest = None;
                self.visit.guest_departed(now);
                return;
            }
        } else if !busy && g.party.step(pet, &mut g.pet, w, dt) {
            self.visit.outfit = (g.pet.costume, g.pet.accessory);
        }
        if step == Step::Driven {
            return;
        }
        // There is one ball for two, and the host's pet simulates it.
        let ball = pet.ball;
        g.pet.ball = ball;
        // A guest does not move other people's windows.
        let can = std::mem::take(&mut w.can_move_windows);
        g.pet.update(w, dt);
        w.can_move_windows = can;
        g.pet.effects.clear();
        let b = g.pet.ball;
        if g.pet.act == Act::Kick && ball.active && !ball.held && ball.vy.abs() < 60.0 && b.vy < -200.0 {
            (pet.ball.vx, pet.ball.vy, pet.ball.y) = (b.vx, b.vy, b.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guests::{AWAY_CAP, FAREWELL, SILENCE};
    use crate::net::fake::{Fake, Shared, hub, node};
    use crate::pet::{Costume, Rng};
    use crate::world::{Dock, Win};

    const DT: f64 = 1.0 / 30.0;

    fn desk(kind: usize) -> World {
        let screen = Rect::new(0.0, 0.0, 1728.0, 1117.0);
        let dock = |x: f64, w: f64| Some(Dock { rect: Rect::new(x, 1047.0, w, 70.0), tile: 48.0, magnify: 0.0 });
        let win = |id, x, y, w, h| Win { id, pid: 1, rect: Rect::new(x, y, w, h) };
        let two = vec![win(1, 900.0, 500.0, 500.0, 400.0), win(2, 200.0, 300.0, 800.0, 700.0)];
        let (screens, windows, dock) = match kind {
            0 => (vec![screen], two, dock(300.0, 1100.0)),
            1 => (vec![screen], two, None),
            // A full-width Dock and a full-screen window.
            2 => (vec![screen], vec![win(1, 0.0, 40.0, 1728.0, 1000.0)], dock(4.0, 1720.0)),
            // The middle screen of three: no way past the edge on foot.
            _ => {
                let side = |x: f64| Rect::new(x, 0.0, 1728.0, 1117.0);
                (vec![screen, side(-1728.0), side(1728.0)], vec![], dock(300.0, 1100.0))
            }
        };
        let mut w = World { screens, windows, dock, hour: 12, month: 6, day: 1, can_move_windows: true, ..Default::default() };
        w.rebuild();
        w
    }

    struct Mac {
        pet: Pet,
        world: World,
        g: Guests<Fake>,
        now: f64,
        hidden: bool,
        guest_kicks: u32,
        together: f64,
    }

    impl Mac {
        fn new(h: &Shared, kind: usize, seed: u64) -> Mac {
            let world = desk(kind);
            let mut pet = Pet::new(500.0 + (seed % 7) as f64 * 100.0, 200.0, 3.0, seed);
            pet.auto_costume = false;
            pet.costume = if seed % 2 == 0 { Costume::Pirate } else { Costume::King };
            let mut g = Guests::with(|_| Err(std::io::ErrorKind::Other.into()), secret);
            g.enable(true, 0.0, &mut pet);
            g.net = Some(node(h));
            Mac { pet, world, g, now: 0.0, hidden: false, guest_kicks: 0, together: 0.0 }
        }

        /// The same call order as in `App::tick`.
        fn step(&mut self) {
            self.now += DT;
            self.g.poll(self.now, &mut self.pet, self.hidden);
            if self.hidden || self.g.away() {
                return;
            }
            let before = self.pet.ball;
            if !self.g.frame(self.now, DT, &mut self.pet, &mut self.world) {
                self.pet.update(&self.world, DT);
            }
            assert!(self.world.can_move_windows);
            self.pet.effects.clear();
            assert!(self.pet.x.is_finite() && self.pet.y.is_finite());
            if let Some(g) = &self.g.guest {
                if g.pet.act == Act::Kick && self.pet.act != Act::Kick && before.vy.abs() < 60.0 && self.pet.ball.vy < -200.0 {
                    self.guest_kicks += 1;
                }
                if g.pet.act == Act::Dance && (g.pet.x - self.pet.x).abs() < 160.0 && (g.pet.y - self.pet.y).abs() < 5.0 {
                    self.together += DT;
                }
            }
        }

        fn settled(&self) -> bool {
            let on = self.world.screen_at(self.pet.x, self.pet.y - 20.0).is_some();
            on && self.g.info().status == Status::Home && self.g.guest.is_none() && !self.g.lively_scene()
        }
    }

    impl<N: Net> Guests<N> {
        fn lively_scene(&self) -> bool {
            self.exit.is_some() || self.entrance.is_some() || self.returning
        }
    }

    fn run(m: &mut [Mac], secs: f64) {
        for _ in 0..(secs / DT) as usize {
            m.iter_mut().for_each(Mac::step);
        }
    }

    #[test]
    fn whole_visit_on_every_desktop() {
        let mut kicks = 0;
        for from in 0..4 {
            for to in 0..4 {
                for seed in 1..=3u64 {
                    let h = hub(0.05, 0.05, 0.3, seed);
                    let mut m = [Mac::new(&h, from, seed * 2), Mac::new(&h, to, seed * 2 + 1)];
                    m.iter_mut().for_each(|x| x.pet.auto_costume = true);
                    run(&mut m, 6.0);
                    let hat = m[0].pet.costume;
                    m[0].world.idle = 0.0;
                    let (now, pet) = (m[0].now, &m[0].pet);
                    m[0].g.go(now, pet);
                    run(&mut m, 40.0);
                    assert!(m[0].g.away() && m[1].g.guest.is_some(), "{from}->{to} seed {seed}: {:?} {:?}", m[0].pet.act, m[0].g.info());
                    run(&mut m, 80.0);
                    assert!(m[1].together > 5.0, "{from}->{to} seed {seed}: together {}", m[1].together);
                    let new = m[1].g.guest.as_ref().map(|g| g.pet.costume);
                    run(&mut m, 60.0);
                    assert!(m.iter().all(Mac::settled), "{from}->{to} seed {seed}");
                    assert_eq!(Some(m[0].pet.costume), new);
                    assert!(new != Some(hat) || m[1].pet.costume == hat);
                    kicks += m[1].guest_kicks;
                }
            }
        }
        assert!(kicks > 60, "the guest hardly played ball: {kicks}");
    }

    #[test]
    fn hand_picked_outfit_is_kept() {
        let h = hub(0.0, 0.0, 0.1, 3);
        let mut m = [Mac::new(&h, 0, 2), Mac::new(&h, 0, 3)];
        run(&mut m, 6.0);
        let (now, pet) = (m[0].now, &m[0].pet);
        m[0].g.go(now, pet);
        run(&mut m, 180.0);
        assert!(m.iter().all(Mac::settled));
        assert!(m[0].pet.costume == Costume::Pirate && m[1].pet.costume == Costume::King);
    }

    /// Grab with the mouse, hide, call, change windows, cut the network and turn guests off: everyone is home.
    #[test]
    fn meddling_never_loses_anyone() {
        let mut away = 0;
        for seed in 1..=40u64 {
            let mut r = Rng::new(seed * 104729);
            let h = hub(r.range(0.0, 0.4), 0.2, 1.0, seed);
            let mut m = [Mac::new(&h, seed as usize % 4, seed), Mac::new(&h, seed as usize / 4 % 4, seed + 1)];
            let mut gone = [0.0; 2];
            for _ in 0..(400.0 / DT) as usize {
                for i in 0..2 {
                    let x = &mut m[i];
                    match r.range(0.0, 20000.0) as u32 {
                        0..120 => x.g.go(x.now, &x.pet),
                        120..130 => x.g.recall(x.now),
                        130..140 => x.g.see_off(x.now),
                        140..180 if !x.g.away() && !x.hidden => x.pet.grab(),
                        180..190 if !x.g.away() => x.pet.call_to(800.0, 400.0),
                        190..205 => x.hidden = !x.hidden,
                        205..215 => {
                            x.world = desk(r.range(0.0, 4.0) as usize);
                        }
                        215..225 if !x.g.away() => x.pet.poke(),
                        225..228 => {
                            x.g.enable(false, x.now, &mut x.pet);
                            x.g.enable(true, x.now, &mut x.pet);
                            // Same machine, new address.
                            x.g.net = Some(node(&h));
                        }
                        228..230 => h.borrow_mut().dead.push(x.g.net.as_ref().unwrap().at),
                        230..260 => h.borrow_mut().dead.clear(),
                        _ => {}
                    }
                    if x.pet.act == Act::Held && r.chance(0.03) {
                        x.pet.release();
                    }
                    x.step();
                    gone[i] = if x.g.away() { gone[i] + DT } else { 0.0 };
                    assert!(gone[i] < AWAY_CAP + 1.0);
                    away += x.g.away() as u32;
                }
            }
            h.borrow_mut().loss = 1.0;
            for x in &mut m {
                x.hidden = false;
                if x.pet.act == Act::Held {
                    x.pet.release();
                }
            }
            run(&mut m, SILENCE * 2.0 + FAREWELL + 10.0);
            assert!(m.iter().all(Mac::settled), "seed {seed}");
        }
        assert!(away > 10_000);
    }

    #[test]
    fn disabled_means_no_socket() {
        let mut pet = Pet::new(0.0, 0.0, 3.0, 1);
        let mut g: Guests<Fake> = Guests::with(|_| panic!("a socket without permission"), secret);
        for i in 0..100 {
            g.poll(i as f64, &mut pet, false);
            assert!(!g.frame(i as f64, 0.1, &mut pet, &mut desk(0)));
            g.go(i as f64, &pet);
        }
        assert!(g.net.is_none() && !g.info().on);
        // Closing releases the network.
        let h = hub(0.0, 0.0, 0.0, 1);
        let mut m = Mac::new(&h, 0, 1);
        m.g.enable(false, 1.0, &mut m.pet);
        assert!(m.g.net.is_none());
    }
}
