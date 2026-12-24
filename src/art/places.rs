//! Art for the "an app is a place" scenes: poses, hats and scenery.
//! Scenery stands in front of the face (u > 0) and fits the pet's canvas.

use super::{Eyes, Pose, sq, wave};
use crate::canvas::{Canvas, color};
use crate::places::{BLOCK, BLOCKS, HIT, MAIL, Place, SWING};
use std::f64::consts::PI;

/// A translucent pixel; draw before opaque ones.
fn glow(c: &mut Canvas, u: i32, v: i32, ch: char, a: u8) {
    if let Some(k) = color(ch) {
        let m = |x: u8| (x as u16 * a as u16 / 255) as u8;
        c.set(u, v, [m(k[0]), m(k[1]), m(k[2]), a]);
    }
}

/// The pickaxe has come down on the rock.
fn struck(t: f64) -> bool {
    (HIT..HIT + 0.25).contains(&t.rem_euclid(SWING))
}

/// Looks around through a spyglass.
fn scouting(t: f64) -> bool {
    t.rem_euclid(5.0) > 2.8
}

/// How many blocks are already in place.
fn built(t: f64) -> usize {
    ((t / BLOCK) as usize).min(BLOCKS)
}

pub(super) fn pose(o: &mut Pose, pl: Place, t: f64) {
    match pl {
        Place::Mine => {
            o.arm_r = if struck(t) { 1 } else { 6 };
            o.arm_l = if struck(t) { 0 } else { 2 };
            o.squash = struck(t) as i32 * 2;
            o.look = (2, 0);
            o.eyes = Eyes::Focus;
        }
        Place::Wave => {
            o.lift = 8 + wave(t, 0.5, 1.5);
            o.arm_l = 3 + wave(t, 0.7, 2.0);
            o.arm_r = 3 - wave(t, 0.7, 2.0);
            o.look = (2, 0);
            o.eyes = Eyes::Happy;
        }
        Place::Stage => {
            o.lift = 4 + sq(t, 2.0);
            o.arm_r = 3;
            o.arm_l = if t % 4.0 > 2.0 { 6 } else { 1 + sq(t, 2.0) };
            o.mouth = sq(t, 1.5) == 1;
            o.eyes = if t % 4.0 > 2.0 { Eyes::Happy } else { Eyes::Closed };
        }
        Place::Camp => {
            // First pitches the tent, then sits by the fire.
            if t < 3.0 {
                o.look = (-2, 0);
                o.arm_l = 2 + 3 * sq(t, 2.0);
                o.arm_r = 1;
            } else {
                o.sit = 1;
                o.arm_r = 1;
                o.look = (2, 0);
                o.eyes = Eyes::Happy;
            }
        }
        Place::Build => {
            if built(t) < BLOCKS {
                let ready = t % BLOCK > 0.5;
                o.arm_l = if ready { 7 } else { 0 };
                o.arm_r = if ready { 7 } else { 3 };
                o.look = (2, 1);
            } else {
                o.arm_l = 5;
                o.arm_r = 5;
                o.lift = 3 * sq(t, 2.0);
                o.eyes = Eyes::Happy;
            }
        }
        Place::Studio => {
            o.arm_r = 3 + wave(t, 0.8, 2.0);
            o.arm_l = 1;
            o.look = (2, (t % 3.0 < 2.0) as i32);
        }
        Place::Post => {
            let sent = t % MAIL > 1.8;
            o.arm_r = if sent { 4 } else { 2 + sq(t, 2.0) };
            o.look = (2, 0);
            o.eyes = if sent { Eyes::Happy } else { Eyes::Open };
        }
        Place::Trail => {
            if scouting(t) {
                o.arm_r = 4;
                o.look = (2, 0);
            } else {
                o.arm_l = -1;
                o.arm_r = -1;
                o.look = (wave(t, 0.5, 2.0), -1);
            }
        }
    }
}

