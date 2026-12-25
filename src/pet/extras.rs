//! Quiet mode, liveliness, tea and reactions to Mac events.

use super::*;
use crate::home::Season;

/// How lively the pet is.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Pep {
    Lazy,
    #[default]
    Normal,
    Lively,
}

impl Pep {
    pub const ALL: [Pep; 3] = [Pep::Lazy, Pep::Normal, Pep::Lively];

    pub fn label(self) -> &'static str {
        ["Lazy", "Normal", "Restless"][self as usize]
    }
    pub fn key(self) -> &'static str {
        ["lazy", "normal", "lively"][self as usize]
    }
    /// How many times more often it jumps and roams.
    pub(super) fn roam(self) -> f64 {
        [0.35, 1.0, 1.8][self as usize]
    }
    /// How many times more often it sits, stands and naps.
    pub(super) fn cosy(self) -> f64 {
        [2.2, 1.0, 0.5][self as usize]
    }
    /// How many times longer the breaks are.
    pub(super) fn rest(self) -> f64 {
        [3.0, 1.0, 0.5][self as usize]
    }
}

/// A reason to react.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nudge {
    Stretch,
    Phones,
    Parcel,
    Grumble,
    Clean,
}

impl Pet {
    /// Turn quiet mode on or off.
    pub fn hush(&mut self, on: bool) {
        if on && !self.quiet && self.act.grounded() && !matches!(self.act, Act::Home | Act::Sleep | Act::Serve) {
            self.set(Act::Idle, 0.5);
        }
        self.quiet = on;
    }

    /// Quiet: sleep in the house, or without one in place, but not on someone's window.
    pub(super) fn settle_down(&mut self, seg: Seg, w: &World) {
        if w.nest.ready() && self.clock >= self.chore.rest && self.start_errand(Act::Home, w) {
            return;
        }
        if let Support::Window(_) = seg.on {
            let (l, r) = (seg.x0 + 12.0, (seg.x1 - 12.0).max(seg.x0 + 12.0));
            let x = if self.x - l < r - self.x { l } else { r };
            return self.go(self.inner_edge(w).unwrap_or(x), false, Next::HopOff);
        }
        self.set(Act::Sleep, 60.0);
    }

    /// React if not busy. `false` means not now.
    pub fn nudge(&mut self, n: Nudge, w: &World) -> bool {
        if self.quiet || !matches!(self.act, Act::Idle | Act::Sit | Act::Walk) {
            return false;
        }
        let Some(seg) = self.seg(w) else { return false };
        match n {
            Nudge::Stretch => self.set(Act::Stretch, 6.0),
            Nudge::Phones => {
                self.phones = self.clock + 30.0;
                self.set(Act::Dance, 9.0);
            }
            Nudge::Parcel => {
                let pad = 14.0 * self.scale;
                let (l, r) = (seg.x0 + pad, (seg.x1 - pad).max(seg.x0 + pad));
                let d = if self.x - l > r - self.x { -160.0 } else { 160.0 };
                self.go((self.x + d).clamp(l, r), false, Next::Do(Act::Unbox, 3.6));
                self.cargo = true;
            }
            Nudge::Grumble => self.set(Act::Grumble, 3.2),
            Nudge::Clean => {
                self.puff(Kind::Star, 7, 80.0);
                self.set(Act::Hop, 1.6);
            }
        }
        true
    }

    /// Play a little scene that suits the moment.
    pub fn play_bit(&mut self, w: &World) {
        let mut rng = Rng::new((self.rng.f() * 1e15) as u64 + 1);
        match bits::pick(self, w, &self.recent, &mut rng) {
            Some(b) => self.show_bit(b, w),
            None => self.set(Act::Idle, 1.0),
        }
    }

    pub fn show_bit(&mut self, b: Bit, w: &World) {
        let Some(seg) = self.seg(w) else { return };
        if self.recent.len() >= bits::MEMORY {
            self.recent.remove(0);
        }
        self.recent.push(b);
        // Props stand in front, so face the roomier side; a moonwalk goes the other way.
        let roomy = if seg.x1 - self.x > self.x - seg.x0 { 1.0 } else { -1.0 };
        self.facing = if b.drift(0.5) < 0.0 { -roomy } else { roomy };
        self.set(Act::Bit(b), b.secs());
    }

    /// Put the kettle on.
    pub fn brew(&mut self) {
        if self.support.is_some() {
            self.set(Act::Brew, 8.0);
        }
    }

    /// Fly to the cursor with the finished tea.
    pub fn bring_tea(&mut self, x: f64, y: f64) {
        self.call_to(x, y);
        self.tea = true;
    }

