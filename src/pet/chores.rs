//! Household: building, flower, sleeping in the house, and finds.

use super::*;
use crate::finds::{self, Rarity, Spot};
use crate::home::{CHIMNEY, DOOR, Event};

#[derive(Default)]
pub struct Chore {
    /// The find on the hook or in the paws.
    pub catch: usize,
    errand: Option<Errand>,
    /// The collection as of the last frame, for the odds.
    pub(super) bag: finds::Bag,
    /// Where the pet would fish at this hour, and the lucky place of the day.
    pub(super) pond: Option<Spot>,
    pub(super) lucky: Option<Spot>,
    /// When each place was last picked clean.
    picked: [Option<f64>; finds::SPOTS],
    /// Until when to avoid chores after a failure.
    pub(super) rest: f64,
}

/// A chore whose place takes several legs to reach.
#[derive(Clone, Copy)]
struct Errand {
    act: Act,
    until: f64,
    steps: u32,
}

impl Pet {
    /// The support and point where the chore is done.
    fn workplace(&self, act: Act, w: &World) -> Option<(Support, f64)> {
        let (on, x) = match act {
            Act::Build => (Support::Floor, w.nest.house?.at(-34.0, self.scale)),
            Act::Home => (Support::Floor, w.nest.house?.at(DOOR, self.scale)),
            _ => {
                // On the floor the pot stands past the yard, and the pet comes from the far side.
                let far = if w.nest.house.is_some_and(|h| h.left) { 21.0 } else { -21.0 };
                let x = w.nest.flower?.0;
                if w.dock.is_some() { (Support::Dock, x + 21.0 * self.scale) } else { (Support::Floor, x + far * self.scale) }
            }
        };
        // Too tight: stand at the very edge of the segment.
        let near = if matches!(act, Act::Build | Act::Home) { w.nest.house?.x } else { w.nest.flower?.0 };
        let s = w.segs.iter().find(|s| s.on == on && near >= s.x0 && near <= s.x1 && s.x1 - s.x0 > 30.0)?;
        Some((on, x.clamp(s.x0 + 10.0, s.x1 - 10.0)))
    }

    pub(super) fn start_errand(&mut self, act: Act, w: &World) -> bool {
        self.chore.errand = Some(Errand { act, until: self.clock + 100.0, steps: 0 });
        self.run_errand(w)
    }

    /// The next leg towards the chore; `false` means there is nowhere to go.
    pub(super) fn run_errand(&mut self, w: &World) -> bool {
        let Some(mut e) = self.chore.errand.take() else { return false };
        e.steps += 1;
        if e.steps <= 10 && self.clock <= e.until && self.step_errand(e, w) {
            return true;
        }
        self.chore.errand = None;
        self.chore.rest = self.clock + 240.0;
        false
    }

    fn step_errand(&mut self, e: Errand, w: &World) -> bool {
        let (Some(here), Some((on, x))) = (self.seg(w), self.workplace(e.act, w)) else { return false };
        let Some(there) = w.segs.iter().copied().find(|s| s.on == on && x >= s.x0 && x <= s.x1) else { return false };
        if w.nearest_screen(self.x, self.y - 1.0) != w.nearest_screen(x, there.y - 1.0) {
            return false;
        }
        if here.on == on && x >= here.x0 && x <= here.x1 {
            let d = match e.act {
                Act::Build => 9.0,
                Act::Home => self.rng.range(35.0, 70.0),
                Act::Plant => 4.5,
                _ => 5.0,
            };
            self.go(x, (x - self.x).abs() > 400.0, Next::Do(e.act, d));
            return true;
        }
        if let Support::Window(_) = here.on {
            let edge = if x < self.x { here.x0 + 12.0 } else { here.x1 - 12.0 };
            self.go(self.inner_edge(w).unwrap_or(edge), false, Next::HopOff);
        } else {
            // The way from floor to floor leads over the Dock.
            let via = if here.on == Support::Floor { w.segs.iter().copied().find(|s| s.on == Support::Dock) } else { Some(there) };
            let Some(via) = via.filter(|s| s.x1 - s.x0 > 50.0 && (s.y - here.y).abs() < 200.0) else { return false };
            let from = if via.x0 > here.x1 - 1.0 { here.x1 - 24.0 } else { here.x0 + 24.0 };
            let to = from.clamp(via.x0 + 25.0, via.x1 - 25.0);
            if (from - to).abs() > 200.0 {
                return false;
            }
            self.go(from, (from - self.x).abs() > 400.0, Next::JumpTo(to, via.y));
        }
        self.chore.errand = Some(e);
        true
    }