/// The scene's hat outranks the costume while it lasts.
pub(super) fn hat(c: &mut Canvas, pl: Place, o: &Pose) {
    let (b, top, s) = (o.base(), o.top(), o.wide());
    match pl {
        Place::Mine => {
            c.sprite(-10, top - 1, &[
                "......rrrrrrrr......",
                "....rrrrrrrrrrrr....",
                "...rrwrrrrrrrssss...",
                "..rrwrrrrrrrrsyyws..",
                "..rrrrrrrrrrrsyyws..",
                "..RRRRRRRRRRRssssR..",
                ".RRRRRRRRRRRRRRRRRR.",
            ]);
        }
        Place::Wave => {
            // Diving mask on the forehead and a snorkel.
            c.rect(-9 - s, top - 1, 18 + 2 * s, 2, 'd');
            c.sprite(-7, top - 1, &["..yyyyyyyyyy..", ".yccwccccwccy.", ".ycwccccwcccy.", ".yccccyyccccy.", "..yyyy..yyyy.."]);
            c.sprite(-13, top - 5, &["rr..", "yy..", "rr..", "rr..", "rr..", "rrr.", ".rrr"]);
        }
        Place::Stage => {
            // Mohawk.
            c.sprite(-7, top - 1, &[
                "......m..m....",
                "...m..mm.mm...",
                "...mm.mmmmm.m.",
                ".m.mmmmmmmmmm.",
                ".mmmmmmmmmmmm.",
                "..mmMmmMmmMmm.",
                "..MMMMMMMMMM..",
            ]);
        }
        Place::Camp => {
            c.sprite(-10, top - 1, &[
                "........www.........",
                "........www.........",
                ".....gggggggggg.....",
                "...ggggggggggggggg..",
                "..gwggwggwggwggwggg.",
                "..ggwggwggwggwggwgg.",
                ".GGgGGgGGgGGgGGgGGg.",
                ".GGgGGgGGgGGgGGgGGg.",
            ]);
        }
        Place::Build => {
            c.sprite(-11, top - 1, &[
                "........yyyyyy........",
                ".....yyywyyyywyyy.....",
                "....yyyywyyyywyyyy....",
                "...yyyyywyyyywyyyyy...",
                "...yyyyywyyyywyyyyy...",
                "...YYYYYYYYYYYYYYYYYY.",
                "...YYYYYYYYYYYYYYYYYYY",
            ]);
        }
        Place::Studio => {
            c.sprite(-12, top - 2, &[
                "........RR..............",
                ".........R..............",
                "...rrrrrrrrrrrrr........",
                ".rrrrrrrrrrrrrrrrrr.....",
                "rrrrrrrrrrrrrrrrrrrrr...",
                "rrrrrrrrrrrrrrrrrrrrr...",
                ".RRrrrrrrrrrrrrrrrRR....",
                "...RRRRRRRRRRRRRRRR.....",
            ]);
        }
        Place::Post => {
            c.sprite(-10, top - 1, &[
                "....bbbbbbbbbbbb....",
                "..bbbbbbbbbbbbbbbb..",
                "..bbbbbbbyybbbbbbb..",
                "...BBBBBByyBBBBBB...",
                "...BBBBBBBBBBBBBB...",
                ".........kkkkkkkkkk.",
            ]);
        }
        Place::Trail => {
            c.sprite(-12, top - 2, &[
                "..........tt............",
                ".......tttttttttt.......",
                ".....tttttttttttttt.....",
                "....tttttttttttttttt....",
                "....tttttttttttttttt....",
                "....nnnnnnnnnnnnnnnn....",
                "..tttttttttttttttttttt..",
                ".nnnnnnnnnnnnnnnnnnnnnn.",
            ]);
            c.rect(-9 - s, b, 18 + 2 * s, 2, 'r');
            c.rect(3, b - 2, 3, 2, 'r');
        }
    }
}

/// Water height in column u: fades out at the edges, a crest rises at the back.
fn water(u: i32, t: f64, crest: f64) -> i32 {
    let x = u as f64;
    let edge = ((36.0 - x.abs()) / 6.0).clamp(0.0, 1.0);
    let swell = 4.0 + (x * 0.28 + t * 5.0).sin() * 1.3;
    let hump = crest * (-((x + 23.0) / 8.0).powi(2)).exp();
    ((swell + hump) * edge).round() as i32
}

