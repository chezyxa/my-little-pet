//! Tea, parcel, stretching and other newer poses; the sign board and seasonal particles.

use super::{Eyes, Pose, sq, wave};
use crate::bits::Bit;
use crate::canvas::Canvas;
use crate::pet::{Act, Pet};

pub(super) fn pose(a: Act, o: &mut Pose, t: f64) {
    match a {
        Act::Brew => {
            o.look = (2, -1);
            o.arm_r = if t < 1.2 { 4 - sq(t, 3.0) } else { 0 };
            o.eyes = if t > 5.5 { Eyes::Happy } else { Eyes::Open };
            o.squash = sq(t, 0.8);
        }
        Act::Serve => {
            o.arm_r = 2 + sq(t, 1.2);
            o.arm_l = if (t % 6.0) < 2.0 { 5 + 2 * sq(t, 3.0) } else { 0 };
            o.eyes = Eyes::Happy;
            o.mouth = (t % 6.0) < 2.0;
        }
        Act::Unbox => {
            o.look = (2, -1);
            if t < 1.6 {
                o.arm_r = 2 * sq(t, 4.0);
                o.eyes = Eyes::Focus;
            } else {
                (o.arm_l, o.arm_r) = (5 + sq(t, 4.0), 6 - sq(t, 4.0));
                o.lift = 2 * sq(t, 3.0);
                o.eyes = Eyes::Happy;
            }
        }
        Act::Grumble => {
            o.eyes = Eyes::Focus;
            o.arm_l = -1;
            o.arm_r = 3 + 3 * sq(t, 4.0);
            o.squash = sq(t, 2.0);
            o.look = (wave(t, 1.0, 1.0), 0);
        }
        Act::Pat => {
            o.look = (2, -2);
            o.arm_r = -2 + sq(t, 2.0);
            o.squash = 1;
            o.eyes = Eyes::Happy;
        }
        // Yawns, stretches up, then sideways.
        _ => {
            o.eyes = Eyes::Closed;
            if t < 2.0 {
                o.mouth = true;
                o.arm_r = 5;
                o.squash = 1;
            } else if t < 3.8 {
                (o.arm_l, o.arm_r) = (8, 8);
                o.lift = 2;
            } else {
                let k = sq(t, 0.9);
                (o.arm_l, o.arm_r) = (1 + 6 * k, 7 - 6 * k);
                o.squash = 1;
                o.eyes = Eyes::Happy;
            }
        }
    }
}

const BOX: [&str; 8] = ["nnnnnttnnnnn", "nttttwwttttn", "nttttwwttttn", "ntttttttkttn", "nttttttkkktn", "ntttttttkttn", "nttttttttttn", "nnnnnnnnnnnn"];

pub(super) fn front(c: &mut Canvas, a: Act, o: &Pose, t: f64) {
    let (hu, hv) = o.hand(true);
    match a {
        Act::Brew => {
            // Burner and kettle; the lid bounces once it boils.
            c.sprite(14, 0, &[".S......S.", ".SSSSSSSS.", "..k....k..", ".kk....kk."]);
            c.rect(18, 1, 2, 1 + sq(t, 7.0), 'y');
            c.rect(17, 1, 1, 1, 'r');
            c.rect(20, 1, 1, 1, 'r');
            c.sprite(12, 4, &["...bbbbbb...", "b.bbwbbbbb.b", "bbbbbbbbbb.b", ".bbbbbbbbbb.", "..BBBBBBBB.."]);
            let lid = if t > 4.0 { sq(t, 5.0) } else { 0 };
            c.sprite(16, 9 + lid, &[".kk.", "bbbb"]);
        }
        Act::Serve => {
            c.sprite(hu, hv, &["..wwwwwwww..", "..wnnnnnnwww", "..wwwwwwww.w", "..wwwrrwwwww", "..wwwwwwww..", "ssssssssssss"]);
            c.rect(hu, hv - 1, 3, 3, 'q');
        }
        Act::Unbox => {
            c.sprite(10, 0, &BOX);
            if t >= 1.6 {
                // Open flaps and something shiny.
                c.rect(11, 7, 10, 1, 'k');
                c.line(10, 8, 7, 10, 'n');
                c.line(21, 8, 24, 10, 'n');
                c.sprite(13, 8 + sq(t, 3.0), &["..y..", ".yyy.", "yywyy"]);
            }
        }
        _ => {}
    }
}

/// The box carried overhead on the way.
pub(super) fn cargo(c: &mut Canvas, o: &Pose) {
    c.sprite(-6, o.top() + 1, &BOX);
    for u in [-9, 6] {
        c.rect(u, o.top(), 3, 3, 'q');
    }
}

/// Whether the sign suits this pose.
pub fn sign_up(p: &Pet) -> bool {
    // Some scenes need the space above the head or turn the pet upside down.
    let busy = matches!(p.act, Act::Bit(Bit::Kite | Bit::RainCloud | Bit::PaperPlane | Bit::Sheep | Bit::Handstand | Bit::Pogo | Bit::LowBattery))
        || matches!(p.act, Act::Bit(b) if crate::bits::GAMES.contains(&b));
    p.support.is_some() && !busy && p.badge().is_none() && !matches!(p.act, Act::Tickle | Act::Hide | Act::Puzzled) && !matches!(p.act, Act::Flip | Act::Dizzy | Act::Skate | Act::Run) && !p.cargo
}

/// Bottom edge of the board above the feet.
pub const POLE: i32 = 33;

/// The pole behind the pet; the board is a separate window.
pub fn pole(c: &mut Canvas) {
    c.rect(-1, 6, 2, POLE - 6, 'n');
}

/// Wooden board behind the text.
pub fn board(w: i32, h: i32) -> Canvas {
    let mut c = Canvas::new(w, h, 0, h);
    c.rect(1, 1, w - 2, h - 2, 'n');
    c.rect(2, 2, w - 4, h - 4, 'w');
    for u in [3, w - 4] {
        for v in [3, h - 4] {
            c.rect(u, v, 1, 1, 'S');
        }
    }
    c.outline();
    c
}

pub fn leaf(i: u8, turned: bool) -> [&'static str; 3] {
    match (i % 3, turned) {
        (0, false) => [".rr", "rrr", "R.."],
        (0, true) => ["rr.", "rrr", "..R"],
        (1, false) => [".yy", "yyy", "Y.."],
        (1, true) => ["yy.", "yyy", "..Y"],
        (_, false) => [".oo", "ooo", "O.."],
        (_, true) => ["oo.", "ooo", "..O"],
    }
}