    /// Go to sleep in the house if it is finished.
    pub(super) fn go_home(&mut self, w: &World) -> bool {
        w.nest.ready() && self.clock >= self.chore.rest && self.rng.chance(0.75) && self.start_errand(Act::Home, w)
    }

    /// Sometimes remembers to build, plant or water.
    pub(super) fn chores(&mut self, w: &World) -> bool {
        let n = &w.nest;
        let act = if n.flower.is_some() && n.look.is_none() {
            Act::Plant
        } else if n.flower.is_some() && n.water {
            Act::Water
        } else if n.house.is_some() && n.build {
            Act::Build
        } else {
            return false;
        };
        self.clock >= self.chore.rest && self.rng.chance(0.15) && self.start_errand(act, w)
    }

    /// Turn towards what it is working on.
    pub(super) fn face_chore(&mut self, act: Act, w: &World) {
        let to = match act {
            Act::Build => w.nest.house.map(|h| h.x),
            Act::Plant | Act::Water => w.nest.flower.map(|f| f.0),
            _ => None,
        };
        if let Some(x) = to {
            self.facing = if x < self.x { -1.0 } else { 1.0 };
        }
    }

    /// Is the house in place? The Dock may have grown and pushed it out.
    pub(super) fn at_house(&self, w: &World) -> bool {
        self.workplace(self.act, w).is_some_and(|(_, x)| (x - self.x).abs() < 6.0)
    }

    pub(super) fn finish_chore(&mut self) {
        let e = match self.act {
            Act::Build => Event::Built,
            Act::Plant => Event::Planted,
            _ => Event::Watered,
        };
        self.effects.push(e);
        if e == Event::Watered {
            // Something always turns up under the flower.
            self.chore.catch = self.roll(Spot::Garden);
            return self.show_find();
        }
        self.puff(Kind::Star, 6, 70.0);
        self.set(Act::Hop, 1.2);
    }

    /// Before each frame: what is already collected and where luck is today.
    pub(super) fn look_around(&mut self, w: &World) {
        self.chore.bag = w.nest.bag;
        self.chore.pond = Some(if (6..20).contains(&w.hour) { Spot::Pond } else { Spot::NightPond });
        self.chore.lucky = Some(Spot::lucky(w.month, w.day));
    }

    fn roll(&mut self, at: Spot) -> usize {
        finds::roll(&mut self.rng, at, &self.chore.bag, self.chore.lucky == Some(at))
    }

    /// Whatever has taken the bait.
    pub(super) fn bite(&mut self) {
        self.chore.catch = self.roll(self.chore.pond.unwrap_or(Spot::Pond));
    }

    /// A find was obtained: record it and show off. The rarer it is, the bigger the fuss.
    pub(super) fn show_find(&mut self) {
        let i = self.chore.catch;
        let (rarity, new) = (finds::rarity(i), !self.chore.bag.has(i));
        self.effects.push(Event::Found(i));
        self.puff(Kind::Star, 6 + 4 * rarity as usize, 70.0 + 15.0 * rarity as usize as f64);
        if new {
            for c in 0..6 {
                self.puff(Kind::Confetti(c), 2, 130.0);
            }
        }
        self.set(Act::Show, if new || rarity >= Rarity::Epic { 4.0 } else { 2.6 });
    }

    /// Something may turn up at the end of a scene; then the place rests for a while.
    pub(super) fn forage(&mut self, at: Spot) -> bool {
        let rested = self.chore.picked[at as usize].is_none_or(|t| self.clock - t > if at == Spot::Games { 240.0 } else { 600.0 });
        // Games take the user's own effort, so they pay better.
        let chance = if self.chore.lucky == Some(at) { 0.6 } else { 0.35 } + if at == Spot::Games { 0.25 } else { 0.0 };
        if !rested || !self.rng.chance(chance) {
            return false;
        }
        self.chore.picked[at as usize] = Some(self.clock);
        self.chore.catch = self.roll(at);
        self.show_find();
        true
    }

