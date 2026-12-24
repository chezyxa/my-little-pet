//! Visit agreement between two pets: a pure state machine without network, clock or macOS.
//! Main rule: every state has a timeout path home, even if the neighbour is silent.

use crate::net::{Msg, Net, Outfit, What};
use crate::pet::{Accessory, Costume};
use std::net::SocketAddrV4;

const BEACON: f64 = 3.0;
/// A neighbour is forgotten after being silent this long.
const PEER_TTL: f64 = 12.0;
const MAX_PEERS: usize = 16;
const ASK_FOR: f64 = 6.0;
/// Silence after which the connection counts as lost.
pub const SILENCE: f64 = 10.0;
/// How long the walk to the screen edge may take.
const LEAVE_CAP: f64 = 35.0;
pub const VISIT: f64 = 130.0;
/// How long the host waits for the guest to leave the stage.
pub const FAREWELL: f64 = 28.0;
/// The pet never stays away longer than this, whatever the host replies.
pub const AWAY_CAP: f64 = VISIT + LEAVE_CAP + FAREWELL;
const RECALL_CAP: f64 = FAREWELL + 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Link {
    peer: SocketAddrV4,
    id: u64,
    a: u64,
    b: u64,
    heard: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Home,
    /// Our pet is asking to visit but is still at home.
    Asking(Link),
    /// Accepted; walking to the screen edge.
    Leaving(Link),
    /// Away visiting: not on its own desktop.
    Away(Link, Option<f64>),
    /// We promised to host; the guest is on its way.
    Reserved(Link),
    /// The guest is here; the time is when it started leaving.
    Hosting(Link, Option<f64>),
}

/// What should happen on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    /// Ours: walk to the screen edge, then call `departed`.
    Leave,
    /// Ours: we are not going anywhere.
    Stay,
    /// Ours is back, possibly in a new outfit.
    Return(Outfit),
    GuestCame(Outfit),
    /// Time for the guest to go: see it off and call `guest_departed`.
    GuestLeave,
    /// Remove the guest immediately.
    GuestGone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Home,
    Asking,
    Leaving,
    Away,
    Hosting,
}

struct Peer {
    at: SocketAddrV4,
    id: u64,
    free: bool,
    seen: f64,
}

pub struct Visit {
    pub id: u64,
    state: State,
    since: f64,
    sent: f64,
    beacon: f64,
    peers: Vec<Peer>,
    /// Outfit: ours while we travel, the guest's while we host.
    pub outfit: Outfit,
    /// The goodbye repeats until it is confirmed or we give up.
    bye: Option<(SocketAddrV4, Msg, u32, f64)>,
    last_a: u64,
    last_peer: Option<SocketAddrV4>,
    rand: fn() -> u64,
    out: Vec<Out>,
}

/// A random number that cannot be guessed from outside.
pub fn secret() -> u64 {
    let mut b = [0u8; 8];
    unsafe { libc::arc4random_buf(b.as_mut_ptr().cast(), b.len()) };
    u64::from_ne_bytes(b)
}

impl Visit {
    pub fn new(rand: fn() -> u64) -> Visit {
        Visit {
            id: rand(),
            state: State::Home,
            since: 0.0,
            sent: f64::NEG_INFINITY,
            beacon: f64::NEG_INFINITY,
            peers: vec![],
            outfit: (Costume::None, Accessory::None),
            bye: None,
            last_a: 0,
            last_peer: None,
            rand,
            out: vec![],
        }
    }

    pub fn status(&self) -> Status {
        match self.state {
            State::Home | State::Reserved(_) => Status::Home,
            State::Asking(_) => Status::Asking,
            State::Leaving(_) => Status::Leaving,
            State::Away(..) => Status::Away,
            State::Hosting(..) => Status::Hosting,
        }
    }

    /// Free neighbours nearby.
    pub fn free_peers(&self) -> usize {
        self.peers.iter().filter(|p| p.free).count()
    }

    fn enter(&mut self, s: State, now: f64) {
        self.state = s;
        self.since = now;
        self.sent = f64::NEG_INFINITY;
    }

    fn msg(&self, what: What, l: &Link) -> Msg {
        Msg { what, from: self.id, a: l.a, b: l.b, outfit: self.outfit }
    }

    fn farewell(&mut self, l: &Link, now: f64) {
        self.bye = Some((l.peer, self.msg(What::Bye, l), 6, now));
        self.last_a = l.a;
    }

    // ---- commands ----

