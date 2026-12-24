//! Network for guests: UDP inside the local network only, no encryption or signatures.
//! Every packet is treated as hostile: anything that does not parse strictly is silently dropped.

use crate::pet::{Accessory, Costume};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};

pub const GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 77, 33);
pub const PORT: u16 = 47733;
/// All packets have one length: a reply is never larger than the request.
pub const SIZE: usize = 96;
const VERSION: &str = "litpet/1";
/// Packets per second from one address, and addresses per second.
const PER_IP: u32 = 20;
const MAX_IPS: usize = 32;

macro_rules! words {
    ($name:ident { $($v:ident = $w:literal),* $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($v),* }
        impl $name {
            #[cfg(test)]
            pub const ALL: &'static [$name] = &[$($name::$v),*];
            fn word(self) -> &'static str { match self { $($name::$v => $w),* } }
            fn from_word(s: &str) -> Option<Self> { match s { $($w => Some($name::$v),)* _ => None } }
        }
    };
}

words!(What {
    // To everyone: "I am here and free" or "busy".
    Free = "free",
    Busy = "busy",
    // Guest: may I visit? Host: yes or no.
    Ask = "ask",
    Yes = "yes",
    No = "no",
    // Guest: still walking; already past the screen edge. Host in reply: all is still on.
    Coming = "coming",
    Enter = "enter",
    Stay = "stay",
    // Guest: let me go home.
    Recall = "recall",
    // Either: the visit is over. The other in reply: got it.
    Bye = "bye",
    Done = "done",
});

pub type Outfit = (Costume, Accessory);

/// `a` is chosen by the guest, `b` by the host; without both numbers no one can interfere with a visit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Msg {
    pub what: What,
    pub from: u64,
    pub a: u64,
    pub b: u64,
    pub outfit: Outfit,
}

impl Msg {
    pub fn encode(&self) -> [u8; SIZE] {
        let short = |s: &'static str| if s.len() <= 14 { s } else { "None" };
        let text = format!(
            "{VERSION} {} {:016x} {:016x} {:016x} {} {}",
            self.what.word(),
            self.from,
            self.a,
            self.b,
            short(self.outfit.0.key()),
            short(self.outfit.1.key())
        );
        let mut out = [b' '; SIZE];
        let n = text.len().min(SIZE);
        out[..n].copy_from_slice(&text.as_bytes()[..n]);
        out
    }

    pub fn parse(data: &[u8]) -> Option<Msg> {
        if data.len() != SIZE || !data.iter().all(|b| (0x20..0x7f).contains(b)) {
            return None;
        }
        let mut f = std::str::from_utf8(data).ok()?.trim_end_matches(' ').split(' ');
        if f.next()? != VERSION {
            return None;
        }
        let hex = |s: &str| {
            let ok = s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            if ok { u64::from_str_radix(s, 16).ok() } else { None }
        };
        let m = Msg {
            what: What::from_word(f.next()?)?,
            from: hex(f.next()?)?,
            a: hex(f.next()?)?,
            b: hex(f.next()?)?,
            // An unknown outfit from another version simply becomes no outfit.
            outfit: (
                Costume::from_key(f.next()?).unwrap_or(Costume::None),
                Accessory::from_key(f.next()?).unwrap_or(Accessory::None),
            ),
        };
        f.next().is_none().then_some(m)
    }
}

/// Input filter: is the address local, is it not too frequent, does the packet parse.
pub struct Gate {
    port: u16,
    loopback: bool,
    second: f64,
    seen: HashMap<Ipv4Addr, u32>,
}

impl Gate {
    pub fn new(port: u16) -> Gate {
        Gate { port, loopback: false, second: f64::NEG_INFINITY, seen: HashMap::new() }
    }

    pub fn admit(&mut self, from: SocketAddr, data: &[u8], now: f64) -> Option<(SocketAddrV4, Msg)> {
        let SocketAddr::V4(v4) = from else { return None };
        let ip = *v4.ip();
        let local = ip.is_private() || ip.is_link_local() || (self.loopback && ip.is_loopback());
        if !local || v4.port() != self.port {
            return None;
        }
        if now - self.second >= 1.0 {
            self.second = now;
            self.seen.clear();
        }
        if self.seen.len() >= MAX_IPS && !self.seen.contains_key(&ip) {
            return None;
        }
        let n = self.seen.entry(ip).or_insert(0);
        *n += 1;
        if *n > PER_IP {
            return None;
        }
        Msg::parse(data).map(|m| (v4, m))
    }
}

pub trait Net {
    fn poll(&mut self, now: f64) -> Vec<(SocketAddrV4, Msg)>;
    fn send(&mut self, to: SocketAddrV4, m: &Msg);
    /// Announcement to all neighbours.
    fn beacon(&mut self, m: &Msg);
}

