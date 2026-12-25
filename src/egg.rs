//! The very first launch: an egg that hatches by itself, or sooner under a warm lamp.
//! Independent of macOS: cursor and time in, warmth out.

use crate::world::{Support, World};
use std::path::{Path, PathBuf};

/// Seconds until it hatches with no help.
const ALONE: f64 = 150.0;
/// Seconds of light alone; both add up, so under the lamp it takes about 40.
const LIGHT: f64 = 55.0;

pub struct Egg {
    /// 0 to 1, when it hatches.
    pub warm: f64,
    /// The lamp is at the cursor.
    pub lamp: bool,
    /// The light falls on the egg.
    pub lit: bool,
    /// Nobody has touched the lamp yet, so say what it is for.
    pub hint: bool,
    pub t: f64,
    rock: f64,
    rock_in: f64,
    path: Option<PathBuf>,
}

impl Egg {
    pub fn new(warm: f64) -> Egg {
        Egg { warm: warm.clamp(0.0, 1.0), lamp: false, lit: false, hint: true, t: 0.0, rock: 0.0, rock_in: 2.0, path: None }
    }

    /// An egg left from last time, or a new one if the pet has never lived here.
    pub fn find(dir: &Path) -> Option<Egg> {
        let path = dir.join("egg.txt");
        let warm = match std::fs::read_to_string(&path) {
            Ok(s) => s.trim().parse().ok().filter(|w: &f64| w.is_finite()).unwrap_or(0.0),
            Err(_) if ["settings.txt", "home.txt", "character.txt"].iter().any(|f| dir.join(f).exists()) => return None,
            Err(_) => 0.0,
        };
        let e = Egg { path: Some(path), ..Egg::new(warm) };
        e.save();
        Some(e)
    }

    /// A new egg in place of a pet that lives here already.
    pub fn lay(dir: &Path) -> std::io::Result<Egg> {
        let path = dir.join("egg.txt");
        std::fs::write(&path, "0\n")?;
        Ok(Egg { path: Some(path), ..Egg::new(0.0) })
    }

    pub fn save(&self) {
        if let Some(p) = &self.path {
            if let Err(e) = std::fs::write(p, format!("{:.4}\n", self.warm)) {
                eprintln!("could not save the egg: {e}");
            }
        }
    }

    /// Hatched: there will be no other egg.
    pub fn done(&self) {
        if let Some(p) = &self.path {
            let _ = std::fs::remove_file(p);
        }
    }

    /// On the middle of the Dock, or of the floor if there is no Dock at the bottom.
    pub fn place(w: &World) -> Option<(f64, f64, Support)> {
        let main = *w.screens.first()?;
        let on = if w.dock.is_some() { Support::Dock } else { Support::Floor };
        let wide = |s: &&crate::world::Seg| s.on == on && (on == Support::Dock || s.x0 >= main.x0 && s.x1 <= main.x1 && s.y == main.y1);
        let g = w.segs.iter().filter(wide).max_by(|a, b| (a.x1 - a.x0).total_cmp(&(b.x1 - b.x0)))?;
        let x = (g.x0 + g.x1) / 2.0;
        Some((x, g.y - if on == Support::Dock { w.dock_lift(x) } else { 0.0 }, on))
    }

    /// `at` is the point under the egg. `true` means it has just hatched.
    pub fn step(&mut self, cursor: (f64, f64), at: (f64, f64), scale: f64, dt: f64) -> bool {
        self.t += dt;
        let (dx, up) = (cursor.0 - at.0, at.1 - cursor.1);
        // The lamp shines down.
        self.lit = self.lamp && dx.abs() < 14.0 * scale && (8.0 * scale..58.0 * scale).contains(&up);
        self.warm += dt / ALONE + if self.lit { dt / LIGHT } else { 0.0 };
        self.rock = (self.rock - dt).max(0.0);
        self.rock_in -= dt;
        if self.rock_in <= 0.0 {
            // The closer to hatching, the more restless.
            self.rock_in = 4.5 - 3.3 * self.warm.min(1.0);
            self.rock = 0.8;
        }
        self.warm >= 1.0
    }

    pub fn nudge(&mut self) {
        self.rock = 0.8;
    }

    pub fn take_lamp(&mut self, on: bool) {
        self.lamp = on;
        self.hint = false;
    }

    /// Which way it leans now: -1, 0 or 1.
    pub fn lean(&self) -> i32 {
        if self.rock > 0.0 { (self.rock * 16.0).sin().round() as i32 } else { 0 }
    }

