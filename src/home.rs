//! Долгие следы питомца: домик, цветок и коллекция. Время приходит параметром (секунды Unix).

use crate::finds;
use crate::world::World;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

const HOUR: i64 = 3600;
/// Сколько раз надо постучать молотком до новоселья.
pub const SESSIONS: u32 = 11;
pub const HOUSE_DONE: u8 = 6;
const BUILD_GAP: i64 = 40 * 60;
/// Возраст, с которого начинается каждая стадия цветка.
const STAGES: [i64; 5] = [12 * HOUR, 30 * HOUR, 54 * HOUR, 84 * HOUR, 120 * HOUR];
const THIRSTY: i64 = 8 * HOUR;
const WILTING: i64 = 24 * HOUR;
const DRY: i64 = 48 * HOUR;

/// Размеры домика в логических пикселях; u отсчитывается от его середины.
pub const HOUSE_W: f64 = 46.0;
pub const DOOR: f64 = -6.0;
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

/// Гирлянда висит весь декабрь и до 8 января.
pub fn festive(month: u32, day: u32) -> bool {
    month == 12 || month == 1 && day <= 8
}

/// Что появляется у готового домика и сколько разных находок для этого нужно.
pub const PORCH: [(&str, usize); 4] = [("фонарь", 2), ("скамейка", 5), ("почтовый ящик", 8), ("улитка", 10)];
/// Ширина фонаря, скамейки и ящика вместе с уже стоящими.
const PORCH_W: [f64; 3] = [10.0, 34.0, 46.0];

/// Что питомец успел сделать.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Built,
    Planted,
    Watered,
    Found(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FlowerLook {
    /// 0 — семечко в горшке, 5 — пышный цветок.
    pub stage: u8,
    /// 0 — бодрый, 2 — совсем поник.
    pub droop: u8,
    pub kind: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct House {
    pub x: f64,
    pub y: f64,
    /// Стоит в левом углу: рисуется зеркально.
    pub left: bool,
}

impl House {
    /// Точка домика на экране с учётом отражения.
    pub fn at(&self, u: f64, scale: f64) -> f64 {
        self.x + if self.left { -u } else { u } * scale
    }
}

/// Снимок хозяйства для питомца и отрисовки.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Nest {
    /// Место под домик; `None` — негде.
    pub house: Option<House>,
    pub stage: u8,
    pub build: bool,
    /// Место горшка на верхней кромке Dock.
    pub flower: Option<(f64, f64)>,
    /// `None` — ещё не посажен.
    pub look: Option<FlowerLook>,
    pub water: bool,
    /// Сколько мебели стоит у домика.
    pub porch: u8,
    /// Улитка заслужена.
    pub has_snail: bool,
    /// Где она сейчас.
    pub snail: Option<f64>,
    /// Самые редкие находки у домика.
    pub decor: [Option<usize>; 3],
}

impl Nest {
    pub fn ready(&self) -> bool {
        self.house.is_some() && self.stage >= HOUSE_DONE
    }
}

pub struct Home {
    path: Option<PathBuf>,
    dirty: bool,
    sessions: u32,
    built: i64,
    planted: Option<i64>,
    /// Возраст цветка на момент последнего полива.
    grown: i64,
    watered: i64,
    found: Vec<u32>,
}

impl Home {
    pub fn load(path: PathBuf) -> Home {
        match std::fs::read(&path) {
            Ok(b) => Home { path: Some(path), ..Home::parse(&String::from_utf8_lossy(&b)) },
            Err(e) if e.kind() == ErrorKind::NotFound => Home { path: Some(path), ..Home::parse("") },
            Err(e) => {
                // Файл есть, но не читается: не затираем его пустым.
                eprintln!("не удалось прочитать хозяйство: {e}");
                Home::parse("")
            }
        }
    }

    pub fn parse(text: &str) -> Home {
        let mut h = Home {
            path: None,
            dirty: false,
            sessions: 0,
            built: 0,
            planted: None,
            grown: 0,
            watered: 0,
            found: vec![0; finds::ALL.len()],
        };
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let Some(n) = v.trim().parse::<i64>().ok().filter(|n| *n >= 0) else { continue };
            match k.trim() {
                "sessions" => h.sessions = n.min(SESSIONS as i64) as u32,
                "built" => h.built = n,
                "planted" => h.planted = Some(n),
                "grown" => h.grown = n.min(1000 * HOUR),
                "watered" => h.watered = n,
                k => {
                    if let Some(i) = k.strip_prefix("find.").and_then(|k| finds::ALL.iter().position(|x| x.key == k)) {
                        h.found[i] = n.min(999_999) as u32;
                    }
                }
            }
        }
        h
    }

    pub fn text(&self) -> String {
        let mut s = format!("sessions={}\nbuilt={}\n", self.sessions, self.built);
        if let Some(p) = self.planted {
            s += &format!("planted={p}\ngrown={}\nwatered={}\n", self.grown, self.watered);
        }
        for (x, n) in finds::ALL.iter().zip(&self.found).filter(|x| *x.1 > 0) {
            s += &format!("find.{}={n}\n", x.key);
        }
        s
    }

    /// Записать, если что-то изменилось: во временный файл и переименовать.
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
            Err(e) => eprintln!("не удалось сохранить хозяйство: {e}"),
        }
    }

    /// Часы перевели назад: отметки из будущего считаем сегодняшними.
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
            Event::Found(i) if i < self.found.len() => self.found[i] = self.found[i].saturating_add(1),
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

    /// Без воды цветок перестаёт расти, но не погибает.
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

    pub fn distinct(&self) -> usize {
        self.found.iter().filter(|n| **n > 0).count()
    }

    fn decor(&self) -> [Option<usize>; 3] {
        let mut ids: Vec<usize> = (0..self.found.len()).filter(|&i| self.found[i] > 0).collect();
        ids.sort_by_key(|&i| std::cmp::Reverse(finds::ALL[i].rarity));
        [0, 1, 2].map(|k| ids.get(k).copied())
    }

    pub fn nest(&self, w: &World, scale: f64, now: i64) -> Nest {
        let house = house_spot(w, scale);
        let done = house.is_some() && self.sessions >= SESSIONS;
        let n = self.distinct();
        // Мебель не должна заезжать за Dock.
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
            flower: w.dock.filter(|d| d.rect.w() > 60.0 * scale).map(|d| (d.rect.x0 + 14.0 * scale, d.rect.y0)),
            look: self.look(now),
            water: self.planted.is_some() && self.dry(now) >= THIRSTY,
            decor: self.decor(),
        }
    }
}

