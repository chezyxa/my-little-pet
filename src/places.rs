//! Apps as places: a mine in the terminal, a wave in the browser, a hike in the calendar.
//! Only the mapping, cache and particles are here; the art is in `art/places.rs`.

use crate::pet::{Kind, Rng};
use crate::world::{Support, World};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// Terminal: a miner with a pickaxe.
    Mine,
    /// Browser: a board and a wave.
    Wave,
    /// Music: a stage with spotlights.
    Stage,
    /// Calendar: a tent and a campfire.
    Camp,
    /// Code editor: building with blocks.
    Build,
    /// Graphics: an easel and a beret.
    Studio,
    /// Mail and messengers: a postman.
    Post,
    /// Finder: a traveller with a map.
    Trail,
}

/// A key matches the identifier itself and its continuations after a dot or hyphen.
const APPS: &[(Place, &[&str])] = &[
    (Place::Mine, &[
        "com.apple.Terminal", "com.googlecode.iterm2", "dev.warp", "com.mitchellh.ghostty", "net.kovidgoyal.kitty",
        "org.alacritty", "io.alacritty", "com.github.wez.wezterm", "co.zeit.hyper", "org.tabby",
    ]),
    (Place::Wave, &[
        "com.apple.Safari", "com.apple.SafariTechnologyPreview", "com.google.Chrome", "org.chromium.Chromium",
        "org.mozilla.firefox", "org.mozilla.firefoxdeveloperedition", "org.mozilla.nightly", "company.thebrowser",
        "com.microsoft.edgemac", "com.brave.Browser", "ru.yandex.desktop.yandex-browser", "com.operasoftware.Opera",
        "com.vivaldi.Vivaldi", "app.zen-browser", "com.duckduckgo.macos.browser", "com.kagi.kagimacOS",
    ]),
    (Place::Stage, &[
        "com.apple.Music", "com.spotify.client", "ru.yandex.desktop.music", "com.tidal.desktop",
        "com.apple.garageband10", "com.apple.logic10",
    ]),
    (Place::Camp, &["com.apple.iCal", "com.flexibits.fantastical2", "com.busymac.busycal3", "com.cron.electron"]),
    (Place::Build, &[
        "com.microsoft.VSCode", "com.microsoft.VSCodeInsiders", "com.vscodium", "com.todesktop.230313mzl4w4u92",
        "com.exafunction.windsurf", "dev.zed", "com.apple.dt.Xcode", "com.sublimetext", "com.jetbrains",
        "com.google.android.studio", "com.panic.Nova", "com.barebones.bbedit", "com.macromates.TextMate", "org.vim.MacVim",
    ]),
    (Place::Studio, &[
        "com.figma.Desktop", "com.bohemiancoding.sketch3", "com.adobe.Photoshop", "com.adobe.illustrator",
        "com.adobe.InDesign", "com.pixelmatorteam.pixelmator", "com.seriflabs", "org.blenderfoundation.blender",
        "com.apple.freeform", "com.canva", "org.gimp", "org.kde.krita",
    ]),
    (Place::Post, &[
        "com.apple.mail", "com.apple.MobileSMS", "ru.keepcoder.Telegram", "org.telegram.desktop", "com.tdesktop.Telegram",
        "net.whatsapp.WhatsApp", "com.tinyspeck.slackmacgap", "com.hnc.Discord", "com.microsoft.Outlook",
        "com.microsoft.teams2", "com.readdle", "org.whispersystems.signal-desktop", "com.viber.osx",
    ]),
    (Place::Trail, &["com.apple.finder", "com.binarynights.ForkLift"]),
];

impl Place {
    #[cfg(test)]
    pub const ALL: [Place; 8] = [
        Place::Mine, Place::Wave, Place::Stage, Place::Camp, Place::Build, Place::Studio, Place::Post, Place::Trail,
    ];

    pub fn of(bundle: &str) -> Option<Place> {
        let fits = |key: &str| {
            bundle.get(..key.len()).is_some_and(|head| head.eq_ignore_ascii_case(key))
                && matches!(bundle.as_bytes().get(key.len()), None | Some(b'.' | b'-'))
        };
        APPS.iter().find(|(_, keys)| keys.iter().any(|k| fits(k))).map(|a| a.0)
    }

    /// The place underfoot: the window's app, or the active app on the floor and Dock.
    pub fn under(on: Option<Support>, w: &World) -> Option<Place> {
        match on? {
            Support::Window(id) => w.places.get(w.window(id)?.pid),
            Support::Floor | Support::Dock => w.front_place,
        }
    }

