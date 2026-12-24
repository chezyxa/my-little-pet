//! Character: a few traits that slowly grow out of the user's habits.
//! Only the traits and the current day's totals are stored; there is no activity log.

use crate::canvas::Canvas;
use crate::pet::{Act, Pet, Trick};
use crate::world::World;
use std::path::{Path, PathBuf};

/// In this many days a trait covers about two thirds of the way to the habit.
const DAYS: f64 = 14.0;
/// The longest pause that still counts as lived time, in seconds.
const MAX_STEP: f64 = 5.0;
const SAVE_EVERY: f64 = 300.0;
/// Trust never falls below this: a grudge can always be mended.
const WARIEST: f64 = -0.7;
/// How many trait lines fit in the menu.
pub const LINES: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Traits {
    /// -1 early bird, 1 night owl.
    pub owl: f64,
    pub coder: f64,
    /// Below zero: wary of the cursor.
    pub trust: f64,
    pub playful: f64,
    pub musical: f64,
    /// -1 homebody, 1 restless.
    pub roam: f64,
}

impl Traits {
    /// Urge to nap: an owl sleeps by day, an early bird goes to bed early.
    pub fn nap(&self, hour: u32, energy: f64) -> f64 {
        let (owl, lark) = (self.owl.max(0.0), (-self.owl).max(0.0));
        let tired = (0.5 - energy).max(0.0) * 4.0;
        match hour {
            23 | 0..=4 => 3.0 * (1.0 - 0.95 * owl) + 2.0 * lark,
            5..=6 => 3.0 * (1.0 - 0.9 * lark),
            7..=16 => tired + 3.0 * owl,
            21..=22 => tired + 3.0 * lark,
            _ => tired,
        }
    }

    /// Bounciness by time of day: calmer at night, but not for an owl.
    pub fn vigor(&self, w: &World) -> f64 {
        let owl = self.owl.max(0.0);
        if w.night() {
            0.5 + 0.5 * owl
        } else if (7..17).contains(&w.hour) {
            1.0 - 0.4 * owl
        } else {
            1.0
        }
    }

    fn sleepy(&self, hour: u32) -> bool {
        (self.owl > 0.5 && (7..14).contains(&hour)) || (self.owl < -0.5 && (hour >= 21 || hour < 4))
    }

    /// Urge to move around.
    pub fn roaming(&self) -> f64 {
        1.0 + 0.7 * self.roam
    }

    /// Urge for calm activities.
    pub fn cosy(&self) -> f64 {
        1.0 - 0.7 * self.roam
    }

    pub fn chasing(&self) -> f64 {
        if self.trust < 0.0 { (1.0 + 1.6 * self.trust).max(0.0) } else { 1.0 + 1.5 * self.trust + 0.5 * self.playful }
    }

    pub fn trick(&self, k: Trick) -> f64 {
        match k {
            Trick::Laptop => 1.0 + 5.0 * self.coder,
            Trick::Coffee => (1.0 + self.coder) * self.cosy(),
            Trick::Book => (1.0 + self.coder) * self.cosy(),
            Trick::Dance | Trick::Guitar => 1.0 + 3.0 * self.musical,
            Trick::Flip | Trick::Juggle | Trick::Bubbles => 1.0 + 2.0 * self.playful,
            Trick::Skate => (1.0 + 1.5 * self.playful) * self.roaming(),
            Trick::Broom | Trick::Fish => self.cosy(),
            _ => 1.0,
        }
    }

    /// Pause length multiplier.
    pub fn linger(&self) -> f64 {
        (1.0 - 0.5 * self.roam - 0.2 * self.playful).clamp(0.4, 1.6)
    }

    /// Walking speed multiplier.
    pub fn speed(&self) -> f64 {
        1.0 + 0.12 * self.roam + 0.06 * self.playful
    }

    fn words(&self) -> Vec<String> {
        let stage = |v: f64| match v {
            v if v < 0.12 => None,
            v if v < 0.35 => Some("just emerging"),
            v if v < 0.6 => Some("taking shape"),
            v if v < 0.8 => Some("almost settled"),
            _ => Some("settled"),
        };
        let mut out = vec![];
        for (v, plus, minus) in [
            (self.owl, "Night owl", "Early bird"),
            (self.coder, "Programmer", ""),
            (self.trust, "Trusts your hands", ""),
            (self.playful, "Playful", ""),
            (self.musical, "Music lover", ""),
            (self.roam, "Restless", "Homebody"),
        ] {
            let name = if v < 0.0 { minus } else { plus };
            if let (Some(s), false) = (stage(v.abs()), name.is_empty()) {
                out.push(format!("{name} — {s}"));
            }
        }
        if self.trust < -0.12 {
            out.push("Wary of the cursor: try petting it".into());
        }
        if out.is_empty() {
            out.push("Still getting to know you".into());
        }
        out
    }
}