fn sea(c: &mut Canvas, t: f64, crest: f64) {
    for u in -36..36 {
        let h = water(u, t, crest);
        for v in 0..h {
            let ch = match h - v {
                1 => 'w',
                2 => 'c',
                // Slanted glints run along the wave.
                d if d > 3 && (u + v * 2 + (t * 9.0) as i32).rem_euclid(13) < 2 => 'c',
                _ if v < h / 3 => 'B',
                _ => 'b',
            };
            c.rect(u, v, 1, 1, ch);
        }
    }
}

/// What is on the easel: a self-portrait at sunset.
const PICTURE: [&str; 11] = [
    "ccccccccccccyycc",
    "ccwwccccccyyyyyc",
    "cwwwwcccccyyyyyc",
    "ccccccccccccyycc",
    "ccccooooooocccbc",
    "ccccokoookocccbb",
    "bbccokoookobbbbb",
    "bboooooooooooggg",
    "gggggooooooogggg",
    "gggggogogogogggg",
    "GGGGGGGGGGGGGGGG",
];

const BLOCK_AT: [(i32, i32, char, char); BLOCKS] =
    [(15, 0, 'b', 'B'), (26, 0, 'g', 'G'), (15, 9, 'r', 'R'), (26, 9, 'p', 'P'), (20, 18, 'b', 'B')];

fn block(c: &mut Canvas, i: usize, u: i32, v: i32) {
    let (_, _, a, d) = BLOCK_AT[i];
    c.rect(u, v, 10, 8, a);
    c.rect(u, v, 10, 1, d);
    c.rect(u + 9, v, 1, 8, d);
    for k in [2, 6] {
        c.rect(u + k, v + 8, 2, 1, a);
    }
    let sign: &[&str] = match i {
        0 | 3 => &["..w", ".w.", "w..", ".w.", "..w"],
        1 | 4 => &["w..", ".w.", "..w", ".w.", "w.."],
        _ => &["..w", "..w", ".w.", "w..", "w.."],
    };
    c.sprite(u + 3, v + 2, sign);
}

