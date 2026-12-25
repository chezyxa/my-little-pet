//! The first launch on the screen: windows of the egg and its lamp.

use super::helper::{Board, board};
use super::{App, Overlay, Who, config};
use crate::art::egg as art;
use crate::character::Character;
use crate::egg::Egg;
use crate::pet::Pet;
use crate::world::Rect;
use objc2::MainThreadMarker;

pub struct Nursery {
    egg: Egg,
    shell: Overlay,
    stand: Overlay,
    light: Overlay,
    hint: Board,
    /// When it hatched.
    born: Option<f64>,
    last: f64,
    saved: f64,
    scale: f64,
}

impl Nursery {
    pub fn new(mtm: MainThreadMarker, egg: Egg, scale: f64) -> Nursery {
        let made = |who, canvas| {
            let mut o = Overlay::new(mtm, who, canvas);
            o.resize(scale);
            o
        };
        let mut stand = made(Who::Lamp, art::lamp_canvas());
        art::lamp(&mut stand.canvas);
        stand.present();
        Nursery {
            egg,
            shell: made(Who::Egg, art::nest_canvas()),
            stand,
            light: made(Who::Lamp, art::light_canvas()),
            hint: board(mtm, "Someone is in here! Click the lamp and hold it over the egg.", scale),
            born: None,
            last: 0.0,
            saved: 0.0,
            scale,
        }
    }

    fn resize(&mut self, scale: f64) {
        if self.scale != scale {
            self.scale = scale;
            for o in [&mut self.shell, &mut self.stand, &mut self.light] {
                o.resize(scale);
            }
        }
    }

    pub fn hide(&mut self) {
        for o in [&mut self.shell, &mut self.stand, &mut self.light, &mut self.hint.overlay] {
            o.show(false);
        }
    }

    /// Whether something here moves smoothly right now.
    pub fn lively(&self) -> bool {
        self.egg.lamp || self.born.is_some()
    }
}

impl App {
    /// The pet is still in the egg.
    pub(super) fn unborn(&self) -> bool {
        self.nursery.as_ref().is_some_and(|n| n.born.is_none())
    }

    /// A click on the lamp takes it, a click on the egg puts it back.
    pub(super) fn lamp_click(&mut self, who: Who) {
        if let Some(n) = &mut self.nursery {
            n.egg.nudge();
            if who == Who::Lamp || n.egg.lamp {
                n.egg.take_lamp(who == Who::Lamp);
            }
        }
    }

    /// Everything from the egg on; asked for and confirmed in the settings.
    pub(super) fn new_life(&mut self) {
        if self.nursery.is_some() {
            return self.nudge_egg();
        }
        self.pet.character.save();
        self.yard.save();
        let dir = config::dir();
        let laid = crate::egg::put_aside(&dir, &crate::aide::stamp(Self::unix())).and_then(|_| Egg::lay(&dir));
        // Whatever is on the disk now is the truth, even if something failed.
        self.yard.move_out();
        let old = &mut self.pet;
        let mut pet = Pet::new(old.x, old.y, self.cfg.scale, Self::unix() as u64);
        pet.auto_costume = old.auto_costume;
        (pet.costume, pet.accessory) = (old.costume, old.accessory);
        (pet.skin, pet.skins) = (old.skin.take(), std::mem::take(&mut old.skins));
        pet.character = Character::load(dir.join("character.txt"));
        self.pet = pet;
        (self.held, self.hidden) = (None, false);
        self.tune();
        match laid {
            Ok(egg) => {
                // Nothing of the old life stays on the screen.
                self.body.show(false);
                self.ball.show(false);
                self.toys.hide();
                self.nursery = Some(Nursery::new(self.mtm, egg, self.cfg.scale));
            }
            Err(e) => eprintln!("could not start a new life: {e}"),
        }
        if self.log {
            println!("a new life");
        }
    }

    pub(super) fn nudge_egg(&mut self) {
        if let Some(n) = &mut self.nursery {
            n.egg.nudge();
        }
    }

    /// One frame. `true` while there is no pet to show.
    pub(super) fn nurse(&mut self, now: f64) -> bool {
        let Some(mut n) = self.nursery.take() else { return false };
        if now - self.polled >= 0.3 {
            self.polled = now;
            self.poll.windows(&mut self.world);
            self.world.rebuild();
        }
        let dt = (now - std::mem::replace(&mut n.last, now)).clamp(0.0, 1.0);
        let (s, top) = (self.cfg.scale, self.poll.primary_h);
        n.resize(s);
        let Some((x, y, on)) = Egg::place(&self.world) else {
            self.nursery = Some(n);
            return true;
        };
        let full = self.poll.fullscreen_at(x, y);
        n.shell.place(x - art::NEST.0 as f64 * s / 2.0, top - y - 4.0 * s);
        if let Some(t) = n.born {
            // The pet is out; the shell flies apart around it.
            art::shards(&mut n.shell.canvas, now - t);
            n.shell.present();
            n.shell.show(!full);
            if now - t < 1.3 {
                self.nursery = Some(n);
            }
            return false;
        }
        let (cx, cy) = self.world.cursor;
        if n.egg.step((cx, cy), (x, y), s, dt) {
            n.hide();
            n.born = Some(now);
            n.egg.lamp = false;
            n.shell.set_solid(false);
            self.nursery = Some(n);
            self.pet.hatch(x, y, on);
            self.pet.effects.push(crate::home::Event::Born);
            // From now on there are settings, so no other egg will appear.
            self.cfg.save();
            if let Some(n) = &self.nursery {
                n.egg.done();
            }
            if self.log {
                println!("{now:7.1} hatched");
            }
            return false;
        }
        if now - n.saved > 5.0 {
            n.saved = now;
            n.egg.save();
            if self.log {
                println!("{now:7.1} egg {:.2} lit={} at {x:.0} {y:.0}", n.egg.warm, n.egg.lit);
            }
        }
        if n.egg.lamp && self.world.idle > 180.0 {
            n.egg.take_lamp(false);
        }
        art::egg(&mut n.shell.canvas, &n.egg);
        n.shell.present();
        n.shell.set_solid((cx - x).abs() < 8.0 * s && (0.0..17.0 * s).contains(&(y - cy)));
        n.shell.show(!full);

        let lx = x + 25.0 * s;
        n.stand.place(lx - art::LAMP.0 as f64 * s / 2.0, top - y - s);
        n.stand.set_solid(!n.egg.lamp && Rect::new(lx - 9.0 * s, y - 17.0 * s, 18.0 * s, 17.0 * s).contains(cx, cy));
        n.stand.show(!full && !n.egg.lamp);

        if n.egg.lamp {
            art::light(&mut n.light.canvas, n.egg.lit);
            n.light.present();
            n.light.place(cx - art::LIGHT.0 as f64 * s / 2.0, top - cy - (art::LIGHT.1 - art::GRIP) as f64 * s);
        }
        n.light.show(n.egg.lamp && !self.poll.fullscreen_at(cx, cy));

        n.hint.overlay.place(x - n.hint.w / 2.0, top - y + 22.0 * s);
        n.hint.overlay.show(n.egg.hint && !full);
        self.nursery = Some(n);
        true
    }
}

/// An egg is only for a pet that has never lived on this Mac; debugging runs go without it.
pub fn expected() -> Option<Egg> {
    let testing = ["PET_DEMO", "PET_PLAY", "PET_SHOTS"].iter().any(|k| std::env::var_os(k).is_some());
    if testing { None } else { Egg::find(&config::dir()) }
}