/// Totals for the current day, in hours and counts. Reset once the day is accounted for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Today {
    run: f64,
    active: f64,
    night: f64,
    morning: f64,
    typing: f64,
    music: f64,
    moves: f64,
    plays: f64,
    /// How much trust was gained and lost today.
    kind: f64,
    harm: f64,
}

/// An impulse in response to cursor movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whim {
    /// Run off and hide its eyes.
    Hide,
    /// Run up.
    Greet,
}

#[derive(Clone, Default)]
pub struct Character {
    pub traits: Traits,
    today: Today,
    /// Date of the last observation: month * 100 + day.
    date: f64,
    days: f64,
    /// Lived hours that have not yet made a new day together.
    fresh: f64,
    /// Hides its eyes for this many more seconds.
    pub cower: f64,
    /// It was just thrown hard.
    pub thrown: bool,
    path: Option<PathBuf>,
    saved: String,
    saved_at: f64,
    seen_at: Option<f64>,
    wins: Vec<(u32, f64, f64)>,
    moving: bool,
    own_move: bool,
    cursor: Option<(f64, f64)>,
    still: f64,
    cool: f64,
}

impl Character {
    pub fn load(path: PathBuf) -> Self {
        let mut c = Character::default();
        match std::fs::read(&path) {
            Ok(b) => c.parse(&String::from_utf8_lossy(&b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                // The file exists but cannot be read: do not overwrite it.
                eprintln!("could not read the character: {e}");
                return c;
            }
        }
        c.path = Some(path);
        c
    }

    /// All stored numbers and their allowed ranges.
    fn fields(&mut self) -> [(&'static str, &mut f64, f64, f64); 19] {
        let (t, d) = (&mut self.traits, &mut self.today);
        [
            ("owl", &mut t.owl, -1.0, 1.0),
            ("coder", &mut t.coder, 0.0, 1.0),
            ("trust", &mut t.trust, WARIEST, 1.0),
            ("playful", &mut t.playful, 0.0, 1.0),
            ("musical", &mut t.musical, 0.0, 1.0),
            ("roam", &mut t.roam, -1.0, 1.0),
            ("days", &mut self.days, 0.0, 1e5),
            ("fresh", &mut self.fresh, 0.0, 48.0),
            ("date", &mut self.date, 0.0, 1231.0),
            ("today_run", &mut d.run, 0.0, 48.0),
            ("today_active", &mut d.active, 0.0, 48.0),
            ("today_night", &mut d.night, 0.0, 48.0),
            ("today_morning", &mut d.morning, 0.0, 48.0),
            ("today_typing", &mut d.typing, 0.0, 48.0),
            ("today_music", &mut d.music, 0.0, 48.0),
            ("today_moves", &mut d.moves, 0.0, 1e4),
            ("today_plays", &mut d.plays, 0.0, 1e4),
            ("today_kind", &mut d.kind, 0.0, 1.0),
            ("today_harm", &mut d.harm, 0.0, 1.0),
        ]
    }

    fn parse(&mut self, text: &str) {
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let Some(v) = v.trim().parse::<f64>().ok().filter(|v| v.is_finite()) else { continue };
            for (key, slot, lo, hi) in self.fields() {
                if key == k.trim() {
                    *slot = v.clamp(lo, hi);
                }
            }
        }
    }

    fn text(&self) -> String {
        self.clone().fields().iter().map(|(k, v, ..)| format!("{k}={v:.5}\n")).collect()
    }

    pub fn save(&mut self) {
        let Some(path) = self.path.clone() else { return };
        let text = self.text();
        if text == self.saved {
            return;
        }
        match write_atomic(&path, &text) {
            Ok(()) => self.saved = text,
            Err(e) => eprintln!("could not save the character: {e}"),
        }
    }

    pub fn reset(&mut self) {
        *self = Character { path: self.path.take(), saved_at: self.saved_at, ..Default::default() };
        self.save();
    }

    /// Once a second. `now` is monotonic seconds; `own_move` means the pet itself is moving the window.
    pub fn observe(&mut self, now: f64, w: &World, own_move: bool) {
        let gap = now - self.seen_at.replace(now).unwrap_or(now);
        let dt = gap.clamp(0.0, MAX_STEP);
        let date = (w.month * 100 + w.day) as f64;
        if date != self.date {
            self.date = date;
            self.new_day();
        }
        let h = dt / 3600.0;
        let active = w.idle < 60.0;
        self.fresh += h;
        let d = &mut self.today;
        d.run += h;
        if active {
            d.active += h;
            match w.hour {
                23 | 0..=3 => d.night += h,
                5..=7 => d.morning += h,
                _ => {}
            }
            if w.typing {
                d.typing += h;
            }
        }
        if w.music && w.idle < 600.0 {
            d.music += h;
        }
        // A grudge also fades by itself, just slower than with petting.
        if self.traits.trust < 0.0 {
            self.traits.trust = (self.traits.trust + 0.02 * h).min(0.0);
        }
        self.watch_windows(w, own_move);
        if now - self.saved_at >= SAVE_EVERY {
            self.saved_at = now;
            self.save();
        }
    }

    /// One window drag is one event.
    fn watch_windows(&mut self, w: &World, own_move: bool) {
        let shifted = self.wins.iter().any(|&(id, x, y)| {
            w.window(id).is_some_and(|n| (n.rect.x0 - x).abs() + (n.rect.y0 - y).abs() > 8.0)
        });
        let by_user = shifted && !own_move && !self.own_move && w.idle < 5.0;
        if by_user && !self.moving {
            self.today.moves += 1.0;
        }
        self.moving = by_user;
        self.own_move = own_move;
        self.wins.clear();
        self.wins.extend(w.windows.iter().map(|n| (n.id, n.rect.x0, n.rect.y0)));
    }

    /// A finished day shifts the traits; an almost empty one keeps accumulating.
    fn new_day(&mut self) {
        let d = self.today;
        if self.fresh >= 1.0 / 6.0 {
            self.fresh = 0.0;
            self.days += 1.0;
        }
        let k = 1.0 - (-1.0 / DAYS).exp();
        let t = &mut self.traits;
        if d.active >= 1.0 / 3.0 {
            let pull = |v: &mut f64, to: f64| *v += (to.clamp(-1.0, 1.0) - *v) * k;
            pull(&mut t.owl, (d.night - d.morning) / (d.night + d.morning).max(1.0));
            pull(&mut t.coder, d.typing / 0.75);
            pull(&mut t.musical, d.music / 0.5);
            pull(&mut t.playful, d.plays / 5.0);
            pull(&mut t.roam, (d.moves / d.active - 6.0) / 6.0);
            if t.trust > 0.0 {
                t.trust *= 0.98;
            }
        } else if d.run >= 1.0 {
            // The Mac is on but the owner is away: habits slowly fade.
            for v in [&mut t.owl, &mut t.coder, &mut t.musical, &mut t.playful, &mut t.roam] {
                *v *= 1.0 - k / 3.0;
            }
        } else {
            return;
        }
        self.today = Today::default();
    }

    // ---- events ----

    /// An app was launched.
    pub fn app_opened(&mut self) {
        self.today.moves += 1.0;
    }

    /// A ball, or a trick on request.
    pub fn played(&mut self) {
        self.today.plays += 1.0;
        self.kindness(0.4);
    }

    pub fn stroked(&mut self) {
        self.cower = 0.0;
        self.kindness(1.0);
    }

    fn kindness(&mut self, k: f64) {
        let t = &mut self.traits.trust;
        if *t < 0.0 {
            // Petting heals a grudge quickly and without a daily limit.
            *t = (*t + 0.12 * k).min(0.02);
        } else {
            let gain = (0.02 * k * (1.0 - *t)).min((0.08 - self.today.kind).max(0.0));
            self.today.kind += gain;
            *t += gain;
        }
    }

    /// Thrown painfully, or poked until dizzy.
    pub fn hurt(&mut self) {
        let loss = 0.06f64.min((0.24 - self.today.harm).max(0.0));
        self.today.harm += loss;
        self.traits.trust = (self.traits.trust - loss).max(WARIEST);
    }

    /// Every frame: `x`, `y` is the pet's centre, `free` means it is idle, `r` is random in 0..1.
    pub fn whim(&mut self, (x, y): (f64, f64), w: &World, free: bool, r: f64, dt: f64) -> Option<Whim> {
        self.cower = (self.cower - dt).max(0.0);
        self.cool = (self.cool - dt).max(0.0);
        let (cx, cy) = w.cursor;
        let (px, py) = self.cursor.replace(w.cursor)?;
        if dt < 1e-4 {
            return None;
        }
        let d = (cx - x).hypot(cy - y);
        let toward = ((px - x).hypot(py - y) - d) / dt;
        self.still = if (cx - px).hypot(cy - py) / dt < 30.0 { self.still + dt } else { 0.0 };
        if !free || self.cool > 0.0 {
            return None;
        }
        let trust = self.traits.trust;
        if trust < -0.12 && d < 280.0 && toward > 600.0 {
            self.cool = 3.0;
            return (r < -trust * 1.6).then_some(Whim::Hide);
        }
        let level = (cy - y).abs() < 200.0 && (120.0..600.0).contains(&d);
        if trust > 0.3 && level && self.still > 0.7 && w.idle < 4.0 {
            self.cool = 30.0 + 90.0 * r;
            return (r < trust).then_some(Whim::Greet);
        }
        None
    }

    // ---- words for the menu ----

    pub fn lines(&self) -> Vec<String> {
        self.traits.words()
    }

    pub fn together(&self) -> String {
        let n = self.days as u64 + 1;
        let word = if n == 1 { "day" } else { "days" };
        format!("Together for {n} {word}")
    }
}

fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)
}

