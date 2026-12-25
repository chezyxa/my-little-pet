//! The pet's lasting marks: house, flower and collection. Time is passed in (unix seconds).

use crate::finds;
use crate::world::World;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

const HOUR: i64 = 3600;
/// How many hammering sessions it takes until the housewarming.
pub const SESSIONS: u32 = 11;
pub const HOUSE_DONE: u8 = 6;
const BUILD_GAP: i64 = 40 * 60;
/// The age at which each flower stage begins.
const STAGES: [i64; 5] = [12 * HOUR, 30 * HOUR, 54 * HOUR, 84 * HOUR, 120 * HOUR];
const THIRSTY: i64 = 8 * HOUR;
const WILTING: i64 = 24 * HOUR;
const DRY: i64 = 48 * HOUR;

/// House size in logical pixels; u is measured from its middle.
pub const HOUSE_W: f64 = 46.0;
pub const DOOR: f64 = -6.0;
/// How far from the house the pot stands on the floor: past the lantern, bench and mailbox.
const POT: f64 = 84.0;
pub const CHIMNEY: (f64, f64) = (9.0, 31.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Season {
    Winter,
    Spring,
    #[default]
    Summer,
    Autumn,
}

impl Season {
    pub fn of(month: u32) -> Season {
        match month {
            12 | 1 | 2 => Season::Winter,
            3..=5 => Season::Spring,
            9..=11 => Season::Autumn,
            _ => Season::Summer,
        }
    }
}

/// The garland hangs all December and until January 8.
pub fn festive(month: u32, day: u32) -> bool {
    month == 12 || month == 1 && day <= 8
}

/// What appears at the finished house and how many different finds it takes.
pub const PORCH: [(&str, usize); 4] = [("lantern", 2), ("bench", 5), ("mailbox", 8), ("snail", 10)];
/// Width of the lantern, bench and mailbox, each including the ones before it.
const PORCH_W: [f64; 3] = [10.0, 34.0, 46.0];
/// What the roof of the finished house gets for a growing collection.
pub const CREST: [(&str, usize); 3] = [("weathervane", 24), ("golden weathervane", 48), ("crown on the roof", finds::ALL.len())];

/// What the pet has managed to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Built,
    Planted,
    Watered,
    Found(usize),
    /// A new record in a game with the cursor.
    Best(usize, u32),
    /// One more try at a trick.
    Lesson(usize),
    /// Out of the egg.
    Born,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FlowerLook {
    /// 0: a seed in a pot, 5: a lush flower.
    pub stage: u8,
    /// 0: perky, 2: fully drooping.
    pub droop: u8,
    pub kind: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct House {
    pub x: f64,
    pub y: f64,
    /// Stands in the left corner: drawn mirrored.
    pub left: bool,
}

impl House {
    /// A point of the house on screen, allowing for mirroring.
    pub fn at(&self, u: f64, scale: f64) -> f64 {
        self.x + if self.left { -u } else { u } * scale
    }
}

/// A snapshot of the household for the pet and for drawing.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Nest {
    /// The spot for the house; `None` means nowhere.
    pub house: Option<House>,
    pub stage: u8,
    pub build: bool,
    /// The pot's spot: the top edge of the Dock, or the floor past the yard if there is no Dock at the bottom.
    pub flower: Option<(f64, f64)>,
    /// `None` means not planted yet.
    pub look: Option<FlowerLook>,
    pub water: bool,
    /// How much furniture stands by the house.
    pub porch: u8,
    /// The snail has been earned.
    pub has_snail: bool,
    /// Where it is right now.
    pub snail: Option<f64>,
    /// The rarest finds by the house.
    pub decor: [Option<usize>; 3],
    /// How many of `CREST` have been earned.
    pub crest: u8,
    pub bag: finds::Bag,
    /// Records and practice in games with the cursor, see `pet::play`.
    pub best: [u32; 2],
    pub skill: [u32; 3],
}

impl Nest {
    pub fn ready(&self) -> bool {
        self.house.is_some() && self.stage >= HOUSE_DONE
    }
}

pub struct Home {
    path: Option<PathBuf>,
    dirty: bool,
    born: Option<i64>,
    sessions: u32,
    built: i64,
    planted: Option<i64>,
    /// The flower's age at the last watering.
    grown: i64,
    watered: i64,
    found: Vec<u32>,
    dry: [u8; finds::SPOTS],
    best: [u32; 2],
    skill: [u32; 3],
}

impl Home {
    pub fn load(path: PathBuf) -> Home {
        match std::fs::read(&path) {
            Ok(b) => Home { path: Some(path), ..Home::parse(&String::from_utf8_lossy(&b)) },
            Err(e) if e.kind() == ErrorKind::NotFound => Home { path: Some(path), ..Home::parse("") },
            Err(e) => {
                // The file exists but cannot be read: do not overwrite it with an empty one.
                eprintln!("could not read the household: {e}");
                Home::parse("")
            }
        }
    }

    pub fn parse(text: &str) -> Home {
        let mut h = Home {
            path: None,
            dirty: false,
            born: None,
            sessions: 0,
            built: 0,
            planted: None,
            grown: 0,
            watered: 0,
            found: vec![0; finds::ALL.len()],
            dry: [0; finds::SPOTS],
            best: [0; 2],
            skill: [0; 3],
        };
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let Some(n) = v.trim().parse::<i64>().ok().filter(|n| *n >= 0) else { continue };
            match k.trim() {
                "sessions" => h.sessions = n.min(SESSIONS as i64) as u32,
                "built" => h.built = n,
                "born" => h.born = Some(n),
                "planted" => h.planted = Some(n),
                "grown" => h.grown = n.min(1000 * HOUR),
                "watered" => h.watered = n,
                k => {
                    if let Some(i) = k.strip_prefix("find.").and_then(|k| finds::ALL.iter().position(|x| x.key == k)) {
                        h.found[i] = n.min(999_999) as u32;
                    }
                    if let Some(i) = k.strip_prefix("dry.").and_then(|k| k.parse::<usize>().ok()).filter(|i| *i < h.dry.len()) {
                        h.dry[i] = n.min(255) as u8;
                    }
                    for (name, list) in [("best.", &mut h.best[..]), ("skill.", &mut h.skill[..])] {
                        if let Some(x) = k.strip_prefix(name).and_then(|k| k.parse::<usize>().ok()).and_then(|i| list.get_mut(i)) {
                            *x = n.min(999_999) as u32;
                        }
                    }
                }
            }
        }
        h
    }

    pub fn text(&self) -> String {
        let mut s = format!("sessions={}\nbuilt={}\n", self.sessions, self.built);
        if let Some(b) = self.born {
            s += &format!("born={b}\n");
        }
        if let Some(p) = self.planted {
            s += &format!("planted={p}\ngrown={}\nwatered={}\n", self.grown, self.watered);
        }
        for (x, n) in finds::ALL.iter().zip(&self.found).filter(|x| *x.1 > 0) {
            s += &format!("find.{}={n}\n", x.key);
        }
        for (i, n) in self.dry.iter().enumerate().filter(|x| *x.1 > 0) {
            s += &format!("dry.{i}={n}\n");
        }
        for (name, list) in [("best", &self.best[..]), ("skill", &self.skill[..])] {
            for (i, n) in list.iter().enumerate().filter(|x| *x.1 > 0) {
                s += &format!("{name}.{i}={n}\n");
            }
        }
        s
    }

    /// Write if something changed: to a temporary file, then rename.
    pub fn save(&mut self) {
        let Some(path) = self.path.as_ref().filter(|_| self.dirty) else { return };
        let tmp = path.with_extension("tmp");
        let write = || -> std::io::Result<()> {
            if let Some(d) = path.parent() {
                std::fs::create_dir_all(d)?;
            }
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(self.text().as_bytes())?;
            f.sync_all()?;
            std::fs::rename(&tmp, path)
        };
        match write() {
            Ok(()) => self.dirty = false,
            Err(e) => eprintln!("could not save the household: {e}"),
        }
    }

    /// The clock was set back: treat marks from the future as today's.
    pub fn sync(&mut self, now: i64) {
        for t in [&mut self.built, &mut self.watered] {
            if *t > now + 60 {
                *t = now;
                self.dirty = true;
            }
        }
    }

    pub fn apply(&mut self, e: Event, now: i64) {
        match e {
            Event::Built if self.can_build(now) => {
                self.sessions += 1;
                self.built = now;
            }
            Event::Planted if self.planted.is_none() => {
                self.planted = Some(now);
                self.grown = 0;
                self.watered = now;
            }
            Event::Watered if self.planted.is_some() => {
                self.grown = self.age(now);
                self.watered = now;
            }
            Event::Found(i) if i < self.found.len() => {
                let dry = &mut self.dry[finds::spot(i) as usize];
                *dry = if self.found[i] == 0 { 0 } else { dry.saturating_add(1) };
                self.found[i] = self.found[i].saturating_add(1);
            }
            Event::Best(i, n) if self.best.get(i).is_some_and(|b| n > *b) => self.best[i] = n,
            Event::Born => self.born = Some(now),
            Event::Lesson(i) if i < self.skill.len() => self.skill[i] = self.skill[i].saturating_add(1),
            _ => return,
        }
        self.dirty = true;
    }

    fn can_build(&self, now: i64) -> bool {
        self.sessions < SESSIONS && (self.sessions == 0 || now - self.built >= BUILD_GAP)
    }

    fn dry(&self, now: i64) -> i64 {
        now.saturating_sub(self.watered).max(0)
    }

    /// Without water the flower stops growing but does not die.
    fn age(&self, now: i64) -> i64 {
        self.grown + self.dry(now).min(WILTING)
    }

    fn look(&self, now: i64) -> Option<FlowerLook> {
        let p = self.planted?;
        let (age, dry) = (self.age(now), self.dry(now));
        Some(FlowerLook {
            stage: STAGES.iter().filter(|s| age >= **s).count() as u8,
            droop: (dry >= WILTING) as u8 + (dry >= DRY) as u8,
            kind: (p % 4) as u8,
        })
    }

    pub fn count(&self, i: usize) -> u32 {
        self.found[i]
    }

    /// A pet from before eggs: the birthday is worked out from the days together and the flower.
    pub fn recall_birth(&mut self, days: f64, now: i64) {
        if self.born.is_none() {
            let met = now - days as i64 * 24 * HOUR;
            self.born = Some(self.planted.map_or(met, |p| p.min(met)));
            self.dirty = true;
        }
    }

    /// Whole days since it hatched; `None` while it is still in the egg.
    pub fn age_days(&self, now: i64) -> Option<i64> {
        self.born.map(|b| (now - b).max(0) / (24 * HOUR))
    }

    pub fn distinct(&self) -> usize {
        self.found.iter().filter(|n| **n > 0).count()
    }

    pub fn bag(&self) -> finds::Bag {
        let known = self.found.iter().enumerate().filter(|x| *x.1 > 0).fold(0, |b, (i, _)| b | 1 << i);
        finds::Bag { known, dry: self.dry }
    }

    fn decor(&self) -> [Option<usize>; 3] {
        let mut ids: Vec<usize> = (0..self.found.len()).filter(|&i| self.found[i] > 0).collect();
        ids.sort_by_key(|&i| std::cmp::Reverse(finds::rarity(i)));
        [0, 1, 2].map(|k| ids.get(k).copied())
    }

    pub fn nest(&self, w: &World, scale: f64, now: i64) -> Nest {
        let house = house_spot(w, scale);
        let done = house.is_some() && self.sessions >= SESSIONS;
        let n = self.distinct();
        // Furniture must not slide under the Dock.
        let room = house.map(|h| {
            let s = w.nearest_screen(h.x, h.y - 1.0);
            let edge = match w.dock {
                Some(d) if s.contains(d.rect.x0 + 1.0, d.rect.y0) => if h.left { d.rect.x0 } else { d.rect.x1 },
                _ => (s.x0 + s.x1) / 2.0,
            };
            (h.x - edge).abs() / scale - HOUSE_W / 2.0
        });
        let porch = (0..3).take_while(|&i| done && n >= PORCH[i].1 && room.is_some_and(|r| r >= PORCH_W[i])).count() as u8;
        Nest {
            porch,
            has_snail: done && n >= PORCH[3].1,
            snail: None,
            house,
            stage: self.sessions.div_ceil(2) as u8,
            build: self.can_build(now),
            flower: match w.dock {
                Some(d) => Some(d.rect).filter(|r| r.w() > 60.0 * scale).map(|r| (r.x0 + 14.0 * scale, r.y0)),
                None => house.map(|h| (h.at(-POT, scale), h.y)).filter(|p| w.screens[0].contains(p.0, p.1 - 1.0)),
            },
            look: self.look(now),
            water: self.planted.is_some() && self.dry(now) >= THIRSTY,
            decor: self.decor(),
            crest: if done { CREST.iter().filter(|c| n >= c.1).count() as u8 } else { 0 },
            bag: self.bag(),
            best: self.best,
            skill: self.skill,
        }
    }
}

