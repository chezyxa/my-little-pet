//! Debug sprite sheet: `my-little-pet --sheet out.bmp`. Works without windows.

use crate::art;
use crate::canvas::Canvas;
use crate::pet::{Accessory, Act, Costume, Kind, Pet};
use crate::places::Place as At;
use crate::world::{Support, World};
use std::io::Write;

pub fn bmp(path: &str, w: i32, h: i32, px: &[[u8; 4]]) -> std::io::Result<()> {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    let size = (w * h * 4) as u32;
    f.write_all(b"BM")?;
    for v in [size + 122, 0, 122, 108, w as u32, h as u32, 1 | 32 << 16, 3, size, 2835, 2835, 0, 0] {
        f.write_all(&v.to_le_bytes())?;
    }
    for m in [0x00ff0000u32, 0x0000ff00, 0x000000ff, 0xff000000, 0x73524742] {
        f.write_all(&m.to_le_bytes())?;
    }
    f.write_all(&[0; 48])?;
    for y in (0..h).rev() {
        for x in 0..w {
            let p = px[(y * w + x) as usize];
            f.write_all(&[p[2], p[1], p[0], p[3]])?;
        }
    }
    Ok(())
}

/// The app icon.
pub fn icon(path: &str) -> std::io::Result<()> {
    bmp(path, 1024, 1024, &art::egg::icon(1024))
}

/// All little scenes at four moments each, one scene per half row.
pub fn bits(path: &str) -> std::io::Result<()> {
    use crate::bits::Bit;
    let (n, cw, ch) = (4, 100, 96);
    let (w, h) = (2 * n * cw, (Bit::ALL.len() as i32 + 1) / 2 * ch);
    let mut out = vec![[0u8; 4]; (w * h) as usize];
    let world = World { idle: 100.0, hour: 12, month: 7, ..Default::default() };
    for (i, &b) in Bit::ALL.iter().enumerate() {
        for k in 0..n {
            let mut p = Pet::new(500.0, 500.0, 3.0, 5);
            (p.act, p.dur, p.support) = (Act::Bit(b), 99.0, Some(Support::Floor));
            let t = b.secs() * [0.12, 0.38, 0.62, 0.88][k as usize];
            for f in 0..(t * 60.0) as i32 {
                p.t = f as f64 / 60.0;
                p.tick_particles(&world, 1.0 / 60.0);
            }
            (p.t, p.clock) = (t, t);
            let mut c = art::pet_canvas();
            art::draw(&mut c, &p, &world);
            let (cx, cy) = ((i as i32 % 2 * n + k) * cw, i as i32 / 2 * ch);
            for y in 0..ch {
                for x in 0..cw {
                    let s = c.px[((y + 6) * art::W + x + 2) as usize];
                    let bg = (if k % 2 == 0 { 70 } else { 215 }) * (255 - s[3] as i32) / 255;
                    let mix = |v: u8| (v as i32 + bg).min(255) as u8;
                    out[((cy + y) * w + cx + x) as usize] = [mix(s[0]), mix(s[1]), mix(s[2]), 255];
                }
            }
        }
    }
    bmp(path, w, h, &out)
}