    /// 0: whole, 1: a crack, 2: cracked all round, 3: someone is looking out.
    pub fn stage(&self) -> u8 {
        [0.35, 0.6, 0.8].iter().filter(|w| self.warm >= **w).count() as u8
    }
}

/// Put the house, the collection and the character aside for a new life; the settings stay.
/// Nothing is deleted: a copy remains in `past lives`.
pub fn put_aside(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    let lives = dir.join("past lives");
    let mut to = lives.join(name);
    for n in 2.. {
        if !to.exists() {
            break;
        }
        to = lives.join(format!("{name} ({n})"));
    }
    std::fs::create_dir_all(&to)?;
    let files = ["home.txt", "character.txt"];
    // Copy all first, so that a failure half way loses nothing.
    for f in files.iter().filter(|f| dir.join(f).exists()) {
        std::fs::copy(dir.join(f), to.join(f))?;
    }
    for f in files.iter().filter(|f| to.join(f).exists()) {
        std::fs::remove_file(dir.join(f))?;
    }
    Ok(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Edge, Rect};

    fn hatch(cursor: (f64, f64), lamp: bool) -> f64 {
        let mut e = Egg::new(0.0);
        e.take_lamp(lamp);
        while !e.step(cursor, (500.0, 800.0), 3.0, 1.0 / 30.0) {
            assert!(e.t < 1000.0);
        }
        e.t
    }

    #[test]
    fn lamp_makes_it_faster() {
        let alone = hatch((0.0, 0.0), false);
        assert!((149.0..152.0).contains(&alone), "{alone}");
        let warm = hatch((500.0, 720.0), true);
        assert!((35.0..45.0).contains(&warm), "{warm}");
        // Held too far away, or upside down under the egg, it is no use.
        assert_eq!(hatch((700.0, 720.0), true), alone);
        assert_eq!(hatch((500.0, 810.0), true), alone);
        assert_eq!(hatch((500.0, 720.0), false), alone, "the lamp was not taken");
    }

    #[test]
    fn only_a_newcomer_gets_an_egg() {
        let dir = std::env::temp_dir().join(format!("my-little-pet-egg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut e = Egg::find(&dir).expect("nothing here yet");
        assert_eq!(e.warm, 0.0);
        // Quit half way: it goes on from there, even though settings have been saved meanwhile.
        e.warm = 0.5;
        e.save();
        std::fs::write(dir.join("settings.txt"), "auto=true").unwrap();
        let e = Egg::find(&dir).unwrap();
        assert!((e.warm - 0.5).abs() < 1e-3 && e.stage() == 1);
        std::fs::write(dir.join("egg.txt"), "NaN garbage").unwrap();
        assert_eq!(Egg::find(&dir).unwrap().warm, 0.0);
        e.done();
        assert!(Egg::find(&dir).is_none(), "it has hatched");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn new_life_keeps_a_copy_of_the_old_one() {
        let dir = std::env::temp_dir().join(format!("my-little-pet-life-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (i, life) in ["first", "second"].iter().enumerate() {
            for f in ["home.txt", "character.txt", "settings.txt"] {
                std::fs::write(dir.join(f), life).unwrap();
            }
            let to = put_aside(&dir, "today").unwrap();
            assert_eq!(std::fs::read_to_string(to.join("home.txt")).unwrap(), *life);
            assert_eq!(std::fs::read_to_string(to.join("character.txt")).unwrap(), *life);
            assert!(!dir.join("home.txt").exists() && !dir.join("character.txt").exists() && dir.join("settings.txt").exists());
            assert_eq!(std::fs::read_dir(dir.join("past lives")).unwrap().count(), i + 1);
        }
        // The settings are there, but the new egg is found all the same.
        Egg::lay(&dir).unwrap();
        assert!(Egg::find(&dir).is_some());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stands_on_any_dock_or_floor() {
        let s = Rect::new(0.0, 0.0, 1000.0, 800.0);
        let mut w = World { screens: vec![s], ..Default::default() };
        assert!(Egg::place(&w).is_none(), "nothing is known yet");
        for (edge, depth) in [(Edge::Bottom, 74.0), (Edge::Bottom, 0.0), (Edge::Left, 74.0), (Edge::Right, 74.0)] {
            w.put_dock(s, edge, depth, 600.0, 30.0, (48.0, 0.0));
            w.rebuild();
            let (x, y, on) = Egg::place(&w).unwrap();
            assert!((x - 500.0).abs() < 40.0 && w.segs.iter().any(|g| g.on == on && g.y == y && x > g.x0 && x < g.x1), "{edge:?} {x} {y}");
        }
    }
}