pub struct Udp {
    sock: UdpSocket,
    gate: Gate,
    group: SocketAddrV4,
    joined: f64,
}

impl Udp {
    pub fn open(now: f64) -> std::io::Result<Udp> {
        let sock = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT))?;
        sock.set_nonblocking(true)?;
        // TTL 1: packets never leave the local network.
        sock.set_ttl(1)?;
        sock.set_multicast_ttl_v4(1)?;
        sock.set_multicast_loop_v4(false)?;
        sock.join_multicast_v4(&GROUP, &Ipv4Addr::UNSPECIFIED)?;
        Ok(Udp { sock, gate: Gate::new(PORT), group: SocketAddrV4::new(GROUP, PORT), joined: now })
    }
}

impl Net for Udp {
    fn poll(&mut self, now: f64) -> Vec<(SocketAddrV4, Msg)> {
        if now - self.joined > 30.0 {
            // The network may have changed; "already in the group" is not an error.
            self.joined = now;
            let _ = self.sock.join_multicast_v4(&GROUP, &Ipv4Addr::UNSPECIFIED);
        }
        let mut out = vec![];
        // An extra byte gives away packets that are too long.
        let mut buf = [0u8; SIZE + 1];
        for _ in 0..128 {
            match self.sock.recv_from(&mut buf) {
                Ok((n, from)) => out.extend(self.gate.admit(from, &buf[..n], now)),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => {}
            }
        }
        out
    }

    // A lost packet is harmless: everything important repeats, timeouts handle the rest.
    fn send(&mut self, to: SocketAddrV4, m: &Msg) {
        let _ = self.sock.send_to(&m.encode(), to);
    }

    fn beacon(&mut self, m: &Msg) {
        let _ = self.sock.send_to(&m.encode(), self.group);
    }
}

/// An in-memory network: it loses, repeats and delays packets. Nothing goes outside.
#[cfg(test)]
pub mod fake {
    use super::*;
    use crate::pet::Rng;
    use std::cell::RefCell;
    use std::rc::Rc;

    pub struct Hub {
        pub loss: f64,
        pub dup: f64,
        pub delay: f64,
        pub now: f64,
        pub rng: Rng,
        /// Disconnected machines.
        pub dead: Vec<SocketAddrV4>,
        /// Who, to whom, what, and when it arrives.
        pub wire: Vec<(f64, SocketAddrV4, SocketAddrV4, Vec<u8>)>,
        pub log: Vec<(SocketAddrV4, SocketAddrV4, Msg)>,
        nodes: Vec<SocketAddrV4>,
    }

    pub type Shared = Rc<RefCell<Hub>>;

    pub fn hub(loss: f64, dup: f64, delay: f64, seed: u64) -> Shared {
        let (dead, wire, log, nodes) = (vec![], vec![], vec![], vec![]);
        Rc::new(RefCell::new(Hub { loss, dup, delay, now: 0.0, rng: Rng::new(seed), dead, wire, log, nodes }))
    }

    pub struct Fake {
        hub: Shared,
        pub at: SocketAddrV4,
        gate: Gate,
    }

    pub fn node(hub: &Shared) -> Fake {
        let mut h = hub.borrow_mut();
        let at = SocketAddrV4::new(Ipv4Addr::new(192, 168, 0, h.nodes.len() as u8 + 1), PORT);
        h.nodes.push(at);
        Fake { hub: hub.clone(), at, gate: Gate::new(PORT) }
    }

    impl Net for Fake {
        fn poll(&mut self, now: f64) -> Vec<(SocketAddrV4, Msg)> {
            let mut h = self.hub.borrow_mut();
            h.now = now;
            let (mine, rest): (Vec<_>, Vec<_>) = h.wire.drain(..).partition(|p| p.2 == self.at && p.0 <= now);
            h.wire = rest;
            if h.dead.contains(&self.at) {
                return vec![];
            }
            mine.into_iter().filter_map(|p| self.gate.admit(p.1.into(), &p.3, now)).collect()
        }

        fn send(&mut self, to: SocketAddrV4, m: &Msg) {
            let h = &mut *self.hub.borrow_mut();
            h.log.push((self.at, to, *m));
            if h.dead.contains(&self.at) || h.rng.chance(h.loss) {
                return;
            }
            for _ in 0..if h.rng.chance(h.dup) { 2 } else { 1 } {
                let at = h.now + h.rng.range(0.0, h.delay);
                h.wire.push((at, self.at, to, m.encode().to_vec()));
            }
        }

