//! Windows for whatever the cursor holds, soap bubbles and the falling star. They never catch the mouse.

use super::{Overlay, Who};
use crate::art::play as art;
use crate::pet::Pet;
use crate::pet::play::Toy;
use crate::sys::Poller;
use crate::world::World;
use objc2::MainThreadMarker;

pub struct Toys {
    mtm: MainThreadMarker,
    scale: f64,
    /// Made on first use: most of the time nobody is playing.
    hand: Option<Overlay>,
    small: Vec<Overlay>,
}

impl Toys {
    pub fn new(mtm: MainThreadMarker, scale: f64) -> Toys {
        Toys { mtm, scale, hand: None, small: vec![] }
    }

    pub fn resize(&mut self, scale: f64) {
        self.scale = scale;
        for o in self.hand.iter_mut().chain(&mut self.small) {
            o.resize(scale);
        }
    }

    pub fn hide(&mut self) {
        for o in self.hand.iter_mut().chain(&mut self.small) {
            o.show(false);
        }
    }

    fn made(&self, canvas: crate::canvas::Canvas) -> Overlay {
        let mut o = Overlay::new(self.mtm, Who::Ball, canvas);
        o.resize(self.scale);
        o
    }

    pub fn render(&mut self, pet: &Pet, w: &World, poll: &Poller) {
        let (s, top) = (self.scale, poll.primary_h);
        let (cx, cy) = w.cursor;
        let held = pet.play.toy.is_some_and(|t| t != Toy::Keepy) && !poll.fullscreen_at(cx, cy);
        if held && self.hand.is_none() {
            self.hand = Some(self.made(art::hand_canvas()));
        }
        if let Some(o) = &mut self.hand {
            if held {
                art::hand(&mut o.canvas, pet, w.cursor);
                o.present();
                let half = art::HAND as f64 / 2.0 * s;
                o.place(cx - half, top - cy - half);
            }
            o.show(held);
        }

        let star = pet.play.star;
        let n = pet.play.bubbles.len() + star.is_some() as usize;
        while self.small.len() < n {
            self.small.push(self.made(art::small_canvas()));
        }
        let half = art::SMALL as f64 / 2.0 * s;
        for (i, o) in self.small.iter_mut().enumerate() {
            let b = pet.play.bubbles.get(i).copied();
            let Some(at) = b.or(star.filter(|_| i == n - 1)).filter(|_| i < n) else {
                o.show(false);
                continue;
            };
            if b.is_some() {
                art::bubble(&mut o.canvas, at.age);
            } else {
                art::star(&mut o.canvas, at.age, at.vx > 0.0);
            }
            o.present();
            o.place(at.x - half, top - at.y - half);
            o.show(!poll.fullscreen_at(at.x, at.y));
        }
    }
}
