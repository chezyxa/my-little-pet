//! House and flower windows, pictures of the finds.

use super::*;
use crate::art::yard::{self as art, HouseLook, PorchLook};
use crate::finds;
use crate::home::{self, Event, FlowerLook, Home, Season};
use crate::snail::{Snail, SnailLook};

pub struct Yard {
    home: Home,
    house: Overlay,
    flower: Overlay,
    porch: Overlay,
    porch_look: Option<PorchLook>,
    snail_win: Overlay,
    snail_look: Option<SnailLook>,
    snail: Snail,
    clock: Instant,
    house_look: Option<HouseLook>,
    flower_look: Option<FlowerLook>,
    scale: f64,
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// A find's picture; one not found yet is only a grey shape.
pub fn icon(i: usize, known: bool) -> Option<Retained<NSImage>> {
    const N: i32 = 11;
    let a = finds::ALL[i].art;
    let mut c = Canvas::new(N, N, N / 2, N - 1);
    c.sprite(-(a[0].len() as i32) / 2, 0, a);
    if known {
        c.outline();
    } else {
        // Half-transparent grey reads on both light and dark windows.
        c.px.iter_mut().filter(|p| p[3] > 0).for_each(|p| *p = [55, 55, 60, 110]);
    }
    let z = 6;
    let px: Vec<_> = (0..N * z * N * z).map(|k| c.px[(k / (N * z) / z * N + k % (N * z) / z) as usize]).collect();
    let img = Image::new(&px, N * z, N * z)?;
    Some(NSImage::initWithCGImage_size(NSImage::alloc(), unsafe { img.0.as_ref() }, NSSize::new(33.0, 33.0)))
}

impl Yard {
    pub fn new(mtm: MainThreadMarker, scale: f64) -> Yard {
        let overlay = |canvas| {
            let o = Overlay::new(mtm, Who::Pet, canvas);
            // Above the Dock but behind the pet. These windows never catch the mouse.
            o.win.setLevel(21);
            o
        };
        let mut y = Yard {
            home: Home::load(config::dir().join("home.txt")),
            house: overlay(art::house_canvas()),
            flower: overlay(art::flower_canvas()),
            porch: overlay(art::porch_canvas()),
            porch_look: None,
            snail_win: overlay(art::snail_canvas()),
            snail_look: None,
            snail: Snail::new(unix_now() as u64),
            clock: Instant::now(),
            house_look: None,
            flower_look: None,
            scale,
        };
        // The snail crawls in front of the house.
        y.snail_win.win.setLevel(22);
        y.resize(scale);
        y
    }

    /// How many times this find has turned up.
    pub fn count(&self, i: usize) -> u32 {
        self.home.count(i)
    }

    /// How old the pet is; one from before eggs gets its birthday worked out.
    pub fn age(&self) -> Option<i64> {
        self.home.age_days(unix_now())
    }

    pub fn recall_birth(&mut self, days: f64) {
        self.home.recall_birth(days, unix_now());
        self.home.save();
    }

    /// Write down what is not on the disk yet.
    pub fn save(&mut self) {
        self.home.save();
    }

    /// Start with an empty yard; the old file has been moved away.
    pub fn move_out(&mut self) {
        self.hide();
        self.home = Home::load(config::dir().join("home.txt"));
        (self.house_look, self.flower_look, self.porch_look, self.snail_look) = (None, None, None, None);
        self.snail = Snail::new(unix_now() as u64);
    }

    /// How many different finds there are.
    pub fn distinct(&self) -> usize {
        self.home.distinct()
    }

    pub fn resize(&mut self, scale: f64) {
        self.scale = scale;
        self.house.resize(scale);
        self.flower.resize(scale);
        self.porch.resize(scale);
        self.snail_win.resize(scale);
    }

    /// Once a second: where things stand and what needs doing.
    pub fn settle(&mut self, w: &mut World, scale: f64) {
        let now = unix_now();
        self.home.sync(now);
        w.nest = self.home.nest(w, scale, now);
        w.nest.snail = w.nest.has_snail.then_some(self.snail.x).filter(|_| self.snail_look.is_some_and(|l| !l.tucked));
    }

    pub fn apply(&mut self, e: Event, w: &mut World, scale: f64) {
        self.home.apply(e, unix_now());
        self.home.save();
        self.settle(w, scale);
    }

    pub fn hide(&mut self) {
        self.house.show(false);
        self.flower.show(false);
        self.porch.show(false);
        self.snail_win.show(false);
    }

    pub fn render(&mut self, pet: &Pet, w: &mut World, poll: &Poller) {
        let dt = self.clock.elapsed().as_secs_f64().min(1.0);
        self.clock = Instant::now();
        let season = Season::of(w.month);
        let n = &w.nest;
        let free = |x: f64, y: f64| !poll.fullscreen_at(x, y);
        let spot = n.house.filter(|h| n.stage > 0 && free(h.x, h.y));
        if let Some(h) = spot {
            let look = HouseLook { stage: n.stage, left: h.left, lit: art::inside(pet), decor: n.decor, crest: n.crest, season, lights: home::festive(w.month, w.day).then_some(unix_now() % 2 == 0) };
            if self.house_look.replace(look) != Some(look) {
                art::house(&mut self.house.canvas, look);
                self.house.present();
            }
            self.house.place(h.x - art::HOUSE.0 as f64 * self.scale / 2.0, poll.primary_h - h.y);
        }
        self.house.show(spot.is_some());

        let porch = spot.filter(|_| n.porch > 0);
        if let Some(h) = porch {
            let look = PorchLook { n: n.porch, left: h.left, night: w.hour >= 19 || w.hour < 7, snow: season == Season::Winter };
            if self.porch_look.replace(look) != Some(look) {
                art::porch(&mut self.porch.canvas, look);
                self.porch.present();
            }
            let mid = h.at(-(home::HOUSE_W + art::PORCH.0 as f64) / 2.0, self.scale);
            self.porch.place(mid - art::PORCH.0 as f64 * self.scale / 2.0, poll.primary_h - h.y);
        }
        self.porch.show(porch.is_some());

        let snail = spot.filter(|_| n.has_snail).and_then(|_| self.snail.step(w, pet, self.scale, dt)).filter(|s| free(s.0, s.1));
        if let Some((x, y, look)) = snail {
            if self.snail_look.replace(look) != Some(look) {
                art::snail(&mut self.snail_win.canvas, look);
                self.snail_win.present();
            }
            self.snail_win.place(x - art::SNAIL.0 as f64 * self.scale / 2.0, poll.primary_h - y);
        }
        self.snail_win.show(snail.is_some());

        let pot = n.flower.zip(n.look).filter(|((x, y), _)| free(*x, *y));
        if let Some(((x, y), look)) = pot {
            if self.flower_look.replace(look) != Some(look) {
                art::flower(&mut self.flower.canvas, look);
                self.flower.present();
            }
            let y = y - w.dock_lift(x);
            self.flower.place(x - art::FLOWER.0 as f64 * self.scale / 2.0, poll.primary_h - y);
        }
        self.flower.show(pot.is_some());
    }
}