pub fn write(path: &str) -> std::io::Result<()> {
    let mut cells: Vec<(Act, f64, Costume, Accessory, bool)> = vec![];
    for c in Costume::ALL {
        cells.push((Act::Idle, 0.3, *c, Accessory::None, false));
    }
    for a in Accessory::ALL {
        cells.push((Act::Idle, 0.3, Costume::None, *a, false));
    }
    use Act::*;
    for (a, t) in [
        (Walk, 0.1), (Run, 0.2), (Jump, 0.2), (Fall, 0.2), (Umbrella, 0.5), (Land, 0.1), (Held, 0.2), (Dizzy, 0.9),
        (Climb, 0.5), (Balloon, 1.0), (Sit, 1.0), (Sleep, 3.0), (Wave, 0.2), (Love, 0.9), (Startle, 0.1), (Hop, 0.2),
        (Charge, 1.0), (Magnify, 1.0), (Trash, 1.5), (Kick, 0.3), (Dance, 1.0), (Dance, 0.3), (Flip, 0.3),
        (Guitar, 1.5), (Laptop, 1.0), (Coffee, 1.0), (Book, 1.0), (Skate, 1.0), (Fish, 5.0), (Fish, 12.3), (Broom, 1.0),
        (Barbell, 1.5), (Juggle, 1.3), (Bubbles, 2.5), (Snowman, 9.0), (Gift, 1.0), (Gift, 3.2),
        (Brew, 1.0), (Brew, 6.0), (Serve, 1.0), (Serve, 3.0), (Unbox, 1.0), (Unbox, 2.4), (Grumble, 1.0), (Pat, 1.0),
        (Stretch, 1.0), (Stretch, 3.0), (Stretch, 4.5),
        (Stalk, 0.4), (Chew, 1.0), (Sulk, 1.0), (Sulk, 2.0), (Puzzled, 0.5), (Beg, 0.3), (Munch, 0.4), (Tickle, 0.3), (Tickle, 0.4),
        (Hide, 0.1), (Hide, 4.0), (HighFive, 0.5), (Clap, 0.1), (Bow, 0.1), (Bow, 0.8),
    ] {
        cells.push((a, t, Costume::None, Accessory::None, matches!(a, Sit | Fish | Laptop)));
    }
    cells.push((Balloon, 1.0, Costume::Astronaut, Accessory::None, false));
    cells.push((Balloon, 1.0, Costume::Hero, Accessory::None, false));
    cells.push((Walk, 1.0, Costume::King, Accessory::Mustache, false));
    for (at, t) in [
        (At::Mine, 0.4), (At::Mine, 1.6), (At::Wave, 1.0), (At::Wave, 2.4), (At::Stage, 1.0), (At::Stage, 3.0),
        (At::Camp, 0.5), (At::Camp, 1.5), (At::Camp, 5.0), (At::Build, 3.0), (At::Build, 7.0), (At::Build, 11.0),
        (At::Studio, 3.0), (At::Studio, 10.0), (At::Post, 1.0), (At::Post, 2.3), (At::Post, 3.5), (At::Trail, 1.0), (At::Trail, 4.0),
    ] {
        cells.push((Place(at), t, Costume::None, Accessory::None, true));
    }
    // Character: owl by day, programmer, trusting, hiding its eyes, programmer in a costume, at a laptop.
    let first = cells.len();
    for a in [Idle, Idle, Idle, Idle, Idle, Laptop] {
        cells.push((a, 0.3, Costume::None, Accessory::None, false));
    }
    cells[first + 4].2 = Costume::Santa;
    let cols = 11;
    let rows = (cells.len() as i32 + cols - 1) / cols;
    let (cw, ch) = (76, 80);
    let (w, h) = (cols * cw, rows * ch);
    let mut out = vec![[0u8; 4]; (w * h) as usize];
    let world = World { idle: 100.0, hour: 10, ..Default::default() };
    for (i, (act, t, cos, acc, edge)) in cells.into_iter().enumerate() {
        let mut p = Pet::new(500.0, 500.0, 3.0, 9 + i as u64);
        p.auto_costume = false;
        if (first..first + 6).contains(&i) {
            let t = &mut p.character.traits;
            match i - first {
                0 => t.owl = 1.0,
                1 | 4 | 5 => t.coder = 1.0,
                2 => t.trust = 1.0,
                _ => p.character.cower = 1.0,
            }
            p.auto_costume = true;
        }
        p.act = act;
        p.costume = cos;
        p.accessory = acc;
        p.dur = 99.0;
        p.support = Some(Support::Floor);
        // Run the particles without letting physics change the pose.
        for k in 0..(t * 60.0) as i32 {
            p.t = k as f64 / 60.0;
            p.tick_particles(&world, 1.0 / 60.0);
        }
        p.t = t;
        p.clock = t;
        p.phase = 3.0;
        p.on_edge = edge;
        p.particles.retain(|q| q.kind != Kind::Bang);
        let mut c = art::pet_canvas();
        art::draw(&mut c, &p, &world);
        let (cx, cy) = ((i as i32 % cols) * cw, (i as i32 / cols) * ch);
        for y in 0..ch {
            for x in 0..cw {
                let s = c.px[((y + 24) * art::W + x + 14) as usize];
                // Dark background on the left, light on the right, to check readability.
                let bg: i32 = if x < cw / 2 { 70 } else { 225 };
                let a = 255 - s[3] as i32;
                let mix = |v: u8| (v as i32 + bg * a / 255).min(255) as u8;
                out[((cy + y) * w + cx + x) as usize] = [mix(s[0]), mix(s[1]), mix(s[2]), 255];
            }
        }
    }
    let h = h + home_rows(&mut out, w);
    bmp(path, w, h, &out)
}

