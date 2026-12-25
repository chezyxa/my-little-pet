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

/// A Dock on the left or right counts as a window with this number: it can be climbed and sat on.
pub const WALL: u32 = u32::MAX;

/// Where the visible Dock takes its space from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Left,
    Bottom,
    Right,
}

#[derive(Default, Clone)]
pub struct World {
    pub screens: Vec<Rect>,
    /// From the front window to the back one.
    pub windows: Vec<Win>,
    /// Height of the menu bar.
    pub menu: f64,
    /// Only a visible Dock at the bottom.
    pub dock: Option<Dock>,
    /// A visible Dock on the side; its number is `WALL`.
    pub side: Option<Win>,
    /// Where on the floor to dig in the Trash when there is no Dock underfoot.
    pub trash: Option<f64>,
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
        self.windows.iter().chain(&self.side).copied().find(|w| w.id == id)
    }

    /// Put the Dock at an edge of a screen. `depth` is the space it takes there (0 for a hidden one),
    /// `len` is its estimated length, `top` is the height of the menu bar.
    pub fn put_dock(&mut self, s: Rect, edge: Edge, depth: f64, len: f64, top: f64, look: (f64, f64)) {
        (self.dock, self.side, self.trash) = (None, None, None);
        let hidden = depth <= 0.0;
        if edge == Edge::Bottom {
            let half = len.min(s.w() - 8.0) / 2.0;
            let mid = (s.x0 + s.x1) / 2.0;
            if hidden {
                // The Trash comes out here, at the right end.
                self.trash = Some(mid + half - 14.0);
            } else {
                let rect = Rect { x0: mid - half, y0: s.y1 - depth + 4.0, x1: mid + half, y1: s.y1 };
                self.dock = Some(Dock { rect, tile: look.0, magnify: look.1 });
            }
            return;
        }
        let left = edge == Edge::Left;
        if !hidden {
            let half = len.min(s.h() - top - 8.0) / 2.0;
            let mid = (s.y0 + top + s.y1) / 2.0;
            let d = depth - 4.0;
            let rect = Rect { x0: if left { s.x0 } else { s.x1 - d }, y0: mid - half, x1: if left { s.x0 + d } else { s.x1 }, y1: mid + half };
            self.side = Some(Win { id: WALL, pid: 0, rect });
        }
        // On the side the Trash is at the bottom.
        let (l, r) = self.span(s, s.y1);
        self.trash = Some(if left { l } else { r });
    }

    /// How far left and right one can get on a screen with the feet at height y: a side Dock is solid.
    pub fn span(&self, s: Rect, y: f64) -> (f64, f64) {
        match self.side.map(|d| d.rect) {
            Some(d) if s.contains(d.x0 + 1.0, d.y0 + 1.0) && y > d.y0 + 2.0 && y - 60.0 < d.y1 => {
                if d.x0 <= s.x0 { (d.x1, s.x1) } else { (s.x0, d.x0) }
            }
            _ => (s.x0, s.x1),
        }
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
                _ => {
                    let (x0, x1) = self.span(*s, y);
                    segs.push(Seg { on: Support::Floor, x0, x1, y });
                }
            }
        }
        if let Some(d) = self.side.map(|d| d.rect) {
            // The Dock is above ordinary windows, so nothing covers its end.
            if d.y0 >= self.nearest_screen(d.x0 + 1.0, d.y0).y0 + 38.0 {
                segs.push(Seg { on: Support::Window(WALL), x0: d.x0 + 6.0, x1: d.x1 - 6.0, y: d.y0 });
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
    fn side_dock_is_a_wall_with_a_seat() {
        let s = Rect::new(0.0, 0.0, 1000.0, 800.0);
        let mut w = world(&[]);
        for (edge, floor) in [(Edge::Left, (70.0, 1000.0)), (Edge::Right, (0.0, 930.0))] {
            w.put_dock(s, edge, 74.0, 680.0, 30.0, (48.0, 0.0));
            w.rebuild();
            assert!(w.dock.is_none() && w.window(WALL).is_some());
            assert_eq!(w.segs.iter().map(|s| (s.on, s.x0, s.x1)).next(), Some((Support::Floor, floor.0, floor.1)));
            assert_eq!(tops(&w, WALL).len(), 1);
            assert_eq!(w.trash, Some(if edge == Edge::Left { floor.0 } else { floor.1 }));
            // Above it the way is free.
            assert_eq!(w.span(s, 50.0), (0.0, 1000.0));
        }
        // A short one hangs high above the floor, a full-height one has no room on top.
        w.put_dock(s, Edge::Left, 74.0, 300.0, 30.0, (48.0, 0.0));
        w.rebuild();
        assert_eq!((w.segs[0].x0, w.segs.len()), (0.0, 2));
        w.put_dock(s, Edge::Left, 74.0, 5000.0, 30.0, (48.0, 0.0));
        w.rebuild();
        assert_eq!((w.segs[0].x0, w.segs.len()), (70.0, 1));
    }

    #[test]
    fn hidden_dock_leaves_only_the_trash() {
        let s = Rect::new(0.0, 0.0, 1000.0, 800.0);
        let mut w = world(&[]);
        for (edge, x) in [(Edge::Left, 0.0), (Edge::Bottom, 786.0), (Edge::Right, 1000.0)] {
            w.put_dock(s, edge, 0.0, 600.0, 30.0, (48.0, 0.0));
            w.rebuild();
            assert!(w.dock.is_none() && w.side.is_none() && w.segs.len() == 1);
            assert_eq!(w.trash, Some(x));
        }
        w.put_dock(s, Edge::Bottom, 74.0, 600.0, 30.0, (48.0, 0.0));
        assert_eq!((w.dock.unwrap().rect, w.trash), (Rect::new(200.0, 730.0, 600.0, 70.0), None));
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
