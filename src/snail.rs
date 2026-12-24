//! The snail: a pet's pet. Crawls by the house, hides from the cursor and from running, sleeps at night.

use crate::pet::{Act, Pet, Rng};
use crate::world::{Support, World};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SnailLook {
    pub left: bool,
    pub tucked: bool,
    /// Crawl phase.
    pub step: bool,
}

pub struct Snail {
    pub x: f64,
    dir: f64,
    tuck: f64,
    pause: f64,
    placed: bool,
    rng: Rng,
}

impl Snail {
    pub fn new(seed: u64) -> Snail {
        Snail { x: 0.0, dir: -1.0, tuck: 0.0, pause: 0.0, placed: false, rng: Rng::new(seed) }
    }

    /// `dt` seconds have passed. Returns the place on screen and the look.
    pub fn step(&mut self, w: &World, pet: &Pet, scale: f64, dt: f64) -> Option<(f64, f64, SnailLook)> {
        let h = w.nest.house?;
        let s = w.segs.iter().find(|s| s.on == Support::Floor && h.x >= s.x0 && h.x <= s.x1)?;
        let pad = 8.0 * scale;
        let (l, r) = (s.x0 + pad, s.x1 - pad);
        if r - l < 20.0 {
            return None;
        }
        if !self.placed {
            (self.placed, self.x) = (true, h.at(-20.0, scale));
        }
        self.x = self.x.clamp(l, r);
        let (cx, cy) = w.cursor;
        let scared = (cx - self.x).hypot(cy - s.y) < 14.0 * scale
            || pet.act == Act::Run && (pet.x - self.x).hypot(pet.y - s.y) < 26.0 * scale;
        self.tuck = if scared { 3.0 } else { (self.tuck - dt).max(0.0) };
        self.pause -= dt;
        let patted = pet.act == Act::Pat;
        if self.tuck == 0.0 && !w.night() && !patted {
            if self.pause <= -14.0 {
                self.pause = self.rng.range(4.0, 20.0);
                if self.rng.chance(0.3) {
                    self.dir = -self.dir;
                }
            }
            if self.pause <= 0.0 {
                self.x += self.dir * scale * dt;
                if self.x <= l || self.x >= r {
                    self.x = self.x.clamp(l, r);
                    self.dir = -self.dir;
                }
            }
        }
        let look = SnailLook {
            left: self.dir < 0.0,
            tucked: self.tuck > 0.0 || w.night(),
            step: self.pause <= 0.0 && (self.x / scale).rem_euclid(2.0) < 1.0,
        };
        Some((self.x, s.y, look))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::Home;
    use crate::world::Rect;

    fn yard() -> World {
        let mut w = World { screens: vec![Rect::new(0.0, 0.0, 900.0, 600.0)], hour: 12, cursor: (0.0, 0.0), ..Default::default() };
        w.rebuild();
        w.nest = Home::parse("sessions=11").nest(&w, 3.0, 0);
        w
    }

    #[test]
    fn crawls_slowly_and_stays_on_the_floor() {
        let (w, p) = (yard(), Pet::new(100.0, 100.0, 3.0, 1));
        let mut s = Snail::new(4);
        let (mut lo, mut hi, mut prev) = (f64::MAX, f64::MIN, None);
        for _ in 0..60_000 {
            let (x, y, _) = s.step(&w, &p, 3.0, 0.1).unwrap();
            assert!(y == 600.0 && (24.0..=876.0).contains(&x));
            if let Some(q) = prev {
                assert!((x - q as f64).abs() < 0.4);
            }
            prev = Some(x);
            (lo, hi) = (lo.min(x), hi.max(x));
        }
        assert!(hi - lo > 100.0);
    }

    #[test]
    fn hides_from_cursor_and_at_night() {
        let (mut w, p) = (yard(), Pet::new(100.0, 100.0, 3.0, 1));
        let mut s = Snail::new(4);
        let (x, y, l) = s.step(&w, &p, 3.0, 0.1).unwrap();
        assert!(!l.tucked);
        w.cursor = (x, y - 5.0);
        assert!(s.step(&w, &p, 3.0, 0.1).unwrap().2.tucked);
        w.cursor = (0.0, 0.0);
        assert!(s.step(&w, &p, 3.0, 0.1).unwrap().2.tucked);
        for _ in 0..40 {
            s.step(&w, &p, 3.0, 0.1);
        }
        assert!(!s.step(&w, &p, 3.0, 0.1).unwrap().2.tucked);
        w.hour = 2;
        assert!(s.step(&w, &p, 3.0, 0.1).unwrap().2.tucked);
    }
}