    pub(super) fn chore_particles(&mut self, w: &World, r: f64) -> f64 {
        match self.act {
            Act::Home => {
                if let Some(h) = w.nest.house.filter(|_| self.t > 1.0) {
                    let (x, y) = (h.at(CHIMNEY.0, self.scale), h.y - CHIMNEY.1 * self.scale);
                    self.spawn(Kind::Zzz, x, y, if h.left { 6.0 } else { -6.0 }, -16.0, 2.6);
                }
                1.4
            }
            Act::Build => {
                self.at(Kind::Dust, 18.0, 3.0, 20.0 + r * 20.0, -30.0, 0.5);
                0.5
            }
            Act::Water if self.t > 0.7 && self.t < 4.3 => {
                self.at(Kind::Sweat, 22.0 + r, 9.0, 4.0, 45.0, 0.35);
                0.14
            }
            Act::Show => {
                self.at(Kind::Star, r * 9.0, 26.0 + r * 4.0, r * 14.0, -8.0, 0.7);
                0.3
            }
            _ => 0.2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::Home;
    use crate::world::{Dock, Rect, Win};

    const T0: i64 = 1_790_000_000;

    fn desktop() -> World {
        let mut w = World {
            screens: vec![Rect::new(0.0, 0.0, 1728.0, 1117.0)],
            windows: vec![Win { id: 2, pid: 1, rect: Rect::new(200.0, 300.0, 800.0, 700.0) }],
            dock: Some(Dock { rect: Rect::new(300.0, 1047.0, 1100.0, 70.0), tile: 48.0, magnify: 17.0 }),
            hour: 12,
            ..Default::default()
        };
        w.rebuild();
        w
    }

    fn idle_at(x: f64, y: f64, on: Support) -> Pet {
        let mut p = Pet::new(x, y, 3.0, 11);
        p.auto_costume = false;
        p.support = Some(on);
        p.set(Act::Idle, 0.1);
        p
    }

    /// Wherever it starts, it reaches the house and the flower.
    #[test]
    fn reaches_work_from_anywhere() {
        let mut w = desktop();
        w.nest = Home::parse("sessions=11").nest(&w, 3.0, T0);
        for (x, y, on) in [
            (600.0, 300.0, Support::Window(2)),
            (700.0, 1047.0, Support::Dock),
            (100.0, 1117.0, Support::Floor),
            (1500.0, 1117.0, Support::Floor),
        ] {
            for act in [Act::Home, Act::Build, Act::Water, Act::Plant] {
                let mut p = idle_at(x, y, on);
                assert!(p.start_errand(act, &w), "{act:?} from {on:?}");
                let ok = (0..60 * 90).any(|_| {
                    p.update(&w, 1.0 / 60.0);
                    p.act == act
                });
                assert!(ok, "{act:?} from {on:?}: stuck in {:?} x={}", p.act, p.x);
                let to = if matches!(act, Act::Home | Act::Build) { w.nest.house.unwrap().x } else { w.nest.flower.unwrap().0 };
                assert!((p.x - to).abs() < 110.0);
                assert!(act == Act::Home || (to - p.x) * p.facing > 0.0, "{act:?} with its back to the work");
            }
        }
    }

    #[test]
    fn waters_the_flower_on_the_floor() {
        use crate::world::Edge;
        for (edge, depth) in [(Edge::Left, 74.0), (Edge::Right, 74.0), (Edge::Bottom, 0.0)] {
            let mut w = desktop();
            w.put_dock(w.screens[0], edge, depth, 1010.0, 33.0, (48.0, 0.0));
            w.rebuild();
            w.nest = Home::parse("sessions=11").nest(&w, 3.0, T0);
            let (h, f) = (w.nest.house.unwrap(), w.nest.flower.unwrap());
            assert!(h.x + 69.0 <= w.span(w.screens[0], 1117.0).1 + 0.1, "the house does not hide the Dock");
            for (x, y, on) in [(600.0, 300.0, Support::Window(2)), (150.0, 1117.0, Support::Floor), (1550.0, 1117.0, Support::Floor)] {
                let mut p = idle_at(x, y, on);
                assert!(p.start_errand(Act::Water, &w));
                assert!((0..60 * 90).any(|_| {
                    p.update(&w, 1.0 / 60.0);
                    p.act == Act::Water
                }), "{edge:?} from {on:?}");
                assert!(p.support == Some(Support::Floor) && (f.0 - p.x) * p.facing > 0.0 && (f.0 - p.x).abs() < 70.0);
            }
        }
    }

    #[test]
    fn gives_up_when_there_is_nowhere_to_go() {
        let mut w = desktop();
        w.dock = None;
        w.rebuild();
        let mut p = idle_at(600.0, 1117.0, Support::Floor);
        assert!(!p.start_errand(Act::Water, &w));
        assert!(p.chore.errand.is_none() && !p.chores(&w));
        assert!(!p.go_home(&w));
    }

    #[test]
    fn sleeps_inside_and_leaves_when_house_vanishes() {
        let mut w = desktop();
        w.nest = Home::parse("sessions=11").nest(&w, 3.0, T0);
        let h = w.nest.house.unwrap();
        let mut p = idle_at(h.at(DOOR, 3.0), h.y, Support::Floor);
        p.energy = 0.05;
        p.set(Act::Home, 40.0);
        for _ in 0..60 * 10 {
            p.update(&w, 1.0 / 60.0);
        }
        assert_eq!(p.act, Act::Home);
        assert!(p.energy > 0.15 && p.particles.iter().any(|q| q.kind == Kind::Zzz));
        w.nest.house = None;
        p.update(&w, 1.0 / 60.0);
        assert_eq!(p.act, Act::Idle);
    }

    /// Whatever hung on the line is what goes into the collection.
    #[test]
    fn catch_on_the_line_is_the_one_collected() {
        let w = desktop();
        let mut kinds = std::collections::HashSet::new();
        let mut p = idle_at(306.0, 1047.0, Support::Dock);
        for _ in 0..60 {
            p.set(Act::Fish, 13.0);
            let hook = p.chore.catch;
            kinds.insert(hook);
            while p.act == Act::Fish {
                p.update(&w, 1.0 / 60.0);
            }
            assert_eq!((p.act, p.chore.catch), (Act::Show, hook));
            let got: Vec<_> = p.effects.drain(..).collect();
            assert_eq!(got, [Event::Found(hook)]);
        }
        assert!(kinds.len() >= 4 && kinds.iter().all(|i| finds::spot(*i) == Spot::Pond), "{kinds:?}");
        // After dark other things bite.
        let mut w = w;
        w.hour = 22;
        p.update(&w, 1.0 / 60.0);
        p.set(Act::Fish, 13.0);
        assert_eq!(finds::spot(p.chore.catch), Spot::NightPond);
    }

    /// A working day over each kind of app: every place pays, and none floods.
    #[test]
    fn every_place_pays_its_way() {
        use crate::places::Place;
        for place in Place::ALL {
            let mut n = 0;
            for seed in 1..=3 {
                let mut w = desktop();
                (w.front_place, w.month, w.day) = (Some(place), 6, 1);
                let mut p = Pet::new(800.0, 200.0, 3.0, seed * 7919);
                for _ in 0..30 * 3600 * 2 {
                    p.update(&w, 1.0 / 30.0);
                    n += p.effects.drain(..).filter(|e| matches!(e, Event::Found(i) if finds::spot(*i) == Spot::of_place(place))).count();
                }
            }
            println!("{place:?}: {:.1} finds an hour", n as f64 / 6.0);
            assert!((6..90).contains(&n), "{place:?} {n}");
        }
    }

    #[test]
    fn a_place_rests_after_a_find() {
        let mut p = idle_at(700.0, 1047.0, Support::Dock);
        let got = (0..200).filter(|_| p.forage(Spot::Arcade)).count();
        assert_eq!(got, 1);
        p.clock += 601.0;
        assert!((0..200).any(|_| p.forage(Spot::Arcade)));
        assert!((0..200).any(|_| p.forage(Spot::Mine)), "other places do not mind");
    }

    /// A few weeks of life: the house is finished, the flower has grown, the collection fills up.
    #[test]
    fn weeks_of_life_leave_traces() {
        let mut w = desktop();
        let mut home = Home::parse("");
        let mut p = Pet::new(800.0, 200.0, 3.0, 4242);
        let mut slept = false;
        for i in 0..30 * 60 * 90 {
            // One second of play is five minutes outside.
            let now = T0 + i / 30 * 300;
            if i % 30 == 0 {
                w.hour = (i / 30 / 12 % 24) as u32;
                w.nest = home.nest(&w, 3.0, now);
            }
            p.update(&w, 1.0 / 30.0);
            slept |= p.act == Act::Home;
            for e in p.effects.drain(..) {
                home.apply(e, now);
            }
        }
        assert!(w.nest.ready(), "house: {}", w.nest.stage);
        assert!(slept && w.nest.look.unwrap().stage >= 4, "{:?}", w.nest.look);
        assert!(home.distinct() >= 3);
    }
}