// ---- looks ----

/// A sleepy look at the wrong time of day.
pub fn sleepy(p: &Pet, w: &World) -> bool {
    p.character.traits.sleepy(w.hour)
}

pub fn cowering(p: &Pet) -> bool {
    p.act == Act::Idle && p.character.cower > 0.0
}

/// Small details over the body; `v` is the bottom row of the eyes, `lx` is the gaze shift.
pub fn draw(c: &mut Canvas, p: &Pet, v: i32, lx: i32) {
    let t = &p.character.traits;
    if cowering(p) {
        // Paws over the eyes.
        for u in [-7, 2] {
            c.sprite(u, v - 1, &[".OOO.", "OqqqO", "OqqqO", "OqOqO", "OOOOO"]);
        }
        return;
    }
    if p.act == Act::Sleep {
        return;
    }
    if t.trust > 0.6 {
        c.rect(-8, v - 1, 2, 1, 'm');
        c.rect(6, v - 1, 2, 1, 'm');
    }
    let plain = p.auto_costume && p.accessory == crate::pet::Accessory::None;
    if plain && t.coder >= 0.8 && p.costume != crate::pet::Costume::Pirate {
        // Tiny programmer glasses: the lenses are light, so the eye stays visible.
        for u in [-7 + lx, 1 + lx] {
            c.sprite(u, v - 1, &[".SSSS.", "Sw..wS", "Sw..wS", "Sw..wS", "Sw..wS", ".SSSS."]);
        }
        c.rect(-1 + lx, v + 2, 2, 1, 'S');
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Rng;
    use crate::world::{Dock, Rect, Support, Win};
    use std::collections::BTreeMap;

    fn desktop() -> World {
        let mut w = World {
            screens: vec![Rect::new(0.0, 0.0, 1728.0, 1117.0)],
            windows: vec![
                Win { id: 1, pid: 1, rect: Rect::new(900.0, 500.0, 500.0, 400.0) },
                Win { id: 2, pid: 1, rect: Rect::new(200.0, 300.0, 800.0, 700.0) },
            ],
            dock: Some(Dock { rect: Rect::new(300.0, 1047.0, 1100.0, 70.0), tile: 48.0, magnify: 0.0 }),
            hour: 12,
            month: 6,
            day: 1,
            ..Default::default()
        };
        w.rebuild();
        w
    }

    /// A person: which hours they spend at the Mac and what they do.
    struct User {
        hours: &'static [u32],
        typing: f64,
        music: f64,
        moves_per_hour: f64,
        plays: u32,
        strokes: u32,
        throws: u32,
    }

    const OWL: User =
        User { hours: &[14, 15, 20, 21, 22, 23, 0, 1], typing: 0.25, music: 0.0, moves_per_hour: 1.0, plays: 0, strokes: 6, throws: 0 };
    const LARK: User =
        User { hours: &[5, 6, 7, 9, 10, 11], typing: 0.01, music: 0.2, moves_per_hour: 14.0, plays: 6, strokes: 0, throws: 3 };

    fn live(c: &mut Character, u: &User, days: std::ops::Range<u32>, rng: &mut Rng) {
        let mut w = desktop();
        for day in days {
            (w.month, w.day) = (1 + day / 28, 1 + day % 28);
            for sec in (0..86400).step_by(5) {
                w.hour = sec / 3600;
                let on = u.hours.contains(&w.hour);
                w.idle = if on { 1.0 } else { 3600.0 };
                w.typing = on && rng.chance(u.typing);
                w.music = on && rng.chance(u.music);
                if on && rng.chance(u.moves_per_hour * 5.0 / 3600.0) {
                    w.windows[0].rect.x0 += if w.windows[0].rect.x0 > 1000.0 { -200.0 } else { 100.0 };
                }
                c.observe((day * 86400 + sec) as f64, &w, false);
            }
            (0..u.plays).for_each(|_| c.played());
            (0..u.strokes).for_each(|_| c.stroked());
            (0..u.throws).for_each(|_| c.hurt());
        }
    }

    /// Share of time spent in each action over a few hours of life at the given hour of day.
    fn acts(t: Traits, hour: u32, seeds: std::ops::Range<u64>) -> BTreeMap<String, f64> {
        let mut out = BTreeMap::new();
        let n = (seeds.end - seeds.start) as f64 * 3600.0 * 15.0;
        for seed in seeds {
            let mut w = desktop();
            w.hour = hour;
            let mut p = Pet::new(800.0, 200.0, 3.0, seed * 7919 + 3);
            p.auto_costume = false;
            p.character.traits = t;
            for i in 0..3600 * 15 {
                // Someone is there but rarely moves the mouse.
                w.idle = (i % 300) as f64 / 15.0;
                w.cursor = if i % 1200 < 600 { (700.0, 900.0) } else { (1300.0, 420.0) };
                p.update(&w, 1.0 / 15.0);
                p.effects.clear();
                *out.entry(format!("{:?}", p.act)).or_insert(0.0) += 1.0 / n;
            }
        }
        out
    }

    fn distance(a: &BTreeMap<String, f64>, b: &BTreeMap<String, f64>) -> f64 {
        let keys: std::collections::BTreeSet<_> = a.keys().chain(b.keys()).collect();
        keys.iter().map(|k| (a.get(*k).unwrap_or(&0.0) - b.get(*k).unwrap_or(&0.0)).abs()).sum::<f64>() / 2.0
    }

    #[test]
    fn two_users_grow_two_different_pets() {
        let mut rng = Rng::new(77);
        let (mut a, mut b) = (Character::default(), Character::default());
        live(&mut a, &OWL, 0..5, &mut rng);
        live(&mut b, &LARK, 0..5, &mut rng);
        // After five days it shows, but it has not settled yet.
        assert!((0.15..0.5).contains(&a.traits.owl), "{:?}", a.traits);
        assert!((-0.5..-0.15).contains(&b.traits.owl), "{:?}", b.traits);
        live(&mut a, &OWL, 5..31, &mut rng);
        live(&mut b, &LARK, 5..31, &mut rng);
        let (s, l) = (a.traits, b.traits);
        println!("{s:?}\n{l:?}\n{:?}\n{:?}", a.lines(), b.lines());
        assert!(s.owl > 0.7 && l.owl < -0.7);
        assert!(s.coder > 0.7 && l.coder < 0.2);
        assert!(s.roam < -0.6 && l.roam > 0.6);
        assert!(l.musical > 0.6 && s.musical < 0.1);
        assert!(l.playful > 0.7 && s.playful < 0.1);
        assert!(s.trust > 0.6 && l.trust < 0.0);
        assert_eq!(a.together(), "Together for 31 days");

        let (day_a, day_b) = (acts(s, 12, 1..7), acts(l, 12, 1..7));
        let (night_a, night_b) = (acts(s, 1, 1..7), acts(l, 1, 1..7));
        let noise = distance(&day_a, &acts(s, 12, 11..17));
        let (day, night) = (distance(&day_a, &day_b), distance(&night_a, &night_b));
        println!("noise {noise:.3} day {day:.3} night {night:.3}\n{day_a:.3?}\n{day_b:.3?}\n{night_a:.3?}\n{night_b:.3?}");
        assert!(day > 0.25 && day > noise * 2.0, "day {day}, noise {noise}");
        assert!(night > 0.25 && night > noise * 2.0, "night {night}, noise {noise}");
        let of = |m: &BTreeMap<String, f64>, k: &str| m.get(k).copied().unwrap_or(0.0);
        assert!(of(&day_a, "Sleep") > of(&day_b, "Sleep"));
        assert!(of(&night_a, "Sleep") < of(&night_b, "Sleep"));
        assert!(of(&day_a, "Laptop") > of(&day_b, "Laptop") * 2.0);
    }

    #[test]
    fn kindness_heals_fast_and_grudge_has_a_floor() {
        let mut c = Character::default();
        for day in 0..40 {
            c.today = Today::default();
            (0..50).for_each(|_| c.hurt());
            assert!(c.traits.trust >= -0.24 * (day + 1) as f64 - 1e-9);
        }
        assert_eq!(c.traits.trust, WARIEST);
        (0..7).for_each(|_| c.stroked());
        assert!(c.traits.trust >= 0.0, "{}", c.traits.trust);
        // Boundless trust cannot be earned in one day.
        (0..500).for_each(|_| c.stroked());
        assert!(c.traits.trust < 0.12);
        // Without petting a grudge passes by itself.
        c.traits.trust = WARIEST;
        let w = desktop();
        (0..40 * 720).for_each(|i| c.observe(i as f64 * 5.0, &w, false));
        assert_eq!(c.traits.trust, 0.0);
    }

    #[test]
    fn clock_jumps_and_time_off_are_not_habits() {
        let mut c = Character::default();
        let mut w = desktop();
        w.hour = 2;
        c.observe(0.0, &w, false);
        c.observe(1e9, &w, false);
        c.observe(5.0, &w, false);
        c.observe(f64::MAX, &w, false);
        assert!(c.today.night * 3600.0 <= 3.0 * MAX_STEP + 1e-9);
        // The date jumps back and forth: nothing changes without lived time.
        for i in 0..1000 {
            w.day = 1 + i % 28;
            c.observe(10.0 + i as f64, &w, false);
        }
        assert!(c.traits.owl.abs() < 0.05 && c.days < 3.0, "{:?} {}", c.traits, c.days);
        // The app was off for a month: the character is the same.
        c.traits.owl = 0.5;
        let mut d = Character::default();
        d.parse(&c.text());
        w.month = 8;
        d.observe(0.0, &w, false);
        assert!((d.traits.owl - 0.5).abs() < 0.01);
    }

    #[test]
    fn empty_days_fade_toward_neutral() {
        let mut c = Character { traits: Traits { owl: 1.0, coder: 1.0, ..Default::default() }, ..Default::default() };
        live(&mut c, &User { hours: &[], ..OWL }, 0..30, &mut Rng::new(1));
        assert!((0.3..0.7).contains(&c.traits.owl) && c.traits.coder < 0.7, "{:?}", c.traits);
    }

    #[test]
    fn window_drag_is_one_event_and_own_surf_is_none() {
        let mut c = Character::default();
        let mut w = desktop();
        let mut now = 0.0;
        let mut step = |c: &mut Character, w: &mut World, dx: f64, own: bool| {
            w.windows[0].rect.x0 += dx;
            now += 1.0;
            c.observe(now, w, own);
        };
        step(&mut c, &mut w, 0.0, false);
        (0..5).for_each(|_| step(&mut c, &mut w, 30.0, false));
        assert_eq!(c.today.moves, 1.0);
        step(&mut c, &mut w, 0.0, false);
        (0..5).for_each(|_| step(&mut c, &mut w, 30.0, true));
        // Putting the window back right after surfing does not count either.
        step(&mut c, &mut w, -30.0, false);
        assert_eq!(c.today.moves, 1.0);
    }

    #[test]
    fn file_survives_garbage_and_reset() {
        let dir = std::env::temp_dir().join(format!("my-little-pet-character-{}", std::process::id()));
        let path = dir.join("character.txt");
        let _ = std::fs::remove_dir_all(&dir);
        let mut c = Character::load(path.clone());
        c.traits.owl = -0.5;
        c.traits.trust = 0.25;
        c.today.typing = 1.5;
        c.days = 12.0;
        c.save();
        assert!(!dir.join("character.tmp").exists());
        let mut d = Character::load(path.clone());
        assert_eq!((d.traits, d.today, d.days), (c.traits, c.today, c.days));

        std::fs::write(&path, b"owl=NaN\ncoder=1e999\ntrust=-50\nroam\n\xff\xfe=1\nplayful= 0.5 \nmusical=oops").unwrap();
        let g = Character::load(path.clone());
        assert_eq!(g.traits, Traits { trust: WARIEST, playful: 0.5, ..Default::default() });

        d.reset();
        let e = Character::load(path.clone());
        assert_eq!((e.traits, e.days), (Traits::default(), 0.0));
        assert_eq!(d.path.as_deref(), Some(path.as_path()));

        // Saves itself every few minutes.
        d.traits.coder = 0.7;
        d.observe(SAVE_EVERY + 1.0, &desktop(), false);
        assert_eq!(Character::load(path).traits.coder, 0.7);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The cursor flies up to a calmly sitting pet.
    fn approach(trust: f64, speed: f64) -> (Pet, f64) {
        let w0 = desktop();
        let mut p = Pet::new(1200.0, 500.0, 3.0, 5);
        p.auto_costume = false;
        p.support = Some(Support::Window(1));
        p.act = Act::Sit;
        p.character.traits.trust = trust;
        let mut w = w0;
        w.cursor = (900.0, 470.0);
        let mut hid = 0.0;
        for _ in 0..90 {
            w.cursor.0 = (w.cursor.0 + speed / 60.0).min(1150.0);
            p.update(&w, 1.0 / 60.0);
            hid = p.character.cower.max(hid);
        }
        (p, hid)
    }

    #[test]
    fn wary_hides_from_fast_cursor_only() {
        let (p, hid) = approach(WARIEST, 1500.0);
        assert!(hid > 0.0 && p.x > 1210.0, "x={}", p.x);
        assert_eq!(approach(WARIEST, 180.0).1, 0.0);
        assert_eq!(approach(0.0, 1500.0).1, 0.0);
        assert_eq!(approach(1.0, 1500.0).1, 0.0);
    }

    #[test]
    fn trusting_runs_to_a_resting_cursor() {
        let mut came = 0;
        for seed in 1..=20 {
            let mut p = Pet::new(950.0, 500.0, 3.0, seed * 31);
            p.auto_costume = false;
            p.support = Some(Support::Window(1));
            p.act = Act::Sit;
            p.dur = 99.0;
            p.character.traits.trust = 0.9;
            let mut w = desktop();
            w.cursor = (1250.0, 480.0);
            for _ in 0..60 * 4 {
                p.update(&w, 1.0 / 60.0);
            }
            came += ((p.x - 1250.0).abs() < 60.0) as i32;
        }
        assert!(came >= 12, "{came}");
    }

    #[test]
    fn hard_throw_costs_trust() {
        let w = desktop();
        let mut p = Pet::new(300.0, 900.0, 3.0, 5);
        p.auto_costume = false;
        p.grab();
        (p.vx, p.vy) = (1400.0, -300.0);
        p.release();
        for _ in 0..240 {
            p.update(&w, 1.0 / 60.0);
        }
        assert!(p.character.traits.trust < 0.0);
        assert!(!p.character.thrown);
    }

    #[test]
    fn words_not_numbers() {
        let c = Character { traits: Traits { owl: 0.7, trust: -0.5, ..Default::default() }, ..Default::default() };
        assert_eq!(c.lines(), ["Night owl — almost settled", "Wary of the cursor: try petting it"]);
        assert_eq!(Character::default().lines().len(), 1);
        let all = Traits { owl: 1.0, coder: 1.0, trust: -0.7, playful: 1.0, musical: 1.0, roam: -1.0 };
        assert_eq!(all.words().len(), LINES);
        for (n, s) in [(1.0, "day"), (2.0, "days"), (5.0, "days"), (11.0, "days"), (21.0, "days"), (112.0, "days")] {
            assert!(Character { days: n - 1.0, ..Default::default() }.together().ends_with(&format!(" {s}")));
        }
    }
}
