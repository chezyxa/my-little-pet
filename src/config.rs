//! Settings: a simple "key=value" file.

use crate::pet::{Accessory, Costume, Pep};
use std::path::PathBuf;

pub struct Config {
    pub auto: bool,
    pub costume: Costume,
    pub accessory: Accessory,
    pub scale: f64,
    pub surf: bool,
    /// Costume from a file: name without extension; empty means none.
    pub skin: String,
    /// Guests from the local network: opt-in only.
    pub guests: bool,
    pub pep: Pep,
    pub sounds: bool,
    /// Remind to take breaks.
    pub remind: bool,
    /// Go quiet while the microphone is in use.
    pub auto_quiet: bool,
    /// Unix seconds; 0 means none.
    pub quiet_until: i64,
    pub tea_at: i64,
    /// Sign text; empty means none.
    pub note: String,
}

impl Default for Config {
    fn default() -> Self {
        Config { auto: true, costume: Costume::None, accessory: Accessory::None, scale: 3.0, surf: false, skin: String::new(), guests: false, pep: Pep::Normal, sounds: false, remind: true, auto_quiet: true, quiet_until: 0, tea_at: 0, note: String::new() }
    }
}

pub fn dir() -> PathBuf {
    let home = std::env::var_os("HOME").map_or_else(std::env::temp_dir, PathBuf::from);
    home.join("Library/Application Support/My little pet")
}

impl Config {
    pub fn load() -> Self {
        Self::parse(&std::fs::read_to_string(dir().join("settings.txt")).unwrap_or_default())
    }

    fn parse(text: &str) -> Self {
        let mut c = Config::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            match k {
                "auto" => c.auto = v == "true",
                "skin" => c.skin = v.to_string(),
                "surf" => c.surf = v == "true",
                "guests" => c.guests = v == "true",
                "sounds" => c.sounds = v == "true",
                "remind" => c.remind = v != "false",
                "auto_quiet" => c.auto_quiet = v != "false",
                "quiet_until" => c.quiet_until = v.parse().unwrap_or(0),
                "tea_at" => c.tea_at = v.parse().unwrap_or(0),
                "note" => c.note = crate::aide::tidy(v),
                "pep" => c.pep = Pep::ALL.into_iter().find(|p| p.key() == v).unwrap_or_default(),
                "costume" => c.costume = Costume::from_key(v).unwrap_or(c.costume),
                "accessory" => c.accessory = Accessory::from_key(v).unwrap_or(c.accessory),
                "scale" => c.scale = v.parse().ok().filter(|s| (2.0..=6.0).contains(s)).unwrap_or(c.scale),
                _ => {}
            }
        }
        c
    }

    fn text(&self) -> String {
        format!(
            "auto={}\ncostume={}\naccessory={}\nscale={}\nsurf={}\nguests={}\n",
            self.auto,
            self.costume.key(),
            self.accessory.key(),
            self.scale,
            self.surf,
            self.guests
        ) + &format!(
            "skin={}\npep={}\nsounds={}\nremind={}\nauto_quiet={}\nquiet_until={}\ntea_at={}\nnote={}\n",
            self.skin, self.pep.key(), self.sounds, self.remind, self.auto_quiet, self.quiet_until, self.tea_at, self.note
        )
    }

    pub fn save(&self) {
        let r = std::fs::create_dir_all(dir()).and_then(|_| std::fs::write(dir().join("settings.txt"), self.text()));
        if let Err(e) = r {
            eprintln!("could not save settings: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_garbage() {
        assert!(!Config::parse("").guests && !Config::parse("guests=1").guests);
        let c = Config { auto: false, costume: Costume::Pirate, accessory: Accessory::Scarf, scale: 4.0, surf: true, skin: "my = frog".into(), guests: true, pep: Pep::Lazy, sounds: true, remind: false, auto_quiet: false, quiet_until: 5, tea_at: 7, note: "bread=2, milk".into() };
        assert_eq!(Config::parse(&c.text()).text(), c.text());
        assert_eq!(Config::parse("scale=999\ncostume=???\ngarbage").text(), Config::default().text());
    }
}