        fn beacon(&mut self, m: &Msg) {
            let all = self.hub.borrow().nodes.clone();
            for to in all {
                self.send(to, m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Rng;

    fn msg(what: What) -> Msg {
        Msg { what, from: 1, a: u64::MAX, b: 0, outfit: (Costume::Astronaut, Accessory::Sunglasses) }
    }

    #[test]
    fn every_message_round_trips_at_one_size() {
        for w in What::ALL {
            for c in Costume::ALL {
                for a in Accessory::ALL {
                    let m = Msg { outfit: (*c, *a), ..msg(*w) };
                    let back = Msg::parse(&m.encode()).unwrap();
                    assert_eq!((back.what, back.from, back.a, back.b), (m.what, m.from, m.a, m.b));
                    if c.key().len() <= 14 && a.key().len() <= 14 {
                        assert_eq!(back, m);
                    }
                }
            }
        }
    }

    #[test]
    fn strict_parsing() {
        let make = |s: &str| {
            let mut b = [b' '; SIZE];
            b[..s.len()].copy_from_slice(s.as_bytes());
            Msg::parse(&b)
        };
        let z = "0000000000000000";
        let odd = make(&format!("litpet/1 ask {z} {z} {z} Hacker ../../etc")).unwrap();
        assert_eq!(odd.outfit, (Costume::None, Accessory::None));
        for bad in [
            String::new(),
            format!("litpet/2 ask {z} {z} {z} None None"),
            format!("litpet/1 steal {z} {z} {z} None None"),
            format!("litpet/1 ask +00000000000000f {z} {z} None None"),
            format!("litpet/1 ask 0 {z} {z} None None"),
            format!("litpet/1 ask {z} {z} {z} None"),
            format!("litpet/1 ask {z} {z} {z} None None extra"),
        ] {
            assert_eq!(make(&bad), None, "{bad}");
        }
        let good = msg(What::Ask).encode();
        assert_eq!(Msg::parse(&good[..SIZE - 1]), None);
        assert_eq!(Msg::parse(&[&good[..], b" "].concat()), None);
    }

    #[test]
    fn random_and_mutated_bytes_never_panic() {
        let mut r = Rng::new(4242);
        let mut byte = move || (r.f() * 256.0) as u8;
        for i in 0..200_000usize {
            let mut b: Vec<u8> = if i % 2 == 0 {
                (0..if i % 4 == 0 { SIZE } else { i % 200 }).map(|_| byte()).collect()
            } else {
                msg(What::ALL[i / 2 % What::ALL.len()]).encode().to_vec()
            };
            if i % 2 == 1 {
                for _ in 0..1 + byte() % 4 {
                    let at = byte() as usize % b.len();
                    b[at] = byte();
                }
            }
            if let Some(m) = Msg::parse(&b) {
                // Anything parsed can always be sent again without loss.
                assert_eq!(Msg::parse(&m.encode()), Some(m));
            }
        }
    }

    #[test]
    fn gate_checks_address_and_rate() {
        let mut g = Gate::new(PORT);
        let b = msg(What::Free).encode();
        let mut ok = |a: &str, t: f64| g.admit(a.parse().unwrap(), &b, t).is_some();
        assert!(ok("192.168.1.5:47733", 0.0) && ok("169.254.9.9:47733", 0.0) && ok("10.1.2.3:47733", 0.0));
        for a in ["8.8.8.8:47733", "127.0.0.1:47733", "192.168.1.5:53", "[fe80::1]:47733", "172.32.0.1:47733", "0.0.0.0:47733"] {
            assert!(!ok(a, 0.0), "{a}");
        }
        assert_eq!((0..100).filter(|_| ok("192.168.1.5:47733", 0.5)).count(), PER_IP as usize - 1);
        assert!(ok("192.168.1.5:47733", 1.5));
        // A flood from many addresses does not bloat the table.
        assert!((0..200).filter(|i| ok(&format!("10.0.0.{i}:47733"), 1.6)).count() < MAX_IPS);
    }

    #[test]
    fn real_sockets_on_loopback() {
        let open = || {
            let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
            sock.set_nonblocking(true).unwrap();
            let SocketAddr::V4(at) = sock.local_addr().unwrap() else { panic!() };
            let gate = Gate { loopback: true, ..Gate::new(0) };
            (Udp { sock, gate, group: at, joined: 0.0 }, at)
        };
        let ((mut x, ax), (mut y, ay)) = (open(), open());
        y.gate.port = ax.port();
        x.send(ay, &msg(What::Ask));
        x.sock.send_to(&[b'x'; 500], ay).unwrap();
        x.sock.send_to(&[], ay).unwrap();
        let mut got = vec![];
        for _ in 0..200 {
            got.extend(y.poll(0.0));
            if !got.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(got, vec![(ax, msg(What::Ask))]);
    }
}