/// Угол главного экрана рядом с Dock: правый, если влезает, иначе левый.
fn house_spot(w: &World, scale: f64) -> Option<House> {
    let s = *w.screens.first()?;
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
        assert!(n.house.is_some() && n.flower.is_none());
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
        assert_eq!(h.sessions, 1, "две смены подряд не считаются");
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
        assert_eq!(h.look(T0), None, "поливать ещё нечего");
        h.apply(Event::Planted, T0);
        assert_eq!(h.look(T0).unwrap().stage, 0);
        let mut now = T0;
        for _ in 0..8 {
            now += 10 * HOUR;
            assert!(h.nest(&World::default(), 3.0, now).water);
            h.apply(Event::Watered, now);
        }
        assert_eq!(h.look(now).unwrap(), FlowerLook { stage: 3, droop: 0, kind: (T0 % 4) as u8 });
        // Месяц без воды: поник, рост встал, но всё поправимо.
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
        // Далёкое будущее и обратно.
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
        let h = Home::parse("sessions=99\nbuilt=-5\nчушь\n=\nplanted=abc\nfind.fish=3\nfind.nope=4\nfind.crab=-1\ngrown=9999999999999999999999");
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
        assert_eq!(h.nest(&World::default(), 3.0, T0).decor, [Some(finds::ALL.len() - 1), Some(0), Some(1)]);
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
        assert!(!path.exists(), "пустое хозяйство не пишем");
        for e in [Event::Planted, Event::Built, Event::Found(2), Event::Found(2), Event::Found(5)] {
            h.apply(e, T0);
        }
        h.save();
        assert_eq!(Home::load(path.clone()).text(), h.text());
        assert!(!path.with_extension("tmp").exists());
        std::fs::remove_file(&path).unwrap();
        h.save();
        assert!(!path.exists(), "без изменений не пишем");
        // Битые байты не мешают прочитать остальное.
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
        assert_eq!(tight, (1, true), "рядом с Dock помещается только фонарь");
    }
}