/// Everything behind the body.
pub(super) fn back(c: &mut Canvas, pl: Place, o: &Pose, t: f64) {
    let top = o.top();
    match pl {
        Place::Mine => {
            // Lamp beam.
            for i in 0..26 {
                let half = 1 + i / 4;
                for v in -half..=half {
                    glow(c, 8 + i, top + 2 - i / 3 + v, 'y', (95 - i * 3) as u8);
                }
            }
            c.sprite(17, 0, &[
                "......SSSS........",
                "....SSssssSS......",
                "...SssscssssSS....",
                "..SssscwcssssSS...",
                "..SsssscsssssSSS..",
                ".SssssssssyysSSS..",
                ".SsyyssssyywySSSS.",
                "SsywyyssssyysSSSS.",
                "SssyysssSssssSSSS.",
                "SsssssSSsspsssSSSS",
                "SSsssSssspwpsSSSSS",
                "SSSSSSSSSSpSSSSSSS",
            ]);
        }
        Place::Wave => sea(c, t, 15.0),
        Place::Stage => {
            // Spotlight beams sway and change colour.
            for (i, u0) in [-25, 25].into_iter().enumerate() {
                let ch = ['m', 'c', 'y'][((t * 0.8) as usize + i) % 3];
                let aim = wave(t, 0.35, 9.0) * if i == 0 { 1 } else { -1 };
                for v in 3..40 {
                    let k = (40 - v) as f64 / 37.0;
                    let mid = u0 as f64 + (aim - u0) as f64 * k;
                    let half = 1.5 + k * 9.0;
                    for u in (mid - half) as i32..=(mid + half) as i32 {
                        glow(c, u, v, ch, 75);
                    }
                }
            }
            for u in [-32, 30] {
                c.rect(u, 0, 2, 45, 'S');
            }
            c.rect(-32, 43, 64, 1, 's');
            c.rect(-32, 45, 64, 1, 's');
            for u in -15..=15 {
                c.rect(u * 2, 44, 1, 1, 'S');
            }
            for (i, u0) in [-25, 25].into_iter().enumerate() {
                let ch = ['m', 'c', 'y'][((t * 0.8) as usize + i) % 3];
                c.rect(u0 - 3, 39, 6, 4, 'd');
                c.rect(u0 - 2, 38, 4, 1, ch);
            }
        }
        Place::Camp => {
            // Tent: bundle, frame, finished.
            if t < 0.8 {
                c.sprite(-34, 0, &["..bbbbbbbbbbbbb..", ".bbbybbbbbbbybbb.", ".BBBYBBBBBBBYBBB."]);
            } else if t < 1.8 {
                c.line(-37, 0, -26, 12, 'n');
                c.line(-15, 0, -26, 12, 'n');
                for i in 0..5 {
                    c.rect(-36 + i, i, 20 - 2 * i, 1, if i < 2 { 'B' } else { 'b' });
                }
            } else {
                for v in 0..20 {
                    let half = (20 - v) * 13 / 20;
                    c.rect(-26 - half, v, half * 2 + 1, 1, 'b');
                    c.rect(-26 - half, v, 2, 1, 'c');
                    // Entrance with the flap folded back.
                    let door = ((13 - v) / 2).max(0);
                    c.rect(-26 - door, v, door * 2 + 1, 1, 'B');
                    c.rect(-26 - door, v, door.min(2), 1, 'y');
                }
                c.line(-26, 20, -26, 24, 'n');
                c.sprite(-25, 21 + sq(t, 1.2), &["rrr..", "rrrrr", "rrr.."]);
            }
            if t >= 3.0 {
                for v in -2i32..18 {
                    for u in 9i32..34 {
                        let d = (((u - 21) as f64).powi(2) + ((v - 6) as f64).powi(2)).sqrt();
                        if d < 11.0 + sq(t, 3.0) as f64 {
                            glow(c, u, v, 'y', 60);
                        }
                    }
                }
            }
        }
        Place::Build => {
            for (i, (u, v, ..)) in BLOCK_AT.into_iter().enumerate().take(built(t)) {
                block(c, i, u, v);
            }
            if built(t) == BLOCKS {
                c.rect(25, 27, 1, 9, 'n');
                c.sprite(26, 31 + sq(t, 1.5), &["yyyy..", "yyyyyy", "yyyyyy", "yyyy.."]);
            }
        }
        Place::Studio => {
            c.line(17, 0, 23, 27, 'n');
            c.line(34, 0, 28, 27, 'n');
            c.rect(25, 3, 2, 25, 'N');
            c.rect(15, 6, 21, 2, 'n');
            c.rect(16, 8, 20, 15, 'N');
            c.rect(17, 9, 18, 13, 'w');
            // The picture appears from top to bottom.
            let done = (t / 9.0 * (11 * 16) as f64) as usize;
            for (j, row) in PICTURE.iter().enumerate() {
                let n = done.saturating_sub(j * 16).min(16);
                c.sprite(18, 20 - j as i32, &[&row[..n]]);
            }
        }
        Place::Post => {
            // Mailbox; the flag goes up when a letter is inside.
            c.rect(27, 0, 3, 10, 'n');
            c.sprite(22, 9, &[
                "...rrrrrrr...",
                ".rrrrrrrrrrr.",
                ".rrrrrrrrrrrr",
                "rrrrrrrrrrrrr",
                "rkkkkkkrrrrrr",
                "rrrrrrrrrrrrr",
                "rrwwwwwrrrrrr",
                "rrwrrrwrrrrrR",
                "rrwwwwwrrrrRR",
                "RRRRRRRRRRRRR",
            ]);
            if t % MAIL < 0.9 && t > MAIL {
                c.rect(33, 16, 1, 8, 'y');
                c.rect(34, 21, 3, 3, 'y');
            } else {
                c.rect(33, 15, 5, 1, 'y');
            }
        }
        Place::Trail => {
            // Signpost at a fork.
            c.rect(25, 0, 2, 25, 'n');
            c.rect(26, 0, 1, 25, 'N');
            c.sprite(18, 17, &["ttttttttttttttt..", "tNtNNNtNNtNNtttt.", "tttttttttttttttt.", "ttttttttttttttt.."]);
            c.sprite(16, 10, &["...tttttttttttt", ".tttNNtNtNNNtNt", ".tttttttttttttt", "...tttttttttttt"]);
            c.sprite(21, 0, &["g..g......", "gg.g...g.g", ".ggg..ggg."]);
        }
    }
}

