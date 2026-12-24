//! Крошечный программный растр: пиксель-арт рисуется в логических пикселях,
//! а macOS увеличивает его без сглаживания.

pub type Rgba = [u8; 4];

pub const fn rgb(hex: u32) -> Rgba {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255]
}

/// Общая палитра: одна буква в текстовом спрайте = один цвет.
pub fn color(ch: char) -> Option<Rgba> {
    Some(match ch {
        'k' => rgb(0x1f1a18),
        'w' => rgb(0xfbf7ee),
        'r' => rgb(0xd63c3c),
        'R' => rgb(0x9c2630),
        'g' => rgb(0x4ea65a),
        'G' => rgb(0x2f6b3a),
        'b' => rgb(0x4a86e0),
        'B' => rgb(0x2b4a94),
        'y' => rgb(0xf8cb4a),
        'Y' => rgb(0xc98f1d),
        'p' => rgb(0x8459cf),
        'P' => rgb(0x51318c),
        'n' => rgb(0x8f5f38),
        'N' => rgb(0x5c3a20),
        's' => rgb(0xc3c7cd),
        'S' => rgb(0x747b86),
        'o' => rgb(0xd97757),
        'O' => rgb(0xb95f42),
        'q' => rgb(0xe8957a),
        'c' => rgb(0x97e3f2),
        'm' => rgb(0xf58fb6),
        'M' => rgb(0xc95a86),
        't' => rgb(0xe3bc8c),
        'd' => rgb(0x3b3a45),
        _ => return None,
    })
}

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    /// Точка между ступнями: u растёт вправо, v — вверх.
    ox: i32,
    oy: i32,
    pub px: Vec<Rgba>,
    pub flip: bool,
    /// Четверти оборота против часовой стрелки вокруг высоты `pivot`.
    pub rot: u8,
    pub pivot: i32,
}

impl Canvas {
    pub fn new(w: i32, h: i32, ox: i32, oy: i32) -> Self {
        Canvas { w, h, ox, oy, px: vec![[0; 4]; (w * h) as usize], flip: false, rot: 0, pivot: 0 }
    }

    pub fn clear(&mut self) {
        self.px.fill([0; 4]);
        self.flip = false;
        self.rot = 0;
        self.pivot = 0;
    }

    /// Без отражения и поворота (для частиц).
    pub fn raw(&mut self, u: i32, v: i32, c: Rgba) {
        let (x, y) = (self.ox + u, self.oy - 1 - v);
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    pub fn set(&mut self, u: i32, v: i32, c: Rgba) {
        let mut a = if self.flip { -1 - u } else { u };
        let mut b = v - self.pivot;
        for _ in 0..self.rot % 4 {
            (a, b) = (-1 - b, a);
        }
        self.raw(a, b + self.pivot, c);
    }

    /// Прямоугольник: левый нижний угол и размеры.
    pub fn rect(&mut self, u: i32, v: i32, w: i32, h: i32, ch: char) {
        if let Some(c) = color(ch) {
            for j in 0..h {
                for i in 0..w {
                    self.set(u + i, v + j, c);
                }
            }
        }
    }

    pub fn line(&mut self, u0: i32, v0: i32, u1: i32, v1: i32, ch: char) {
        let Some(c) = color(ch) else { return };
        let n = (u1 - u0).abs().max((v1 - v0).abs()).max(1);
        for i in 0..=n {
            let f = i as f32 / n as f32;
            self.set(
                (u0 as f32 + (u1 - u0) as f32 * f).round() as i32,
                (v0 as f32 + (v1 - v0) as f32 * f).round() as i32,
                c,
            );
        }
    }

    /// Текстовый спрайт: `u` — левый край, `v` — нижняя строка.
    pub fn sprite(&mut self, u: i32, v: i32, rows: &[&str]) {
        let n = rows.len() as i32;
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                if let Some(c) = color(ch) {
                    self.set(u + i as i32, v + n - 1 - j as i32, c);
                }
            }
        }
    }

    pub fn sprite_raw(&mut self, u: i32, v: i32, rows: &[&str]) {
        let (f, r) = (self.flip, self.rot);
        self.flip = false;
        self.rot = 0;
        self.sprite(u, v, rows);
        self.flip = f;
        self.rot = r;
    }

    /// Полупрозрачный контур в один пиксель: питомца видно на любых обоях.
    pub fn outline(&mut self) {
        let src = self.px.clone();
        let solid = |x: i32, y: i32| {
            x >= 0 && y >= 0 && x < self.w && y < self.h && src[(y * self.w + x) as usize][3] == 255
        };
        for y in 0..self.h {
            for x in 0..self.w {
                if !solid(x, y)
                    && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1))
                {
                    // Премультиплицированный тёмно-коричневый.
                    self.px[(y * self.w + x) as usize] = [16, 9, 7, 105];
                }
            }
        }
    }
}