    /// Still carrying or holding the tea.
    pub fn serving(&self) -> bool {
        self.tea || self.act == Act::Serve
    }

    /// Walk up to the snail and pat it.
    pub(super) fn visit_snail(&mut self, seg: Seg, w: &World) -> bool {
        let Some(x) = w.nest.snail.filter(|x| seg.on == Support::Floor && *x > seg.x0 && *x < seg.x1) else { return false };
        let side = if self.x < x { -1.0 } else { 1.0 };
        let to = x + side * 17.0 * self.scale;
        if to < seg.x0 + 8.0 || to > seg.x1 - 8.0 {
            return false;
        }
        self.go(to, false, Next::Do(Act::Pat, 4.0));
        true
    }

    pub(super) fn extra_particles(&mut self, r: f64) -> f64 {
        match self.act {
            Act::Brew if self.t > 2.5 => {
                self.at(Kind::Steam, 21.0, 13.0, 4.0 + r * 3.0, -16.0, 1.2);
                0.25
            }
            Act::Serve => {
                self.at(Kind::Steam, 13.0, 16.0, r * 3.0, -14.0, 1.1);
                0.35
            }
            Act::Unbox if self.t > 1.6 && self.t < 2.6 => {
                let c = self.rng.range(0.0, 6.0) as u8;
                self.at(Kind::Confetti(c), 14.0, 9.0, r * 80.0, -170.0, 1.2);
                0.07
            }
            Act::Grumble => {
                self.at(Kind::Scribble, r * 3.0 - 1.0, 21.0, r * 5.0, -9.0, 0.8);
                0.6
            }
            Act::Pat => {
                self.at(Kind::Heart, 17.0, 9.0, r * 8.0, -20.0, 1.2);
                0.8
            }
            _ => 0.2,
        }
    }

