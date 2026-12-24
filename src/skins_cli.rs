//! Costume author tools: `--check` and `--preview`. They work without windows.

use crate::art;
use crate::pet::{Accessory, Act, Costume, Pet};
use crate::sheet;
use crate::skins::{self, Skin};
use crate::world::{Support, World};
use std::io::{Error, Result};
use std::path::Path;
use std::rc::Rc;

pub fn run(args: &[String]) -> Result<()> {
    let files = args.get(2..).unwrap_or_default();
    match (args.get(1).map(String::as_str), files) {
        (Some("--check"), [_, ..]) => {
            let mut broken = 0;
            let guide = |f: &&String| Path::new(f).file_name().is_some_and(|n| skins::is_guide(&n.to_string_lossy()));
            for f in files.iter().filter(|f| !guide(f)) {
                match open(f) {
                    Ok(s) => println!("{f}: all good, costume \"{}\"", s.name),
                    Err(e) => {
                        eprintln!("{e}");
                        broken += 1;
                    }
                }
            }
            if broken > 0 { Err(Error::other(format!("files with errors: {broken}"))) } else { Ok(()) }
        }
        (Some("--preview"), [file, out]) if out.to_lowercase().ends_with(".bmp") => {
            preview(open(file).map_err(Error::other)?, out)
        }
        _ => Err(Error::other("usage: my-little-pet --check costume.txt  or  my-little-pet --preview costume.txt picture.bmp")),
    }
}

fn open(file: &str) -> std::result::Result<Skin, String> {
    let path = Path::new(file);
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    skins::read(path, true).and_then(|b| Skin::parse(&stem, &b)).map_err(|e| e.show(&name))
}

/// Poses on a dark (top) and light (bottom) background, three times larger.
fn preview(skin: Skin, out: &str) -> Result<()> {
    use Act::*;
    // Pose, time, looking left, sitting on an edge.
    let cells = [
        (Idle, 0.0, false, false),
        (Idle, 1.0, true, false),
        (Walk, 0.3, false, false),
        (Run, 0.5, true, false),
        (Jump, 0.2, false, false),
        (Land, 0.1, false, false),
        (Sit, 1.0, false, true),
        (Sleep, 3.0, false, false),
        (Dance, 0.3, false, false),
        (Climb, 0.5, false, false),
        (Fall, 0.7, true, false),
        (Laptop, 1.0, false, false),
    ];
    let (cols, cw, ch, z) = (6, 76, 72, 3);
    let rows = cells.len() as i32 / cols;
    let (w, h) = (cols * cw * z, rows * 2 * ch * z);
    let mut px = vec![[0u8; 4]; (w * h) as usize];
    let world = World { idle: 100.0, ..Default::default() };
    let skin = Rc::new(skin);
    for (i, (act, t, left, edge)) in cells.into_iter().enumerate() {
        let mut p = Pet::new(500.0, 500.0, 3.0, 1);
        p.wear_skin(skin.clone(), Accessory::None);
        p.particles.clear();
        p.act = act;
        (p.t, p.clock, p.phase) = (t, t, 3.0);
        p.facing = if left { -1.0 } else { 1.0 };
        p.support = Some(Support::Floor);
        p.on_edge = edge;
        debug_assert!(p.costume == Costume::None);
        let mut c = art::pet_canvas();
        art::draw(&mut c, &p, &world);
        for (k, bg) in [40, 235].into_iter().enumerate() {
            let (cx, cy) = (i as i32 % cols * cw, (i as i32 / cols + k as i32 * rows) * ch);
            for y in 0..ch * z {
                for x in 0..cw * z {
                    let s = c.px[((y / z + 30) * art::W + x / z + 14) as usize];
                    let mix = |v: u8| (v as i32 + bg * (255 - s[3] as i32) / 255).min(255) as u8;
                    px[((cy * z + y) * w + cx * z + x) as usize] = [mix(s[0]), mix(s[1]), mix(s[2]), 255];
                }
            }
        }
    }
    sheet::bmp(out, w, h, &px)
}
