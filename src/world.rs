//! Desktop geometry. Coordinates are global, in points, with Y pointing down.

use crate::places::{Place, Places};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Rect { x0: x, y0: y, x1: x + w, y1: y + h }
    }
    pub fn w(&self) -> f64 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> f64 {
        self.y1 - self.y0
    }
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Support {
    Floor,
    Dock,
    Window(u32),
}

/// A horizontal segment that can be stood on.
#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub on: Support,
    pub x0: f64,
    pub x1: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Win {
    pub id: u32,
    pub pid: i32,
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct Dock {
    pub rect: Rect,
    pub tile: f64,
    /// How many points an icon grows under the cursor.
    pub magnify: f64,
}

#[derive(Default, Clone)]
pub struct World {
    pub screens: Vec<Rect>,
    /// From the front window to the back one.
    pub windows: Vec<Win>,
    pub dock: Option<Dock>,
    /// What place each window's app counts as (by pid).
    pub places: Places,
    pub front_place: Option<Place>,
    pub segs: Vec<Seg>,
    pub cursor: (f64, f64),
    /// Seconds without user input.
    pub idle: f64,
    pub typing: bool,
    pub music: bool,
    /// A game or a game launcher is running.
    pub gaming: bool,
    pub battery: Option<f64>,
    pub charging: bool,
    pub load: f64,
    pub hour: u32,
    pub month: u32,
    pub day: u32,
    /// House and flower.
    pub nest: crate::home::Nest,
}

impl World {
    pub fn screen_at(&self, x: f64, y: f64) -> Option<Rect> {
        self.screens.iter().copied().find(|s| s.contains(x, y))
    }

    pub fn nearest_screen(&self, x: f64, y: f64) -> Rect {
        let d = |s: &Rect| {
            let dx = (s.x0 - x).max(x - s.x1).max(0.0);
            let dy = (s.y0 - y).max(y - s.y1).max(0.0);
            dx * dx + dy * dy
        };
        self.screens
            .iter()
            .copied()
            .min_by(|a, b| d(a).total_cmp(&d(b)))
            .unwrap_or(Rect::new(0.0, 0.0, 1440.0, 900.0))
    }

    pub fn window(&self, id: u32) -> Option<Win> {
        self.windows.iter().copied().find(|w| w.id == id)
    }

    pub fn night(&self) -> bool {
        self.hour >= 23 || self.hour < 7
    }

    /// How far the Dock is raised by icon magnification at point x.
    pub fn dock_lift(&self, x: f64) -> f64 {
        let Some(d) = self.dock else { return 0.0 };
        let (cx, cy) = self.cursor;
        if d.magnify <= 0.0 || !d.rect.contains(cx, cy) {
            return 0.0;
        }
        let k = ((x - cx).abs() / (d.tile * 2.5)).min(1.0);
        d.magnify * (0.5 + 0.5 * (k * std::f64::consts::PI).cos())
    }

    /// Recompute the surfaces: floor, Dock and visible parts of windows' top edges.
    pub fn rebuild(&mut self) {
        let mut segs = Vec::new();
        for s in &self.screens {
            let y = s.y1;
            match self.dock {
                Some(d) if s.contains(d.rect.x0 + 1.0, d.rect.y0) => {
                    segs.push(Seg { on: Support::Floor, x0: s.x0, x1: d.rect.x0, y });
                    segs.push(Seg { on: Support::Dock, x0: d.rect.x0, x1: d.rect.x1, y: d.rect.y0 });
                    segs.push(Seg { on: Support::Floor, x0: d.rect.x1, x1: s.x1, y });
                }
                _ => segs.push(Seg { on: Support::Floor, x0: s.x0, x1: s.x1, y }),
            }
        }
        for (i, w) in self.windows.iter().enumerate() {
            let y = w.rect.y0;
            if w.rect.w() < 120.0 || w.rect.h() < 60.0 {
                continue;
            }
            let mid = (w.rect.x0 + w.rect.x1) / 2.0;
            let s = self.nearest_screen(mid, y);
            if y < s.y0 + 38.0 || y > s.y1 - 100.0 {
                continue;
            }
            let mut free = vec![(w.rect.x0.max(s.x0) + 6.0, w.rect.x1.min(s.x1) - 6.0)];
            for o in &self.windows[..i] {
                if o.rect.y0 <= y + 1.0 && o.rect.y1 > y {
                    free = free
                        .into_iter()
                        .flat_map(|(a, b)| [(a, b.min(o.rect.x0)), (a.max(o.rect.x1), b)])
                        .filter(|(a, b)| b - a > 40.0)
                        .collect();
                }
            }
            segs.extend(free.into_iter().filter(|(a, b)| b - a > 40.0).map(|(x0, x1)| Seg {
                on: Support::Window(w.id),
                x0,
                x1,
                y,
            }));
        }
        self.segs = segs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(wins: &[(u32, Rect)]) -> World {
        let mut w = World {
            screens: vec![Rect::new(0.0, 0.0, 1000.0, 800.0)],
            windows: wins.iter().map(|&(id, rect)| Win { id, pid: 1, rect }).collect(),
            ..Default::default()
        };
        w.rebuild();
        w
    }

    fn tops(w: &World, id: u32) -> Vec<(f64, f64)> {
        w.segs.iter().filter(|s| s.on == Support::Window(id)).map(|s| (s.x0, s.x1)).collect()
    }

    #[test]
    fn front_window_splits_edge_behind_it() {
        let w = world(&[
            (1, Rect::new(300.0, 100.0, 200.0, 400.0)),
            (2, Rect::new(100.0, 200.0, 600.0, 300.0)),
        ]);
        assert_eq!(tops(&w, 1), vec![(306.0, 494.0)]);
        assert_eq!(tops(&w, 2), vec![(106.0, 300.0), (500.0, 694.0)]);
    }

    #[test]
    fn fully_covered_and_menu_bar_windows_are_not_platforms() {
        let w = world(&[
            (1, Rect::new(0.0, 30.0, 1000.0, 700.0)),
            (2, Rect::new(100.0, 200.0, 600.0, 300.0)),
        ]);
        assert!(tops(&w, 1).is_empty());
        assert!(tops(&w, 2).is_empty());
    }

    #[test]
    fn dock_splits_the_floor() {
        let mut w = world(&[]);
        w.dock = Some(Dock { rect: Rect::new(200.0, 730.0, 600.0, 70.0), tile: 48.0, magnify: 16.0 });
        w.rebuild();
        assert_eq!(w.segs.len(), 3);
        w.cursor = (400.0, 760.0);
        assert!((w.dock_lift(400.0) - 16.0).abs() < 1e-9);
        assert!(w.dock_lift(700.0) < 0.01);
    }
}