    pub fn duration(self) -> f64 {
        match self {
            Place::Camp | Place::Build | Place::Studio => 14.0,
            _ => 10.0,
        }
    }
}

/// How many polls in a row to wait for the name of an app that has just started.
const TRIES: u8 = 20;

/// App places by pid. The system is asked once per app.
#[derive(Default, Clone)]
pub struct Places(HashMap<i32, (Option<Place>, u8)>);

impl Places {
    pub fn get(&self, pid: i32) -> Option<Place> {
        self.0.get(&pid)?.0
    }

    /// Keep only these apps and look up new ones.
    pub fn sync(&mut self, pids: &[i32], bundle: impl Fn(i32) -> Option<String>) {
        self.0.retain(|pid, _| pids.contains(pid));
        for &pid in pids {
            let e = self.0.entry(pid).or_insert((None, TRIES));
            if e.1 > 0 {
                *e = match bundle(pid) {
                    Some(b) => (Place::of(&b), 0),
                    None => (None, e.1 - 1),
                };
            }
        }
    }
}

/// The pickaxe swing period and the moment it touches the rock.
pub const SWING: f64 = 1.0;
pub const HIT: f64 = 0.5;
/// A letter flies into the mailbox once every this many seconds.
pub const MAIL: f64 = 3.0;
/// A block is placed once every this many seconds.
pub const BLOCK: f64 = 2.0;
pub const BLOCKS: usize = 5;

/// A particle: kind, place relative to the feet, velocity, lifetime.
pub type Bit = (Kind, f64, f64, f64, f64, f64);