    /// Ask to visit someone free; if possible, not the same one as last time.
    pub fn ask(&mut self, now: f64) -> bool {
        if self.state != State::Home {
            return false;
        }
        let last = self.last_peer;
        let free = self.peers.iter().filter(|p| p.free);
        let Some(p) = free.min_by_key(|p| (Some(p.at) == last, p.id)) else { return false };
        let l = Link { peer: p.at, id: p.id, a: (self.rand)(), b: 0, heard: now };
        self.last_peer = Some(l.peer);
        self.enter(State::Asking(l), now);
        true
    }

    /// Our pet has disappeared past the screen edge.
    pub fn departed(&mut self, now: f64) {
        if let State::Leaving(l) = self.state {
            self.enter(State::Away(l, None), now);
        }
    }

    /// Call our pet home.
    pub fn recall(&mut self, now: f64) {
        match self.state {
            State::Asking(_) => self.enter(State::Home, now),
            State::Leaving(l) => self.cancel(&l, now),
            State::Away(l, None) => {
                self.state = State::Away(l, Some(now));
                self.sent = f64::NEG_INFINITY;
            }
            _ => {}
        }
    }

    /// See the guest off.
    pub fn see_off(&mut self, now: f64) {
        if let State::Hosting(l, None) = self.state {
            self.state = State::Hosting(l, Some(now));
            self.out.push(Out::GuestLeave);
        }
    }

    /// The guest has left the screen.
    pub fn guest_departed(&mut self, now: f64) {
        if let State::Hosting(l, _) | State::Reserved(l) = self.state {
            self.farewell(&l, now);
            self.enter(State::Home, now);
        }
    }

    fn cancel(&mut self, l: &Link, now: f64) {
        self.farewell(l, now);
        self.enter(State::Home, now);
        self.out.push(Out::Stay);
    }

    fn come_back(&mut self, l: &Link, now: f64) {
        self.farewell(l, now);
        self.enter(State::Home, now);
        self.out.push(Out::Return(self.outfit));
    }

    /// Goodbye before closing the socket: no time to wait for confirmation.
    pub fn close(&mut self, now: f64, net: &mut dyn Net) -> Vec<Out> {
        match self.state {
            State::Leaving(l) => self.cancel(&l, now),
            State::Away(l, _) => self.come_back(&l, now),
            State::Hosting(l, _) => {
                self.farewell(&l, now);
                self.out.push(Out::GuestGone);
            }
            State::Reserved(l) => self.farewell(&l, now),
            State::Home | State::Asking(_) => {}
        }
        self.enter(State::Home, now);
        if let Some((to, m, ..)) = self.bye.take() {
            for _ in 0..3 {
                net.send(to, &m);
            }
        }
        std::mem::take(&mut self.out)
    }

    // ---- passage of time ----

    /// Several times a second. `open`: whether we can host a guest right now.
    pub fn poll(&mut self, now: f64, net: &mut dyn Net, open: bool) -> Vec<Out> {
        for (from, m) in net.poll(now) {
            if m.from != self.id {
                self.receive(now, from, m, net, open);
            }
        }
        self.peers.retain(|p| now - p.seen < PEER_TTL);
        self.timeouts(now);
        self.transmit(now, net, open);
        std::mem::take(&mut self.out)
    }