/// Props in the hands and in front of the body.
pub(super) fn front(c: &mut Canvas, pl: Place, o: &Pose, t: f64) {
    let (b, top) = (o.base(), o.top());
    let (hu, hv) = o.hand(true);
    let (lu, lv) = o.hand(false);
    match pl {
        Place::Mine => {
            if struck(t) {
                c.line(hu + 1, hv + 1, hu + 8, hv + 3, 'n');
                c.line(hu + 1, hv, hu + 8, hv + 2, 'N');
                c.sprite(hu + 5, hv - 2, &["www...", ".www..", "..sss.", "..ssS.", "...sS.", "...sS.", "..ssS.", "..sss.", ".www..", "www..."]);
            } else {
                c.line(hu + 1, hv, hu + 4, hv + 10, 'n');
                c.line(hu + 2, hv, hu + 5, hv + 10, 'N');
                c.sprite(hu - 3, hv + 7, &["..sssssss....", ".sssssssssss.", "wsS.....SSsss", "w..........sw", "............w"]);
            }
            c.rect(hu, hv, 3, 3, 'q');
        }
        Place::Wave => {
            // The board and the near water covering its bottom.
            c.sprite(-15, o.lift - 3, &["...........................yyy", "yyyyyyyyrryyyyyyyyyyyyyyyyyyy.", ".YYYYYYYrrYYYYYYYYYYYYYYYYY..."]);
            sea(c, t + 1.0, 0.0);
        }
        Place::Stage => {
            c.rect(-34, 0, 68, 4, 'R');
            c.rect(-34, 3, 68, 1, 'r');
            for i in 0..11 {
                let on = (i + (t * 4.0) as i32) % 2 == 0;
                c.rect(-31 + i * 6, 1, 2, 1, if on { 'y' } else { 'Y' });
            }
            // Microphone on a stand.
            c.rect(12, 4, 7, 1, 'S');
            c.rect(15, 4, 1, 12, 's');
            c.line(15, 15, 13, 17, 's');
            c.sprite(10, 16, &[".SS.", "SsSS", "SSsS", ".SS."]);
        }
        Place::Camp if t >= 3.0 => {
            c.line(16, 0, 27, 3, 'n');
            c.line(27, 0, 16, 3, 'N');
            let fire: &[&str] = match (t * 6.0) as i32 % 3 {
                0 => &["....r....", "...rr.r..", ".r.rrrr..", ".rrryrrr.", "rrryyyrr.", "rryywyyrr", ".ryywwyr."],
                1 => &["...r.....", "..rr...r.", "..rrrr.r.", ".rryyrrr.", ".rryyyyrr", "rryywwyrr", ".ryywwyr."],
                _ => &[".....r...", ".r..rr...", ".rr.rrr..", "rrrryyrr.", "rryyyyrr.", "rryywyyrr", ".ryywwyr."],
            };
            c.sprite(17, 3, fire);
            // Marshmallow on a stick.
            c.line(hu + 1, hv + 1, hu + 9, hv + 7, 'n');
            c.sprite(hu + 8, hv + 6, &["www", "wtw", "ttt"]);
            c.rect(hu, hv, 3, 3, 'q');
        }
        Place::Build => {
            let i = built(t);
            if i < BLOCKS && t % BLOCK > 0.5 {
                // Carries the next block above the hard hat.
                block(c, i, -5, top + 6);
                c.line(lu + 1, lv + 2, -6, top + 7, 'o');
                c.line(hu + 1, hv + 2, 5, top + 7, 'o');
            }
        }
        Place::Studio => {
            c.line(hu + 1, hv + 1, hu + 6, hv + 3, 'n');
            let ink = ['r', 'b', 'g', 'y'][(t * 0.7) as usize % 4];
            c.rect(hu + 6, hv + 3, 2, 2, ink);
            c.rect(hu, hv, 3, 3, 'q');
            c.sprite(lu - 5, lv - 2, &["..tttttt.", ".trrtbbtt", "ttttttttt", "tggtyyt..", ".tttttt.."]);
            c.rect(lu + 1, lv - 1, 3, 3, 'q');
        }
        Place::Post => {
            // Shoulder bag.
            c.line(8, b + 4, -8, b + 1, 'N');
            c.line(8, b + 3, -8, b, 'N');
            c.sprite(-17, b - 3, &["..wwwww....", ".nnwwwwnnn.", "nnnnnnnnnnn", "nNNNNNNNNNn", "nnnnnyynnnn", "nnnnnyynnnn", "nnnnnnnnnnn", ".NNNNNNNNN."]);
            // The letter is in hand, then flies into the mailbox.
            let k = ((t % MAIL - 1.8) / 1.0).clamp(0.0, 1.0);
            if k < 1.0 {
                let u = hu + (k * 8.0) as i32;
                let v = hv + 1 + ((k * PI).sin() * 7.0) as i32 + (k * (15 - hv) as f64) as i32;
                c.sprite(u, v, &["wwwwwwwww", "wSwwwwwSw", "wwSwwwSww", "wwwSrSwww", "wwwwwwwww", "sssssssss"]);
            }
            c.rect(hu, hv, 3, 3, 'q');
        }
        Place::Trail => {
            if scouting(t) {
                let v = top - 6;
                c.sprite(4 + o.look.0, v, &["......yyyy", "kYYYYnyccy", "kYYYYnyccy", "......yyyy"]);
                c.rect(hu, v - 2, 3, 3, 'q');
                c.rect(lu - 3, lv - 1, 5, 7, 't');
                c.rect(lu - 3, lv - 1, 1, 7, 'n');
            } else {
                c.sprite(-11, b - 3, &[
                    "tttttt.tttttttt.tttttt",
                    "tggttttttttttttttrtrtt",
                    "tgggtttrrttrrttttttrtt",
                    "tttttrtttttttttrttrtrt",
                    "ttrrttttbbbttttttttttt",
                    "ttttttttbbbbbttttttggt",
                    "tttttttttbbbbbttttgggt",
                    "nnnnnn.nnnnnnnn.nnnnnn",
                ]);
                c.rect(-13, b, 3, 3, 'q');
                c.rect(10, b, 3, 3, 'q');
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::art;
    use crate::pet::{Act, Pet};
    use crate::places::Place;
    use crate::world::World;

    /// No scene frame touches the canvas edge, and the body is always visible.
    #[test]
    fn scenes_fit_the_canvas() {
        let mut c = art::pet_canvas();
        for pl in Place::ALL {
            for facing in [1.0, -1.0] {
                let mut p = Pet::new(0.0, 0.0, 3.0, 1);
                p.act = Act::Place(pl);
                p.facing = facing;
                for i in 0..(pl.duration() * 12.0) as i32 {
                    p.t = i as f64 / 12.0;
                    p.clock = p.t;
                    art::draw(&mut c, &p, &World::default());
                    for x in 0..art::W {
                        for y in 0..art::H {
                            let edge = x == 0 || y == 0 || x == art::W - 1 || y == art::H - 1;
                            assert!(!edge || c.px[(y * art::W + x) as usize][3] == 0, "{pl:?} t={} ({x}, {y})", p.t);
                        }
                    }
                    let body = c.px.iter().filter(|q| **q == [0xd9, 0x77, 0x57, 255]).count();
                    assert!(body > 40, "{pl:?} t={}: body is covered ({body})", p.t);
                }
            }
        }
    }
}
