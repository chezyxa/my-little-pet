//! Тихие звуки, синтезированные на месте: файлов нет, по умолчанию выключены.

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::NSSound;
use objc2_foundation::NSData;
use std::f64::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sfx {
    Step,
    Land,
    Squeak,
    Bubble,
    Ding,
}

const ALL: [Sfx; 5] = [Sfx::Step, Sfx::Land, Sfx::Squeak, Sfx::Bubble, Sfx::Ding];
const RATE: u32 = 22_050;

/// Отсчёты от −1 до 1.
fn wave(s: Sfx) -> Vec<f64> {
    let (len, f): (f64, fn(f64) -> f64) = match s {
        Sfx::Step => (0.05, |t| (TAU * (190.0 - 1400.0 * t) * t).sin() * (-t * 90.0).exp() * 0.5),
        Sfx::Land => (0.12, |t| (TAU * (150.0 - 500.0 * t) * t).sin() * (-t * 35.0).exp() * 0.9),
        Sfx::Squeak => (0.14, |t| (TAU * (620.0 + 1800.0 * t) * t).sin() * (t / 0.14 * std::f64::consts::PI).sin() * 0.35),
        Sfx::Bubble => (0.09, |t| (TAU * (380.0 + 3200.0 * t) * t).sin() * (t / 0.09 * std::f64::consts::PI).sin() * 0.4),
        Sfx::Ding => (1.4, |t| {
            let bell = |t: f64, f: f64| if t < 0.0 { 0.0 } else { ((TAU * f * t).sin() + 0.4 * (TAU * f * 2.76 * t).sin()) * (-t * 4.0).exp() };
            (bell(t, 880.0) + bell(t - 0.22, 1174.7)) * 0.35
        }),
    };
    let n = (len * RATE as f64) as usize;
    // Последние миллисекунды гасим, чтобы не щёлкало.
    (0..n).map(|i| f(i as f64 / RATE as f64) * ((n - i) as f64 / 60.0).min(1.0)).collect()
}

fn wav(samples: &[f64]) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut v = Vec::with_capacity(44 + bytes as usize);
    v.extend(b"RIFF");
    v.extend((36 + bytes).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(RATE.to_le_bytes());
    v.extend((RATE * 2).to_le_bytes());
    v.extend(2u16.to_le_bytes());
    v.extend(16u16.to_le_bytes());
    v.extend(b"data");
    v.extend(bytes.to_le_bytes());
    for s in samples {
        v.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    v
}

pub struct Sounds(Vec<Retained<NSSound>>);

impl Sounds {
    pub fn new() -> Option<Sounds> {
        let all: Option<Vec<_>> = ALL
            .iter()
            .map(|s| {
                let snd = NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(&wav(&wave(*s))))?;
                snd.setVolume(if *s == Sfx::Ding { 0.4 } else { 0.18 });
                Some(snd)
            })
            .collect();
        all.map(Sounds)
    }

    pub fn play(&self, s: Sfx) {
        let snd = &self.0[s as usize];
        if snd.isPlaying() {
            snd.stop();
        }
        snd.play();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_are_short_audible_and_do_not_clip() {
        for s in ALL {
            let w = wave(s);
            let peak = w.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            assert!(peak > 0.1 && peak < 1.0, "{s:?} {peak}");
            assert!(w.len() < RATE as usize * 3 / 2 && w.last().unwrap().abs() < 0.05);
        }
    }

    #[test]
    fn macos_accepts_the_format() {
        assert!(Sounds::new().is_some());
        assert!(ALL.iter().enumerate().all(|(i, s)| *s as usize == i));
    }
}
