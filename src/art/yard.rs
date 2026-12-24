//! House, flower, finds and poses for chores.

use super::{Eyes, Pose, sq, wave};
use crate::canvas::Canvas;
use crate::finds::{self, Rarity};
use crate::home::{FlowerLook, Season};
use crate::pet::{Act, Costume, Pet};

pub const HOUSE: (i32, i32) = (crate::home::HOUSE_W as i32, 36);
pub const FLOWER: (i32, i32) = (24, 30);

pub fn house_canvas() -> Canvas {
    Canvas::new(HOUSE.0, HOUSE.1, HOUSE.0 / 2, HOUSE.1)
}

pub fn flower_canvas() -> Canvas {
    Canvas::new(FLOWER.0, FLOWER.1, FLOWER.0 / 2, FLOWER.1)
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct HouseLook {
    pub stage: u8,
    pub left: bool,
    /// The pet is inside: the window is lit.
    pub lit: bool,
    pub decor: [Option<usize>; 3],
    pub season: Season,
    /// Garland: which lights are on right now.
    pub lights: Option<bool>,
    /// 1: a weathervane, 2: a golden one, 3: a crown.
    pub crest: u8,
}

/// The pet has already gone through the door.
pub fn inside(p: &Pet) -> bool {
    p.act == Act::Home && p.t > 0.4
}

pub fn house(c: &mut Canvas, l: HouseLook) {
    c.clear();
    c.flip = l.left;
    let n = l.stage;
    if n == 0 {
        return;
    }
    // Foundation.
    for u in -18..18 {
        c.rect(u, 0, 1, 2, if (u + 18) % 6 == 5 { 'S' } else { 's' });
    }
    if n == 1 {
        // A stack of planks and a bucket of nails.
        for (i, u) in [-12, -11, -13].into_iter().enumerate() {
            c.rect(u, 2 + 2 * i as i32, 18, 2, if i % 2 == 0 { 't' } else { 'n' });
            c.rect(u, 2 + 2 * i as i32, 1, 2, 'N');
        }
        c.sprite(9, 2, &[".dddd.", "d....d", "ssssss", "bcbbbB", ".bcbB.", ".bbbB."]);
    }
    if n == 2 {
        for u in [-16, -2, 14] {
            c.rect(u, 2, 2, 14, 'n');
        }
        c.rect(-16, 14, 32, 2, 'n');
        c.line(-14, 3, -3, 13, 't');
        c.line(0, 13, 13, 3, 't');
    }
    if n >= 3 {
        c.rect(-16, 2, 32, 14, 't');
        for v in [5, 9, 13] {
            c.rect(-16, v, 32, 1, 'n');
        }
        for u in [-16, 15] {
            c.rect(u, 2, 1, 14, 'N');
        }
    }
    if (3..5).contains(&n) {
        // Empty openings.
        c.rect(-11, 2, 10, 11, 'k');
        c.rect(3, 9, 9, 6, 'k');
    }
    if n == 3 {
        c.line(-16, 16, 0, 26, 'n');
        c.line(15, 16, -1, 26, 'n');
        c.rect(-1, 16, 2, 10, 'n');
    }
    if n >= 6 {
        c.rect(7, 21, 5, 9, 'R');
        c.rect(7, 25, 2, 1, 'r');
        c.rect(10, 28, 2, 1, 'r');
        c.rect(6, 30, 7, 1, 'S');
    }
    if n >= 4 {
        // Stepped tiles; the unfinished roof shows its laths.
        for i in 0..11 {
            let half = 20 - i * 17 / 10;
            for u in -half..half {
                let seam = (u + 40 + i / 2 * 2) % 5 == 0 && i % 2 == 0;
                c.rect(u, 16 + i, 1, 1, if n == 4 && u > 2 { if i % 2 == 0 { 'n' } else { 't' } } else if seam || i == 0 { 'R' } else { 'r' });
            }
        }
        c.rect(-4, 27, 8, 1, 'R');
    }
    if n >= 5 {
        c.rect(-12, 2, 12, 12, 'N');
        c.rect(-11, 2, 10, 11, 'n');
        c.rect(-8, 2, 1, 11, 'N');
        c.rect(-5, 2, 1, 11, 'N');
        c.rect(-3, 6, 1, 2, 'y');
        c.rect(2, 8, 11, 8, 'w');
        let glass = if l.lit { 'y' } else { 'B' };
        c.rect(3, 9, 9, 6, glass);
        if l.lit {
            // The top of a sleeping head in the window.
            c.rect(4, 9, 7, 4, 'o');
            c.rect(5, 11, 2, 1, 'k');
            c.rect(8, 11, 2, 1, 'k');
        } else {
            c.line(4, 11, 6, 13, 'c');
            c.rect(7, 9, 1, 6, 'w');
        }
    }
    if n >= 6 {
        // A little heart on the gable.
        c.sprite(-3, 18, &["yy.yy", "yyyyy", ".yyy.", "..y.."]);
    }
    if n >= 6 {
        season(c, l);
        match l.crest {
            0 => {}
            3 => c.sprite(-4, 28, &["y..y..y", "yy.y.yy", "yyyyyyy", "yryryby", "YYYYYYY"]),
            k => {
                // A little fish turning in the wind.
                let rows = [&["b.bbb.", "bbbbkb", "b.bbb."], &["y.yyy.", "yyyykb", "y.yyy."]][(k - 1) as usize];
                c.rect(-1, 28, 1, 4, 'S');
                c.sprite(-4, 31, rows);
            }
        }
    }
    for (i, u) in [(0, 3), (1, 12), (2, -21)] {
        if let Some(f) = l.decor[i].filter(|_| n >= 3).and_then(|f| finds::ALL.get(f)) {
            // Its own outline, so the item does not blend into the wall.
            rim(c, u, 0, f.art);
            c.sprite(u, 0, f.art);
        }
    }
    c.outline();
}

/// Snow, flowers, leaves and a garland on the finished house.
fn season(c: &mut Canvas, l: HouseLook) {
    match l.season {
        Season::Winter => {
            // Snow cap on the roof and chimney, and snowdrifts.
            for i in 7..11 {
                let half = 20 - i * 17 / 10;
                c.rect(-half, 16 + i, 2 * half, 1, 'w');
            }
            c.rect(-4, 27, 8, 1, 'w');
            for (u, d) in [(-8, 2), (-4, 1), (1, 3), (5, 1)] {
                c.rect(u, 23 - d, 2, d, 'w');
            }
            c.rect(6, 31, 7, 1, 'w');
            c.sprite(-23, 0, &["..www...", ".wwwwww.", "wwwwwwws"]);
            c.sprite(15, 0, &["...www..", ".wwwwww.", "wwwwwwws"]);
        }
        Season::Spring => {
            c.sprite(14, 0, &["mm.yy...", "mm.yy.rr", ".g..g.rr", ".gg.g.g.", "..gggggg"]);
            c.sprite(-23, 0, &[".yy...", ".yy.mm", "..g.mm", "..ggg."]);
        }
        Season::Summer => {
            // Sunflower by the wall.
            c.sprite(14, 0, &["..yyy..", ".yyNyy.", ".yNNNy.", ".yyNyy.", "..yyy..", "...g...", ".gggg..", "...ggg.", "...g...", "...g..."]);
        }
        Season::Autumn => {
            c.sprite(-23, 0, &["...r....", "..ryyo..", ".royryy.", "yroyoryo"]);
            c.sprite(14, 0, &["...G....", ".ooOoo..", "ooOooOo.", "ooOooOo.", ".oOooO.."]);
        }
    }
    if let Some(on) = l.lights {
        for (i, u) in (-17..=16).step_by(3).enumerate() {
            c.rect(u, 15, 3, 1, 'G');
            let ch = ['r', 'y', 'b', 'm'][i % 4];
            let dim = ['R', 'Y', 'B', 'M'][i % 4];
            c.rect(u, 13 + (i as i32 % 2), 2, 2, if (i % 2 == 0) == on { ch } else { dim });
        }
    }
}

pub const PORCH: (i32, i32) = (54, 26);

pub fn porch_canvas() -> Canvas {
    Canvas::new(PORCH.0, PORCH.1, PORCH.0 / 2, PORCH.1)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PorchLook {
    pub n: u8,
    pub left: bool,
    /// It is dark: the lantern is lit.
    pub night: bool,
    pub snow: bool,
}

/// Furniture; u = 27 is the house wall.
pub fn porch(c: &mut Canvas, l: PorchLook) {
    c.clear();
    c.flip = l.left;
    if l.n >= 1 {
        c.rect(21, 1, 1, 16, 'd');
        c.rect(19, 0, 5, 1, 'd');
        let g = if l.night { 'y' } else { 's' };
        c.sprite(18, 16, &["...d...", "..ddd..", ".ddddd.", ".dGGGd.", ".dGGGd.", ".dGGGd.", "..ddd.."].map(|r| r.replace('G', &g.to_string())).iter().map(String::as_str).collect::<Vec<_>>());
        if l.snow {
            c.rect(19, 21, 5, 1, 'w');
        }
    }
    if l.n >= 2 {
        c.rect(-6, 9, 20, 2, 't');
        c.rect(-6, 6, 20, 2, 'n');
        for u in [-5, 11] {
            c.rect(u, 0, 2, 11, 'N');
        }
        c.rect(-7, 4, 22, 2, 't');
        c.rect(-7, 3, 22, 1, 'n');
        if l.snow {
            c.rect(-6, 11, 20, 1, 'w');
        }
    }
    if l.n >= 3 {
        c.rect(-15, 0, 2, 7, 'N');
        c.sprite(-19, 7, &["..bbbbb...", ".bbbbbbbrr", "bbbbbbbbr.", "bBBbbbbbr.", "bbbbbbbbb.", "BBBBBBBBB."]);
        if l.snow {
            c.rect(-17, 13, 5, 1, 'w');
        }
    }
    c.outline();
}

pub const SNAIL: (i32, i32) = (18, 13);

pub fn snail_canvas() -> Canvas {
    Canvas::new(SNAIL.0, SNAIL.1, SNAIL.0 / 2, SNAIL.1)
}

pub fn snail(c: &mut Canvas, l: crate::snail::SnailLook) {
    c.clear();
    c.flip = l.left;
    let shell = ["..ppppp.", ".ppmmmpp", "ppmpppmp", "ppmpmmmp", "ppmppppp", ".ppmmmpP", "..PPPPP."];
    if l.tucked {
        c.sprite(-4, 0, &shell);
    } else {
        c.rect(-7 + l.step as i32, 0, 14, 1, 'y');
        c.rect(-6, 1, 12, 1, 'y');
        c.sprite(4, 1, &["..k.k", "..y.y", ".yyyy", ".ykyk", "yyyyy", "yyyy."]);
        c.sprite(-5, 2, &shell);
    }
    c.outline();
}

fn rim(c: &mut Canvas, u: i32, v: i32, art: &[&str]) {
    let dark: Vec<String> = art.iter().map(|r| r.chars().map(|x| if x == '.' { '.' } else { 'N' }).collect()).collect();
    let dark: Vec<&str> = dark.iter().map(String::as_str).collect();
    for (a, b) in [(-1, 0), (1, 0), (0, 1)] {
        c.sprite(u + a, v + b, &dark);
    }
}

pub fn flower(c: &mut Canvas, l: FlowerLook) {
    c.clear();
    let (petal, dark) = [('m', 'M'), ('b', 'B'), ('r', 'R'), ('p', 'P')][l.kind as usize % 4];
    c.sprite(-5, 0, &["OOOOOOOOOO", "oqoooooooO", ".oqoooooO.", ".oqoooooO.", "..OOOOOO.."]);
    c.rect(-4, 5, 8, 1, 'N');
    let green = if l.droop == 2 { 'Y' } else { 'g' };
    if l.stage == 0 {
        // A mound and a marker.
        c.rect(-2, 6, 3, 1, 'N');
        c.rect(3, 6, 1, 5, 'n');
        c.sprite(1, 9, &["wwwww", "wwgww", "wwwww"]);
        return c.outline();
    }
    let tall = [0, 3, 7, 10, 12, 14][l.stage.min(5) as usize];
    // Stem: a drooping one bends sideways.
    let bend = l.droop as i32;
    let mut tip = (0, 6);
    for i in 0..tall {
        let k = (i - tall / 2).max(0);
        let u = if bend == 0 { 0 } else { (k * k * bend / (tall + 2)).min(6) };
        let v = 6 + i - bend * k * k / (tall + 4);
        c.rect(u, v, 1 + (l.stage > 3) as i32, 2, if i % 3 == 0 { 'G' } else { green });
        tip = (u, v);
    }
    let sag = l.droop as i32;
    if l.stage == 1 {
        c.sprite(tip.0 - 2, tip.1 + 1 - sag, if sag == 0 { &["gg.gg", ".ggg."] } else { &[".ggg.", "g...g"] });
    }
    if l.stage >= 2 {
        let leaf: [&[&str]; 2] = if sag == 0 { [&["gg..", "gggG"], &["..gg", "Gggg"]] } else { [&[".gGG", "gg..", "g..."], &["GGg.", "..gg", "...g"]] };
        c.sprite(-4, 8 - sag, leaf[0]);
        c.sprite(1, 10 - sag, leaf[1]);
    }
    let (u, v) = tip;
    match l.stage {
        3 => {
            let (p, d) = (petal.to_string(), dark.to_string());
            let rows = [format!(".{p}."), format!("{p}{p}{d}"), format!("{p}{p}{d}"), "GgG".into()];
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            c.sprite(u - 1, v + if sag == 0 { 1 } else { -2 }, &rows);
        }
        4 | 5 => {
            let shape: &[&str] = if l.stage == 4 {
                &["..pp..", "pppppp", "ppyypp", ".pyyp.", "pppppp", "dp..pd"]
            } else {
                &["...ppp...", ".ppppppp.", "ppppppppp", "ppdyyydpp", ".pdywydp.", "ppdyyydpp", "ppppppppp", ".ddpppdd.", "...ddd..."]
            };
            let rows: Vec<String> = shape
                .iter()
                .map(|r| r.chars().map(|x| match x { 'p' => petal, 'd' => dark, x => x }).collect())
                .collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            let half = rows[0].len() as i32 / 2;
            c.sprite(u - half + 1 + sag, v - if sag == 0 { 1 } else { 1 + 2 * sag }, &rows);
        }
        _ => {}
    }
    c.outline();
}

/// A find on the line: top edge at the hook.
pub fn hang(c: &mut Canvas, find: usize, u: i32, v: i32) {
    if let Some(f) = finds::ALL.get(find) {
        c.sprite(u - f.art[0].len() as i32 / 2, v - f.art.len() as i32, f.art);
    }
}

pub(super) fn pose(act: Act, o: &mut Pose, t: f64) {
    match act {
        Act::Build => {
            o.arm_r = if swing(t) { 6 } else { 1 };
            o.look = (2, 0);
            o.eyes = if swing(t) { Eyes::Focus } else { Eyes::Closed };
            o.squash = !swing(t) as i32;
        }
        Act::Plant => {
            o.look = (2, -1);
            o.arm_r = if t < 2.0 { 3 } else { 1 + sq(t, 3.0) };
            o.squash = (t >= 2.0) as i32;
        }
        Act::Water => {
            o.look = (2, 0);
            o.arm_r = 3;
            o.eyes = Eyes::Happy;
            o.lift = sq(t, 0.8);
        }
        Act::Show => {
            o.arm_l = 8;
            o.arm_r = 8;
            o.lift = 2 * sq(t, 2.5);
            o.eyes = Eyes::Happy;
        }
        _ => {
            o.legs = [2 * sq(t, 5.0), 0, 0, 2 * sq(t, 5.0)];
            o.eyes = Eyes::Sleepy;
        }
    }
}

/// The hammer is raised.
fn swing(t: f64) -> bool {
    (t * 2.0).fract() < 0.55
}

pub(super) fn front(c: &mut Canvas, p: &Pet, o: &Pose, t: f64) {
    let (hu, hv) = o.hand(true);
    match p.act {
        Act::Build => {
            if swing(t) {
                c.line(hu + 1, hv + 2, hu + 3, hv + 9, 'n');
                c.sprite(hu - 1, hv + 8, &["SSSSSSS", "SsssssS", "SsssssS"]);
            } else {
                c.line(hu + 2, hv + 1, hu + 8, hv + 1, 'n');
                c.sprite(hu + 7, hv - 3, &["SSS", "sss", "sss", "sss", "sss", "SSS"]);
                // Sparks from the blow.
                c.sprite(hu + 6, hv - 6, &["y...y", ".y.y."]);
            }
            c.rect(hu, hv, 3, 3, 'q');
        }
        Act::Plant => {
            if t < 2.0 {
                // A seed in the paw, then it falls.
                let v = if t < 1.0 { hv + 3 } else { hv + 3 - ((t - 1.0) * 10.0) as i32 };
                c.sprite(hu + if t < 1.0 { 0 } else { 5 }, v, &[".n.", "nnN", ".N."]);
            } else {
                // Trowel.
                let k = sq(t, 3.0);
                c.line(hu + 2, hv + 2, hu + 6, 4 + k, 'n');
                c.sprite(hu + 5, k, &["sss", "sss", "SsS", ".S."]);
                c.rect(hu, hv, 3, 3, 'q');
            }
        }
        Act::Water => {
            // Tilted while pouring.
            if t > 0.6 && t < 4.4 {
                c.sprite(hu + 2, hv - 2, &[".BB.......", "B.bbb.....", "B.bcbbb...", ".Bbbbbbb.b", "..bbbbbbbb", "...bbbb.bb", ".....b...."]);
            } else {
                c.sprite(hu + 2, hv - 2, &["..BBB....", ".B...B..b", ".bbbbb.bb", ".bcbbbbb.", ".bcbbbb..", ".bbbbb...", ".BBBBB..."]);
            }
            c.rect(hu, hv + 1, 3, 3, 'q');
        }
        Act::Show => {
            if let Some(f) = finds::ALL.get(p.chore.catch) {
                let (w, v) = (f.art[0].len() as i32, o.top() + 2 + wave(t, 1.5, 1.0));
                // Epic and legendary finds shine.
                let rays = match finds::rarity(p.chore.catch) {
                    Rarity::Legendary => 'y',
                    Rarity::Epic => 'p',
                    _ => '.',
                };
                for i in (0..10).filter(|_| rays != '.') {
                    let a = i as f64 / 10.0 * std::f64::consts::TAU + t * 0.7;
                    let at = |r: f64| ((a.cos() * r) as i32, v + 4 + (a.sin() * r) as i32);
                    let ((u0, v0), (u1, v1)) = (at(9.0), at(12.0 + 2.0 * sq(t, 3.0) as f64));
                    c.line(u0, v0, u1, v1, rays);
                }
                if p.costume != Costume::None {
                    rim(c, -w / 2, v, f.art);
                }
                c.sprite(-w / 2, v, f.art);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_look_fits_its_canvas() {
        // Draw on a large canvas and check that nothing went outside the frame.
        let fits = |c: &Canvas, (w, h): (i32, i32)| {
            for (i, p) in c.px.iter().enumerate().filter(|(_, p)| p[3] == 255) {
                let (x, y) = (i as i32 % 100, i as i32 / 100);
                assert!((50 - w / 2..50 + w / 2).contains(&x) && (80 - h..80).contains(&y), "{x} {y} {p:?}");
            }
        };
        let mut c = Canvas::new(100, 100, 50, 80);
        let mut last = vec![];
        for stage in 1..=6 {
            for f in 0..finds::ALL.len() {
                for (left, lit) in [(false, false), (true, true)] {
                    house(&mut c, HouseLook { stage, left, lit, decor: [Some(f); 3], season: Season::of(stage as u32 * 2), lights: Some(lit), crest: (f % 4) as u8 });
                    fits(&c, HOUSE);
                }
            }
            assert_ne!(last, c.px, "stage {stage} looks no different");
            last.clone_from(&c.px);
        }
        for stage in 0..=5 {
            for droop in 0..=2 {
                for kind in 0..4 {
                    flower(&mut c, FlowerLook { stage, droop, kind });
                    fits(&c, FLOWER);
                }
            }
        }
    }
}