    /// What drifts through the air in each season.
    pub(super) fn season_particle(&mut self, w: &World, r: f64) -> f64 {
        let kind = match Season::of(w.month) {
            Season::Winter => Kind::Snow,
            Season::Spring => Kind::Petal,
            Season::Summer => return 5.0,
            Season::Autumn => Kind::Leaf((self.clock as u8) % 3),
        };
        self.at(kind, r * 24.0, 36.0, r * 5.0, 26.0, 3.4);
        self.rng.range(1.5, 5.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::Home;
    use crate::world::{Dock, Rect, Win};

    fn desktop(house: bool) -> World {
        let mut w = World {
            screens: vec![Rect::new(0.0, 0.0, 1728.0, 1117.0)],
            windows: vec![Win { id: 7, pid: 1, rect: Rect::new(300.0, 500.0, 800.0, 400.0) }],
            dock: Some(Dock { rect: Rect::new(500.0, 1047.0, 700.0, 70.0), tile: 48.0, magnify: 0.0 }),
            hour: 12,
            month: 6,
            cursor: (5.0, 5.0),
            ..Default::default()
        };
        w.rebuild();
        if house {
            w.nest = Home::parse("sessions=11").nest(&w, 3.0, 0);
            w.nest.flower = None;
        }
        w
    }

    fn run(p: &mut Pet, w: &World, secs: f64) {
        for _ in 0..(secs * 60.0) as usize {
            p.update(w, 1.0 / 60.0);
        }
    }

    #[test]
    fn quiet_pet_settles_and_stays_put_until_released() {
        for (seed, house) in [(1, true), (2, false), (3, true), (4, false), (5, true)] {
            let w = desktop(house);
            let mut p = Pet::new(700.0, 100.0, 3.0, seed);
            run(&mut p, &w, 20.0);
            p.hush(true);
            run(&mut p, &w, 120.0);
            let at = (p.x, p.y);
            for _ in 0..600 {
                run(&mut p, &w, 1.0);
                assert!(matches!(p.act, Act::Home | Act::Sleep), "{seed} {:?}", p.act);
                assert!(!matches!(p.support, Some(Support::Window(_))));
            }
            assert_eq!(at, (p.x, p.y));
            p.hush(false);
            run(&mut p, &w, 120.0);
            assert_ne!(at, (p.x, p.y), "{seed}");
        }
    }

    #[test]
    fn tea_is_served_even_in_quiet_and_poke_thanks() {
        let w = desktop(true);
        let mut p = Pet::new(700.0, 100.0, 3.0, 9);
        run(&mut p, &w, 10.0);
        p.hush(true);
        p.bring_tea(800.0, 300.0);
        run(&mut p, &w, 15.0);
        assert_eq!(p.act, Act::Serve);
        p.poke();
        assert!(p.act == Act::Love && !p.serving());
        // Without attention the tea is not held forever either.
        p.bring_tea(800.0, 300.0);
        run(&mut p, &w, 120.0);
        assert!(!p.serving());
    }

    #[test]
    fn reactions_wait_for_a_free_moment() {
        let w = desktop(false);
        let mut p = Pet::new(700.0, 100.0, 3.0, 9);
        assert!(!p.nudge(Nudge::Stretch, &w), "still flying on the umbrella");
        for (n, want) in [
            (Nudge::Stretch, Act::Stretch),
            (Nudge::Phones, Act::Dance),
            (Nudge::Parcel, Act::Unbox),
            (Nudge::Grumble, Act::Grumble),
            (Nudge::Clean, Act::Hop),
        ] {
            p.call_to(700.0, 1000.0);
            while !p.nudge(n, &w) {
                run(&mut p, &w, 0.05);
            }
            let mut seen = p.act == want;
            for _ in 0..300 {
                run(&mut p, &w, 0.05);
                seen |= p.act == want;
            }
            assert!(seen && !p.cargo, "{n:?}");
        }
        p.quiet = true;
        p.act = Act::Idle;
        assert!(!p.nudge(Nudge::Stretch, &w));
    }

    #[test]
    fn pep_changes_how_much_the_pet_moves() {
        let path = |pep| {
            let w = desktop(false);
            let mut sum = 0.0;
            for seed in 1..=4 {
                let mut p = Pet::new(700.0, 100.0, 3.0, seed);
                p.pep = pep;
                for _ in 0..(900 * 30) {
                    let (x, y) = (p.x, p.y);
                    p.update(&w, 1.0 / 30.0);
                    sum += (p.x - x).hypot(p.y - y);
                }
            }
            sum
        };
        let [a, b, c] = Pep::ALL.map(path);
        println!("distance: {a:.0} {b:.0} {c:.0}");
        assert!(a * 1.3 < b && b * 1.1 < c);
    }

    #[test]
    fn pats_the_snail() {
        let mut w = desktop(true);
        w.nest.snail = Some(1500.0);
        let mut p = Pet::new(1300.0, 1000.0, 3.0, 9);
        run(&mut p, &w, 3.0);
        let seg = p.seg(&w).unwrap();
        assert!(p.visit_snail(seg, &w));
        run(&mut p, &w, 6.0);
        assert!(p.act == Act::Pat && p.facing > 0.0 && p.x < 1500.0, "{:?} {}", p.act, p.x);
    }

    #[test]
    fn little_scenes_are_frequent_varied_and_do_not_repeat() {
        let mut seen = std::collections::HashSet::new();
        for (month, hour) in [(1, 9), (4, 13), (7, 16), (10, 23)] {
            let w = World { month, hour, day: 5, ..desktop(false) };
            let mut p = Pet::new(700.0, 100.0, 3.0, month as u64);
            let (mut last, mut order) = (Act::Idle, vec![]);
            for _ in 0..(1500 * 30) {
                p.update(&w, 1.0 / 30.0);
                if let Act::Bit(b) = p.act {
                    if last != p.act {
                        order.push(b);
                    }
                }
                last = p.act;
            }
            assert!(order.len() > 15, "{month}: {}", order.len());
            for (i, b) in order.iter().enumerate() {
                assert!(!order[i.saturating_sub(bits::MEMORY - 1)..i].contains(b), "{b:?} repeats");
            }
            seen.extend(order);
        }
        assert!(seen.len() > 35, "{}", seen.len());
    }

    #[test]
    fn moving_scenes_stay_on_the_platform() {
        let w = desktop(false);
        for b in [Bit::Sled, Bit::Moonwalk, Bit::Vacuum] {
            for x in [320.0, 700.0, 1080.0] {
                let mut p = Pet::new(x, 400.0, 3.0, 2);
                run(&mut p, &w, 6.0);
                let Some(seg) = p.seg(&w) else { panic!("no support") };
                let from = p.x;
                p.show_bit(b, &w);
                let mut far: f64 = 0.0;
                for _ in 0..(b.secs() * 60.0) as i32 - 5 {
                    p.update(&w, 1.0 / 60.0);
                    assert!(p.act == Act::Bit(b) && p.x >= seg.x0 && p.x <= seg.x1, "{b:?} {}", p.x);
                    far = far.max((p.x - from).abs());
                }
                assert!(far > 15.0, "{b:?} from {x}: {far}");
            }
        }
    }
}