    fn receive(&mut self, now: f64, from: SocketAddrV4, m: Msg, net: &mut dyn Net, open: bool) {
        if matches!(m.what, What::Free | What::Busy) {
            return self.notice(now, from, m);
        }
        if m.what == What::Ask {
            return self.asked(now, from, m, net, open);
        }
        if m.what == What::Done {
            if self.bye.is_some_and(|(to, b, ..)| to == from && (b.a, b.b) == (m.a, m.b)) {
                self.bye = None;
            }
            return;
        }
        // From here on, only a participant in the visit who knows its numbers.
        let ours = |l: &Link| l.peer == from && l.id == m.from && l.a == m.a && l.b == m.b;
        match self.state {
            State::Asking(l) if l.peer == from && l.id == m.from && l.a == m.a => match m.what {
                What::Yes => {
                    self.enter(State::Leaving(Link { b: m.b, heard: now, ..l }), now);
                    self.out.push(Out::Leave);
                }
                What::No => {
                    self.enter(State::Home, now);
                    self.out.push(Out::Stay);
                }
                _ => {}
            },
            State::Leaving(mut l) if ours(&l) => match m.what {
                What::Bye => {
                    net.send(from, &self.msg(What::Done, &l));
                    self.enter(State::Home, now);
                    self.out.push(Out::Stay);
                }
                What::Stay | What::Yes => {
                    l.heard = now;
                    self.state = State::Leaving(l);
                }
                _ => {}
            },
            State::Away(mut l, recalled) if ours(&l) => match m.what {
                What::Bye => {
                    self.outfit = m.outfit;
                    net.send(from, &self.msg(What::Done, &l));
                    self.enter(State::Home, now);
                    self.out.push(Out::Return(m.outfit));
                }
                What::Stay => {
                    l.heard = now;
                    // The reply to `Coming` may have been delayed, and its outfit is not ours yet.
                    if m.outfit != (Costume::None, Accessory::None) {
                        self.outfit = m.outfit;
                    }
                    self.state = State::Away(l, recalled);
                }
                _ => {}
            },
            State::Reserved(mut l) if ours(&l) => match m.what {
                What::Coming => {
                    l.heard = now;
                    self.state = State::Reserved(l);
                    net.send(from, &self.msg(What::Stay, &l));
                }
                What::Enter => {
                    l.heard = now;
                    self.outfit = m.outfit;
                    self.enter(State::Hosting(l, None), now);
                    self.out.push(Out::GuestCame(m.outfit));
                    net.send(from, &self.msg(What::Stay, &l));
                }
                What::Bye => self.dismiss(now, &l, net),
                // The guest is no longer expected on stage, so release it at once.
                What::Recall => {
                    self.outfit = m.outfit;
                    self.guest_departed(now);
                }
                _ => {}
            },
            State::Hosting(mut l, leaving) if ours(&l) => match m.what {
                What::Enter | What::Recall => {
                    l.heard = now;
                    self.state = State::Hosting(l, leaving);
                    net.send(from, &self.msg(What::Stay, &l));
                    if m.what == What::Recall {
                        self.see_off(now);
                    }
                }
                What::Bye => {
                    self.dismiss(now, &l, net);
                    self.out.push(Out::GuestGone);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn dismiss(&mut self, now: f64, l: &Link, net: &mut dyn Net) {
        net.send(l.peer, &self.msg(What::Done, l));
        self.last_a = l.a;
        self.enter(State::Home, now);
    }

    fn notice(&mut self, now: f64, at: SocketAddrV4, m: Msg) {
        let free = m.what == What::Free;
        if let Some(p) = self.peers.iter_mut().find(|p| p.at == at) {
            (p.id, p.free, p.seen) = (m.from, free, now);
        } else if self.peers.len() < MAX_PEERS {
            self.peers.push(Peer { at, id: m.from, free, seen: now });
        }
    }

    fn asked(&mut self, now: f64, from: SocketAddrV4, m: Msg, net: &mut dyn Net, open: bool) {
        if m.a == self.last_a {
            return; // A late copy from a visit that has already ended.
        }
        let accept = match self.state {
            State::Home => open,
            // A repeated question: the reply was lost.
            State::Reserved(l) if l.peer == from && l.id == m.from && l.a == m.a => {
                return net.send(from, &self.msg(What::Yes, &l));
            }
            // Both asked at once: the one with the lower number goes visiting.
            State::Asking(l) if l.peer == from && l.id == m.from => {
                if self.id < m.from {
                    return;
                }
                open
            }
            _ => false,
        };
        let mut l = Link { peer: from, id: m.from, a: m.a, b: 0, heard: now };
        if accept {
            l.b = (self.rand)();
            self.outfit = (Costume::None, Accessory::None);
            self.enter(State::Reserved(l), now);
        }
        // Exactly one reply of the same size: it cannot amplify someone else's attack.
        net.send(from, &self.msg(if accept { What::Yes } else { What::No }, &l));
    }

    fn timeouts(&mut self, now: f64) {
        let age = now - self.since;
        match self.state {
            State::Home => {}
            State::Asking(_) => {
                if age > ASK_FOR {
                    self.enter(State::Home, now);
                    self.out.push(Out::Stay);
                }
            }
            State::Leaving(l) => {
                if now - l.heard > SILENCE || age > LEAVE_CAP {
                    self.cancel(&l, now);
                }
            }
            State::Away(l, recalled) => {
                if now - l.heard > SILENCE || age > AWAY_CAP || recalled.is_some_and(|t| now - t > RECALL_CAP) {
                    self.come_back(&l, now);
                }
            }
            State::Reserved(l) => {
                if now - l.heard > SILENCE || age > LEAVE_CAP + SILENCE {
                    self.last_a = l.a;
                    self.enter(State::Home, now);
                }
            }
            State::Hosting(l, None) => {
                if now - l.heard > SILENCE || age > VISIT {
                    self.see_off(now);
                }
            }
            State::Hosting(_, Some(t)) => {
                if now - t > FAREWELL {
                    self.out.push(Out::GuestGone);
                    self.guest_departed(now);
                }
            }
        }
    }

    fn transmit(&mut self, now: f64, net: &mut dyn Net, open: bool) {
        if now - self.beacon >= BEACON {
            self.beacon = now;
            let free = open && self.state == State::Home;
            let none = (Costume::None, Accessory::None);
            let what = if free { What::Free } else { What::Busy };
            net.beacon(&Msg { what, from: self.id, a: 0, b: 0, outfit: none });
        }
        // The guest always speaks and the host only replies, so no one can be made to send packets to a third party.
        let say = match self.state {
            State::Asking(l) => Some((What::Ask, l, 1.0)),
            State::Leaving(l) => Some((What::Coming, l, 2.0)),
            State::Away(l, None) => Some((What::Enter, l, 2.0)),
            State::Away(l, Some(_)) => Some((What::Recall, l, 1.0)),
            _ => None,
        };
        if let Some((what, l, every)) = say {
            if now - self.sent >= every {
                self.sent = now;
                net.send(l.peer, &self.msg(what, &l));
            }
        }
        if let Some((to, m, left, at)) = self.bye {
            if now >= at {
                net.send(to, &m);
                self.bye = (left > 1).then_some((to, m, left - 1, now + 0.7));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::fake::{Fake, Shared, hub, node};
    use crate::pet::Rng;

    const DT: f64 = 0.25;

    /// A machine with a notional pet: it takes a few seconds to walk to the edge.
    struct Mac {
        v: Visit,
        net: Fake,
        now: f64,
        home: bool,
        guest: bool,
        walk: Option<f64>,
        guest_walk: Option<f64>,
        visits: u32,
        hosted: u32,
        away_for: f64,
    }

    impl Mac {
        fn new(h: &Shared) -> Mac {
            let mut v = Visit::new(secret);
            v.outfit = (Costume::Pirate, Accessory::Scarf);
            Mac { v, net: node(h), now: 0.0, home: true, guest: false, walk: None, guest_walk: None, visits: 0, hosted: 0, away_for: 0.0 }
        }

        fn ask(&mut self) -> bool {
            let ok = self.v.ask(self.now);
            if ok {
                self.v.outfit = (Costume::Pirate, Accessory::Scarf);
            }
            ok
        }

        fn apply(&mut self, out: Vec<Out>) {
            for o in out {
                match o {
                    Out::Leave => self.walk = Some(self.now + 4.0),
                    Out::Stay => {
                        assert!(self.home);
                        self.walk = None;
                    }
                    Out::Return(_) => {
                        assert!(!self.home, "came back twice");
                        self.home = true;
                    }
                    Out::GuestCame(_) => {
                        assert!(!self.guest && self.home);
                        self.guest = true;
                        self.hosted += 1;
                    }
                    Out::GuestLeave => self.guest_walk = Some(self.now + 5.0),
                    Out::GuestGone => (self.guest, self.guest_walk) = (false, None),
                }
            }
        }

        fn step(&mut self) {
            self.now += DT;
            // Same order as in the app: network first, then the stage.
            let out = self.v.poll(self.now, &mut self.net, true);
            self.apply(out);
            if self.walk.is_some_and(|t| self.now > t) {
                self.walk = None;
                self.home = false;
                self.visits += 1;
                self.v.departed(self.now);
            }
            if self.guest_walk.is_some_and(|t| self.now > t) {
                (self.guest, self.guest_walk) = (false, None);
                self.v.guest_departed(self.now);
            }
            self.away_for = if self.home { 0.0 } else { self.away_for + DT };
            assert!(self.away_for < AWAY_CAP + 1.0);
            assert_eq!(self.home, self.v.status() != Status::Away);
            assert_eq!(self.guest, self.v.status() == Status::Hosting);
        }

        fn calm(&self) -> bool {
            self.home && !self.guest && self.v.state == State::Home
        }
    }

    fn run(macs: &mut [&mut Mac], secs: f64) {
        for _ in 0..(secs / DT) as usize {
            macs.iter_mut().for_each(|m| m.step());
        }
    }

    fn until(macs: &mut [&mut Mac], cap: f64, done: impl Fn(&[&mut Mac]) -> bool) -> f64 {
        let mut t = 0.0;
        while !done(macs) {
            assert!(t < cap, "gave up waiting: {:?}", macs.iter().map(|m| m.v.state).collect::<Vec<_>>());
            run(macs, DT);
            t += DT;
        }
        t
    }

    #[test]
    fn quiet_visit_brings_back_new_outfit() {
        let h = hub(0.0, 0.0, 0.1, 1);
        let (mut x, mut y) = (Mac::new(&h), Mac::new(&h));
        assert!(!x.ask(), "no neighbours visible yet");
        run(&mut [&mut x, &mut y], 4.0);
        assert!(x.ask());
        until(&mut [&mut x, &mut y], 10.0, |m| m[1].guest);
        assert_eq!(y.v.outfit, (Costume::Pirate, Accessory::Scarf));
        y.v.outfit = (Costume::King, Accessory::Scarf);
        let t = until(&mut [&mut x, &mut y], 200.0, |m| m[0].home);
        assert!((VISIT..VISIT + 10.0).contains(&t), "{t}");
        assert_eq!(x.v.outfit, (Costume::King, Accessory::Scarf));
        run(&mut [&mut x, &mut y], 10.0);
        assert!(x.calm() && y.calm() && x.visits == 1 && y.hosted == 1);
    }

    #[test]
    fn recall_and_see_off() {
        for who in 0..2 {
            let h = hub(0.0, 0.0, 0.1, 1);
            let (mut x, mut y) = (Mac::new(&h), Mac::new(&h));
            run(&mut [&mut x, &mut y], 4.0);
            x.ask();
            until(&mut [&mut x, &mut y], 10.0, |m| m[1].guest);
            run(&mut [&mut x, &mut y], 9.0);
            if who == 0 { x.v.recall(x.now) } else { y.v.see_off(y.now) }
            let t = until(&mut [&mut x, &mut y], 10.0, |m| m[0].calm() && m[1].calm());
            assert!(t > 4.0, "the guest must have time to leave: {t}");
        }
    }

    /// One of the two vanishes at every moment of the visit: the other recovers by itself.
    #[test]
    fn peer_vanishes_at_every_moment() {
        for victim in 0..2 {
            for k in 0..700 {
                let h = hub(0.0, 0.0, 0.3, k + 1);
                let (mut x, mut y) = (Mac::new(&h), Mac::new(&h));
                run(&mut [&mut x, &mut y], 4.0);
                assert!(x.ask());
                run(&mut [&mut x, &mut y], k as f64 * DT);
                let (gone, left) = if victim == 0 { (&mut x, &mut y) } else { (&mut y, &mut x) };
                h.borrow_mut().dead.push(gone.net.at);
                let t = until(&mut [&mut *left], SILENCE + 6.0, |m| m[0].calm());
                assert!(t <= SILENCE + 6.0);
                // The lost but still running machine recovers by itself too.
                until(&mut [&mut *gone], SILENCE + 6.0, |m| m[0].calm());
            }
        }
    }

    #[test]
    fn closing_sends_everyone_home() {
        for victim in 0..2 {
            for k in 0..600 {
                let h = hub(0.0, 0.0, 0.1, k + 1);
                let (mut x, mut y) = (Mac::new(&h), Mac::new(&h));
                run(&mut [&mut x, &mut y], 4.0);
                x.ask();
                run(&mut [&mut x, &mut y], k as f64 * DT);
                let (shut, other) = if victim == 0 { (&mut x, &mut y) } else { (&mut y, &mut x) };
                let out = shut.v.close(shut.now, &mut shut.net);
                shut.apply(out);
                assert!(shut.home && !shut.guest);
                h.borrow_mut().dead.push(shut.net.at);
                // The goodbye arrived: waiting for the timeout is almost never needed.
                until(&mut [&mut *other], SILENCE + 1.0, |m| m[0].calm());
            }
        }
    }

    #[test]
    fn crossed_invitations_make_one_visit() {
        for seed in 1..200 {
            let h = hub(0.0, 0.3, 1.5, seed);
            let (mut x, mut y) = (Mac::new(&h), Mac::new(&h));
            run(&mut [&mut x, &mut y], 5.0);
            assert!(x.ask() && y.ask());
            run(&mut [&mut x, &mut y], 25.0);
            let (low, high) = if x.v.id < y.v.id { (&x, &y) } else { (&y, &x) };
            assert!(!low.home && high.guest && high.home, "seed {seed}: {:?} {:?}", low.v.state, high.v.state);
            run(&mut [&mut x, &mut y], 200.0);
            assert!(x.calm() && y.calm() && x.visits + y.visits == 1);
        }
    }

    /// Losses, repeats, reordering, random commands and disconnects: everyone is home in the end.
    #[test]
    fn chaos_always_ends_at_home() {
        let mut visits = 0;
        for seed in 1..=400u64 {
            let mut r = Rng::new(seed * 7919);
            let h = hub(r.range(0.0, 0.8), r.range(0.0, 0.5), r.range(0.0, 6.0), seed * 31);
            let mut m = [Mac::new(&h), Mac::new(&h), Mac::new(&h)];
            for _ in 0..(600.0 / DT) as usize {
                for i in 0..3 {
                    let now = m[i].now;
                    match r.range(0.0, 1500.0) as u32 {
                        0..60 => drop(m[i].ask()),
                        60..64 => m[i].v.recall(now),
                        64..68 => m[i].v.see_off(now),
                        68..70 => h.borrow_mut().dead.push(m[i].net.at),
                        70..90 => h.borrow_mut().dead.clear(),
                        90 => {
                            let mac = &mut m[i];
                            let out = mac.v.close(now, &mut mac.net);
                            mac.apply(out);
                        }
                        _ => {}
                    }
                    m[i].step();
                }
                assert!(h.borrow().wire.len() < 500);
            }
            // The network is cut off completely: the worst ending.
            h.borrow_mut().loss = 1.0;
            let [a, b, c] = &mut m;
            run(&mut [a, b, c], SILENCE * 2.0 + FAREWELL);
            assert!(m.iter().all(|x| x.calm()), "seed {seed}");
            visits += m.iter().map(|x| x.visits).sum::<u32>();
        }
        assert!(visits > 400, "too few visits: {visits}");
    }

    #[test]
    fn stranger_cannot_touch_the_visit() {
        let h = hub(0.0, 0.0, 0.0, 5);
        let (mut x, mut y, mut z) = (Mac::new(&h), Mac::new(&h), node(&h));
        run(&mut [&mut x, &mut y], 4.0);
        x.ask();
        until(&mut [&mut x, &mut y], 10.0, |m| m[1].guest);
        let l = match x.v.state {
            State::Away(l, _) => l,
            s => panic!("{s:?}"),
        };
        for i in 0..40 {
            for what in What::ALL {
                for to in [x.net.at, y.net.at] {
                    for id in [x.v.id, y.v.id] {
                        // A foreign address with the right numbers, and the right address with wrong ones.
                        let m = Msg { what: *what, from: id, a: l.a, b: l.b, outfit: (Costume::None, Accessory::None) };
                        z.send(to, &m);
                        let peer = if to == x.net.at { y.net.at } else { x.net.at };
                        let bad = Msg { b: l.b ^ (1 << i), ..m };
                        if !matches!(what, What::Ask | What::Free | What::Busy) {
                            h.borrow_mut().wire.push((0.0, peer, to, bad.encode().to_vec()));
                        }
                    }
                }
            }
            if i % 4 == 0 {
                run(&mut [&mut x, &mut y], 1.0);
                h.borrow_mut().wire.retain(|p| p.2 == x.net.at || p.2 == y.net.at);
            }
            assert!(!x.home && y.guest);
        }
    }

    /// At most one reply to each foreign packet, and none to announcements and garbage.
    #[test]
    fn never_amplifies() {
        for what in What::ALL {
            let h = hub(0.0, 0.0, 0.0, 5);
            let (mut x, mut z) = (Mac::new(&h), node(&h));
            let mut sent = 0;
            for i in 0..80 {
                for _ in 0..(i * 7) % 5 {
                    z.send(x.net.at, &Msg { what: *what, from: 7, a: 9 + i / 30, b: i, outfit: (Costume::None, Accessory::None) });
                    sent += 1;
                }
                run(&mut [&mut x], 1.0);
            }
            let log = &h.borrow().log;
            let got = log.iter().filter(|p| p.0 == x.net.at && p.1 == z.at && !matches!(p.2.what, What::Free | What::Busy)).count();
            assert!(got <= sent, "{what:?}: {got} for {sent}");
            assert!(*what == What::Ask || got == 0, "{what:?}");
        }
    }
}