/// The age in words, with the time of life.
pub fn age_words(days: i64) -> String {
    let some = |n: i64, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    let (years, months) = (days / 365, days % 365 / 30);
    let age = match days {
        0 => return "Hatched today, a newborn".into(),
        1..60 => some(days, "day"),
        60..365 => some((days / 30).min(11), "month"),
        _ if months == 0 => some(years, "year"),
        _ => format!("{} {}", some(years, "year"), some(months.min(11), "month")),
    };
    let stage = match days {
        ..3 => "a newborn",
        3..14 => "a toddler",
        14..45 => "a child",
        45..120 => "a teenager",
        120..1000 => "a grown-up",
        _ => "a wise old pet",
    };
    format!("{age} old, {stage}")
}

/// A corner of the main screen next to the Dock: the right one if it fits, otherwise the left.
fn house_spot(w: &World, scale: f64) -> Option<House> {
    let mut s = *w.screens.first()?;
    (s.x0, s.x1) = w.span(s, s.y1);
    let need = HOUSE_W * scale;
    let (l, r) = match w.dock {
        Some(d) if s.contains(d.rect.x0 + 1.0, d.rect.y0) => (d.rect.x0 - s.x0, s.x1 - d.rect.x1),
        _ => (s.w() / 2.0, s.w() / 2.0),
    };
    let half = need / 2.0;
    if r >= need {
        Some(House { x: s.x1 - half, y: s.y1, left: false })
    } else if l >= need {
        Some(House { x: s.x0 + half, y: s.y1, left: true })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_grows_and_reads_well() {
        let day = 24 * HOUR;
        let mut h = Home::parse("");
        assert_eq!(h.age_days(100 * day), None);
        h.apply(Event::Born, 100 * day);
        assert_eq!((h.age_days(100 * day + 5), h.age_days(103 * day), h.age_days(0)), (Some(0), Some(3), Some(0)));
        assert_eq!(Home::parse(&h.text()).age_days(103 * day), Some(3));
        // Nothing changes a birthday that is known.
        h.recall_birth(50.0, 200 * day);
        assert_eq!(h.age_days(103 * day), Some(3));
        // Older pets: whichever trace is older.
        for (text, days, age) in [("", 4.0, 4), ("planted=8640000", 4.0, 10), ("planted=9417600", 4.0, 4)] {
            let mut h = Home::parse(text);
            h.recall_birth(days, 110 * day);
            assert_eq!(h.age_days(110 * day), Some(age), "{text}");
        }
        for (d, s) in [(0, "Hatched today, a newborn"), (1, "1 day old, a newborn"), (13, "13 days old, a toddler"), (75, "2 months old, a teenager"), (364, "11 months old, a grown-up"), (365, "1 year old, a grown-up"), (800, "2 years 2 months old, a grown-up")] {
            assert_eq!(age_words(d), s);
        }
    }
    use crate::world::{Dock, Rect};

    const T0: i64 = 1_790_000_000;

    fn world(x: f64, wide: f64) -> World {
        let mut w = World {
            screens: vec![Rect::new(0.0, 0.0, 1440.0, 900.0)],
            dock: Some(Dock { rect: Rect::new(x, 830.0, wide, 70.0), tile: 48.0, magnify: 0.0 }),
            ..Default::default()
        };
        w.rebuild();
        w
    }

    #[test]
    fn house_takes_the_side_with_room() {
        let spot = |x, wide| Home::parse("").nest(&world(x, wide), 3.0, T0).house;
        assert!(!spot(200.0, 1040.0).unwrap().left);
        assert!(spot(300.0, 1100.0).unwrap().left);
        assert!(spot(50.0, 1340.0).is_none());
        let mut w = world(200.0, 1000.0);
        w.dock = None;
        let n = Home::parse("").nest(&w, 3.0, T0);
        // Without the Dock the pot moves to the floor, away from the house.
        let (h, f) = (n.house.unwrap(), n.flower.unwrap());
        assert!(f.1 == h.y && h.x - f.0 > 200.0);
        assert!(Home::parse("").nest(&World::default(), 3.0, T0).house.is_none());
    }

    #[test]
    fn flower_follows_dock() {
        let h = Home::parse("");
        let at = |x| h.nest(&world(x, 900.0), 3.0, T0).flower.unwrap();
        assert_eq!(at(300.0).0 - at(200.0).0, 100.0);
        assert_eq!(at(300.0).1, 830.0);
    }

    #[test]
    fn house_needs_sessions_and_real_time() {
        let mut h = Home::parse("");
        let w = world(200.0, 1000.0);
        h.apply(Event::Built, T0);
        h.apply(Event::Built, T0 + 5);
        assert_eq!(h.sessions, 1, "two shifts in a row do not count");
        let mut last = 1;
        for i in 1..40 {
            h.apply(Event::Built, T0 + i * BUILD_GAP);
            let n = h.nest(&w, 3.0, T0 + i * BUILD_GAP);
            assert!(n.stage >= last && n.stage <= last + 1);
            last = n.stage;
        }
        assert_eq!(h.sessions, SESSIONS);
        assert!(h.nest(&w, 3.0, T0).ready() && !h.can_build(i64::MAX));
    }

    #[test]
    fn flower_grows_over_days_droops_and_recovers() {
        let mut h = Home::parse("");
        assert_eq!(h.look(T0), None);
        h.apply(Event::Watered, T0);
        assert_eq!(h.look(T0), None, "nothing to water yet");
        h.apply(Event::Planted, T0);
        assert_eq!(h.look(T0).unwrap().stage, 0);
        let mut now = T0;
        for _ in 0..8 {
            now += 10 * HOUR;
            assert!(h.nest(&World::default(), 3.0, now).water);
            h.apply(Event::Watered, now);
        }
        assert_eq!(h.look(now).unwrap(), FlowerLook { stage: 3, droop: 0, kind: (T0 % 4) as u8 });
        // A month without water: drooping, growth stopped, but all can be mended.
        now += 720 * HOUR;
        let l = h.look(now).unwrap();
        assert_eq!((l.stage, l.droop), (4, 2));
        h.apply(Event::Watered, now);
        let l = h.look(now).unwrap();
        assert_eq!((l.stage, l.droop), (4, 0));
        h.apply(Event::Watered, now + 20 * HOUR);
        assert_eq!(h.look(now + 20 * HOUR).unwrap().stage, 5);
    }

    #[test]
    fn clock_jumps_are_harmless() {
        let mut h = Home::parse("");
        h.apply(Event::Planted, T0);
        h.apply(Event::Built, T0);
        // The distant future and back.
        let far = T0 + 90_000 * HOUR;
        h.apply(Event::Watered, far);
        h.apply(Event::Built, far);
        assert!(h.look(far).unwrap().stage <= 2);
        h.sync(T0);
        assert_eq!((h.watered, h.built), (T0, T0));
        assert!(h.can_build(T0 + BUILD_GAP));
        assert_eq!(h.look(T0 - 500).unwrap().droop, 0);
        h.look(i64::MAX);
        h.look(i64::MIN);
    }

    #[test]
    fn garbage_is_ignored() {
        let h = Home::parse("sessions=99\nbuilt=-5\ngarbage\n=\nplanted=abc\nfind.fish=3\nfind.nope=4\nfind.crab=-1\ngrown=9999999999999999999999");
        assert_eq!((h.sessions, h.built, h.planted, h.grown), (SESSIONS, 0, None, 0));
        assert_eq!((h.count(0), h.distinct()), (3, 1));
        let h = Home::parse(&format!("planted={0}\nwatered={0}\ngrown={0}", i64::MAX));
        assert_eq!(h.look(T0).unwrap().droop, 0);
    }

    #[test]
    fn decor_prefers_rare() {
        let mut h = Home::parse("");
        assert_eq!(h.nest(&World::default(), 3.0, T0).decor, [None; 3]);
        for i in [0, 1, 2, finds::ALL.len() - 1] {
            h.apply(Event::Found(i), T0);
        }
        assert_eq!(h.nest(&World::default(), 3.0, T0).decor, [Some(finds::ALL.len() - 1), Some(2), Some(0)]);
        h.apply(Event::Found(999), T0);
        assert_eq!(h.distinct(), 4);
    }

    #[test]
    fn file_round_trip_only_when_changed() {
        let dir = std::env::temp_dir().join(format!("my-little-pet-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("sub/home.txt");
        let mut h = Home::load(path.clone());
        h.save();
        assert!(!path.exists(), "an empty household is not written");
        for e in [Event::Planted, Event::Built, Event::Found(5), Event::Found(2), Event::Found(2)] {
            h.apply(e, T0);
        }
        h.save();
        assert_eq!(Home::load(path.clone()).text(), h.text());
        assert_eq!(Home::load(path.clone()).bag(), h.bag());
        assert!(h.bag().dry[0] == 1 && h.bag().has(5) && !h.bag().has(1));
        assert!(!path.with_extension("tmp").exists());
        std::fs::remove_file(&path).unwrap();
        h.save();
        assert!(!path.exists(), "nothing is written without changes");
        // Broken bytes do not stop the rest from being read.
        std::fs::write(&path, b"\xff\xfe=1\nfind.fish=2\nses").unwrap();
        assert_eq!(Home::load(path.clone()).count(0), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn furniture_needs_finds_a_house_and_room() {
        let porch = |sessions: u32, n: usize, dock_w: f64| {
            let mut h = Home::parse(&format!("sessions={sessions}"));
            (0..n).for_each(|i| h.apply(Event::Found(i), T0));
            let nest = h.nest(&world(20.0, dock_w), 3.0, T0);
            (nest.porch, nest.has_snail)
        };
        assert_eq!(porch(5, 20, 800.0), (0, false));
        assert_eq!(porch(SESSIONS, 1, 800.0), (0, false));
        assert_eq!(porch(SESSIONS, 5, 800.0), (2, false));
        assert_eq!(porch(SESSIONS, 20, 800.0), (3, true));
        let tight = porch(SESSIONS, 20, 1222.0);
        assert_eq!(tight, (1, true), "only the lantern fits next to the Dock");
    }
}