/// Scene particles and the pause before the next ones.
pub fn emit(pl: Place, t: f64, rng: &mut Rng) -> (f64, Vec<Bit>) {
    // How much is left until the next moment `at` in the `every` cycle.
    let until = |every: f64, at: f64| (at - t).rem_euclid(every).max(0.02);
    let r = rng.range(-1.0, 1.0);
    match pl {
        Place::Mine => {
            let since = (t - HIT).rem_euclid(SWING);
            if t < HIT || since > 0.2 {
                return (until(SWING, HIT), vec![]);
            }
            let mut bits = vec![(Kind::Dust, 18.0, 6.0, -20.0, -12.0, 0.5)];
            for _ in 0..3 {
                bits.push((Kind::Spark, 18.0, 9.0, rng.range(-90.0, 20.0), rng.range(-120.0, -40.0), 0.5));
            }
            for c in [1, 5] {
                // Ore shards: gold and diamonds.
                bits.push((Kind::Confetti(c), 19.0, 9.0, rng.range(-80.0, 50.0), rng.range(-170.0, -90.0), 0.9));
            }
            (until(SWING, HIT).max(0.25), bits)
        }
        Place::Wave => {
            let u = rng.range(-30.0, -16.0);
            (0.2, vec![(Kind::Confetti(5), u, 14.0, 30.0 + r * 30.0, -80.0 + r * 30.0, 0.7)])
        }
        Place::Stage => (0.45, vec![(Kind::Note, 14.0 * r, 20.0, r * 18.0, -26.0, 1.5)]),
        Place::Camp if t > 3.2 => {
            let kind = if r > 0.0 { Kind::Steam } else { Kind::Star };
            (0.35, vec![(kind, 21.0 + r * 2.0, 11.0, r * 6.0, -30.0, 1.1)])
        }
        Place::Build => {
            let k = t / BLOCK;
            let set = k >= 1.0 && k as usize <= BLOCKS && k.fract() < 0.15;
            let bits = if set { vec![(Kind::Dust, 15.0, 1.0, -26.0, -12.0, 0.5), (Kind::Star, 25.0, 12.0, r * 40.0, -50.0, 0.6)] } else { vec![] };
            (until(BLOCK, 0.0).max(0.35), bits)
        }
        Place::Studio => {
            let c = rng.range(0.0, 6.0) as u8;
            (0.9, vec![(Kind::Confetti(c), 14.0, 10.0, r * 20.0, -40.0, 0.6)])
        }
        Place::Post => {
            let since = t.rem_euclid(MAIL);
            let bits = if t > MAIL && since < 0.3 { vec![(Kind::Heart, 27.0, 21.0, 4.0 * r, -24.0, 1.3)] } else { vec![] };
            (until(MAIL, 0.0).max(0.35), bits)
        }
        _ => (0.3, vec![]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Rect, Win};
    use std::cell::Cell;

    #[test]
    fn bundle_ids_map_to_places() {
        for (id, want) in [
            ("com.apple.Terminal", Some(Place::Mine)),
            ("dev.warp.Warp-Stable", Some(Place::Mine)),
            ("com.google.Chrome.canary", Some(Place::Wave)),
            ("company.thebrowser.Browser", Some(Place::Wave)),
            ("ru.yandex.desktop.yandex-browser", Some(Place::Wave)),
            ("ru.yandex.desktop.music", Some(Place::Stage)),
            ("com.apple.ical", Some(Place::Camp)),
            ("com.jetbrains.rustrover", Some(Place::Build)),
            ("com.microsoft.VSCodeInsiders", Some(Place::Build)),
            ("com.figma.Desktop", Some(Place::Studio)),
            ("ru.keepcoder.Telegram", Some(Place::Post)),
            ("com.apple.finder", Some(Place::Trail)),
            // A similar beginning does not make it the same app.
            ("com.apple.MusicMaker", None),
            ("com.apple", None),
            ("", None),
            ("app.mäil", None),
        ] {
            assert_eq!(Place::of(id), want, "{id}");
        }
    }

    #[test]
    fn every_place_has_apps_and_no_key_repeats() {
        for p in Place::ALL {
            assert!(APPS.iter().any(|a| a.0 == p && !a.1.is_empty()), "{p:?}");
        }
        for (p, keys) in APPS {
            for k in *keys {
                assert_eq!(Place::of(k), Some(*p), "{k}");
            }
        }
    }

    #[test]
    fn cache_asks_once_and_forgets_dead() {
        let asked = Cell::new(0);
        let ask = |pid: i32| {
            asked.set(asked.get() + 1);
            Some(if pid == 1 { "com.apple.Terminal" } else { "com.example.other" }.to_string())
        };
        let mut c = Places::default();
        for _ in 0..50 {
            c.sync(&[1, 2, 1], ask);
        }
        assert_eq!(asked.get(), 2);
        assert_eq!((c.get(1), c.get(2), c.get(3)), (Some(Place::Mine), None, None));
        c.sync(&[2], ask);
        assert_eq!(c.0.len(), 1);
        // The same pid may have gone to another app.
        c.sync(&[1], |_| Some("com.apple.Safari".into()));
        assert_eq!(c.get(1), Some(Place::Wave));
    }

    #[test]
    fn cache_retries_nameless_apps_only_for_a_while() {
        let asked = Cell::new(0);
        let mut c = Places::default();
        for _ in 0..100 {
            c.sync(&[7], |_| {
                asked.set(asked.get() + 1);
                None
            });
        }
        assert_eq!(asked.get(), TRIES as i32);
        let mut c = Places::default();
        c.sync(&[7], |_| None);
        c.sync(&[7], |_| Some("com.apple.mail".into()));
        assert_eq!(c.get(7), Some(Place::Post));
    }

    #[test]
    fn window_wins_over_front_app() {
        let mut w = World {
            windows: vec![Win { id: 5, pid: 1, rect: Rect::default() }, Win { id: 6, pid: 2, rect: Rect::default() }],
            front_place: Some(Place::Trail),
            ..Default::default()
        };
        w.places.sync(&[1, 2], |p| (p == 1).then(|| "com.apple.Terminal".into()));
        assert_eq!(Place::under(Some(Support::Window(5)), &w), Some(Place::Mine));
        assert_eq!(Place::under(Some(Support::Window(6)), &w), None);
        assert_eq!(Place::under(Some(Support::Dock), &w), Some(Place::Trail));
        assert_eq!(Place::under(None, &w), None);
    }

    /// Particles do not pour out in a flood at any frame rate.
    #[test]
    fn particles_stay_sparse() {
        for pl in Place::ALL {
            for fps in [15.0, 60.0] {
                let (mut t, mut wait, mut n) = (0.0, 0.0, 0);
                let mut rng = Rng::new(3);
                while t < pl.duration() {
                    wait -= 1.0 / fps;
                    if wait <= 0.0 {
                        let (next, bits) = emit(pl, t, &mut rng);
                        assert!(next > 0.0);
                        wait = next;
                        n += bits.len();
                    }
                    t += 1.0 / fps;
                }
                assert!(n <= 90, "{pl:?}: {n}");
                assert!(n > 0 || pl == Place::Trail, "{pl:?} has no particles at {fps}");
            }
        }
    }
}