/// Household: appends its rows at the bottom and returns their height.
fn home_rows(out: &mut Vec<[u8; 4]>, w: i32) -> i32 {
    use crate::art::yard::{self, HouseLook};
    use crate::home::{FlowerLook, HOUSE_DONE, Home, Season};
    let mut cells = vec![];
    let mut cell = |f: &dyn Fn(&mut Canvas)| {
        let mut c = art::pet_canvas();
        f(&mut c);
        cells.push(c);
    };
    {
        use crate::art::play::{bubble, hand, star};
        use crate::pet::play::{Food, Toy, Way};
        let mut p = Pet::new(0.0, 0.0, 3.0, 1);
        p.play.tip = (30.0, 70.0);
        for (toy, food, eaten) in [
            (Toy::Feather, Food::Cookie, 0), (Toy::Laser, Food::Cookie, 0), (Toy::Soap, Food::Cookie, 0), (Toy::Baton, Food::Cookie, 0),
            (Toy::Treat, Food::Cookie, 0), (Toy::Treat, Food::Cheese, 1), (Toy::Treat, Food::Apple, 2), (Toy::Treat, Food::Pizza, 0), (Toy::Treat, Food::Fish, 3), (Toy::Treat, Food::Fish, 0),
        ] {
            (p.play.toy, p.play.food, p.play.eaten) = (Some(toy), food, eaten);
            p.play.trail = (0..12).map(|i| (i as f64 * 8.0 - 90.0, (i as f64).sin() * 30.0, 0.0)).collect();
            cell(&|c| hand(c, &p, (0.0, 0.0)));
        }
        cell(&|c| bubble(c, 0.2));
        cell(&|c| star(c, 0.4, true));
        cell(&|c| star(c, 0.4, false));
        // Peeking out of every kind of edge.
        for way in [Way::Up, Way::Left, Way::Down, Way::Right] {
            let mut p = Pet::new(0.0, 0.0, 3.0, 1);
            (p.act, p.t, p.play.nook.way, p.costume) = (Act::Hide, 4.4, way, if way == Way::Left { Costume::Santa } else { Costume::None });
            cell(&|c| art::draw(c, &p, &World::default()));
        }
        // The score over a tall hat.
        p.play.toy = None;
        (p.costume, p.act, p.play.score) = (Costume::Wizard, Act::Hop, 128);
        cell(&|c| art::draw(c, &p, &World::default()));
    }
    for (warm, lit) in [(0.0, false), (0.4, true), (0.7, false), (0.9, true)] {
        let mut e = crate::egg::Egg::new(warm);
        (e.lit, e.t) = (lit, 1.0);
        if warm == 0.7 {
            e.step((0.0, 0.0), (0.0, 0.0), 3.0, 0.0);
            e.nudge();
        }
        cell(&|c| crate::art::egg::egg(c, &e));
    }
    for t in [0.15, 0.5] {
        cell(&|c| crate::art::egg::shards(c, t));
    }
    cell(&|c| crate::art::egg::lamp(c));
    cell(&|c| {
        // The light is taller than a cell, so it stands lower on its own canvas.
        let mut l = crate::art::egg::light_canvas();
        crate::art::egg::light(&mut l, true);
        for y in 0..l.h.min(c.h - 24) {
            for x in 0..l.w {
                c.px[((y + 24) * c.w + x + 30) as usize] = l.px[(y * l.w + x) as usize];
            }
        }
    });
    for stage in 1..=HOUSE_DONE {
        let decor = if stage < HOUSE_DONE { [None; 3] } else { [Some(19), Some(17), Some(10)] };
        cell(&|c| yard::house(c, HouseLook { stage, decor, ..Default::default() }));
    }
    cell(&|c| yard::house(c, HouseLook { stage: HOUSE_DONE, left: true, lit: true, decor: [Some(8), Some(0), None], ..Default::default() }));
    for (i, season) in [Season::Winter, Season::Spring, Season::Summer, Season::Autumn].into_iter().enumerate() {
        cell(&|c| yard::house(c, HouseLook { stage: HOUSE_DONE, season, lights: (i == 0).then_some(true), ..Default::default() }));
    }
    for (n, night, snow) in [(1, false, false), (2, true, false), (3, true, true)] {
        cell(&|c| yard::porch(c, yard::PorchLook { n, left: false, night, snow }));
    }
    for (left, tucked) in [(false, false), (true, false), (false, true)] {
        cell(&|c| yard::snail(c, crate::snail::SnailLook { left, tucked, step: false }));
    }
    for droop in 0..=2 {
        for stage in 0..=5 {
            cell(&|c| yard::flower(c, FlowerLook { stage, droop, kind: stage + droop }));
        }
    }
    let mut world = World { screens: vec![crate::world::Rect::new(0.0, 0.0, 1000.0, 500.0)], ..Default::default() };
    world.nest = Home::parse("sessions=11").nest(&world, 3.0, 0);
    let mut act = |act: Act, t: f64, catch: usize| {
        cell(&|c| {
            let mut p = Pet::new(500.0, 500.0, 3.0, 5);
            if let Some(h) = world.nest.house.filter(|_| act == Act::Home) {
                p.x = h.x;
            }
            (p.sign, p.cargo) = (act == Act::Idle, act == Act::Walk);
            p.support = Some(Support::Floor);
            (p.act, p.dur, p.chore.catch, p.on_edge) = (act, 99.0, catch, act == Act::Fish);
            for k in 0..(t * 60.0) as i32 {
                p.t = k as f64 / 60.0;
                p.tick_particles(&world, 1.0 / 60.0);
            }
            (p.t, p.clock) = (t, t);
            art::draw(c, &p, &world);
        });
    };
    for (a, t) in [
        (Act::Build, 1.1), (Act::Build, 1.4), (Act::Plant, 0.5), (Act::Plant, 2.6), (Act::Water, 0.3), (Act::Water, 2.0),
        (Act::Home, 0.2), (Act::Home, 5.0), (Act::Idle, 0.3), (Act::Walk, 0.3),
    ] {
        act(a, t, 0);
    }
    for i in 0..crate::finds::ALL.len() {
        act(if i % 2 == 0 { Act::Show } else { Act::Fish }, if i % 2 == 0 { 1.2 } else { 12.4 }, i);
    }
    let (cw, ch) = (76, 80);
    let cols = w / cw;
    let rows = (cells.len() as i32 + cols - 1) / cols;
    let from = out.len();
    out.resize(from + (w * rows * ch) as usize, [0; 4]);
    for (i, c) in cells.iter().enumerate() {
        let (cx, cy) = (i as i32 % cols * cw, i as i32 / cols * ch);
        for y in 0..ch {
            for x in 0..cw {
                let s = c.px[((y + 24) * art::W + x + 14) as usize];
                let bg = if x < cw / 2 { 70 } else { 225 } * (255 - s[3] as i32) / 255;
                let mix = |v: u8| (v as i32 + bg).min(255) as u8;
                out[from + ((cy + y) * w + cx + x) as usize] = [mix(s[0]), mix(s[1]), mix(s[2]), 255];
            }
        }
    }
    rows * ch
}
