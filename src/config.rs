//! Settings: a simple "key=value" file.

use crate::pet::{Accessory, Costume, Pep};
use std::path::PathBuf;

pub struct Config {
    pub auto: bool,
    pub costume: Costume,
    pub accessory: Accessory,
    pub scale: f64,
    /// Costume from a file: name without extension; empty means none.
    pub skin: String,
    pub pep: Pep,
    pub sounds: bool,
    /// Remind to take breaks.
    pub remind: bool,
    /// Go quiet while the microphone is in use.
    pub auto_quiet: bool,
    /// Unix seconds; 0 means none.
    pub quiet_until: i64,
    pub tea_at: i64,
    /// Look for a new version once a day.
    pub updates: bool,
    /// When it last did, unix seconds.
    pub update_at: i64,
    /// Sign text; empty means none.
    pub note: String,
}

impl Default for Config {
    fn default() -> Self {
        Config { auto: true, costume: Costume::None, accessory: Accessory::None, scale: 3.0, skin: String::new(), pep: Pep::Normal, sounds: false, remind: true, auto_quiet: true, quiet_until: 0, tea_at: 0, updates: true, update_at: 0, note: String::new() }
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
                "sounds" => c.sounds = v == "true",
                "remind" => c.remind = v != "false",
                "auto_quiet" => c.auto_quiet = v != "false",
                "quiet_until" => c.quiet_until = v.parse().unwrap_or(0),
                "tea_at" => c.tea_at = v.parse().unwrap_or(0),
                "updates" => c.updates = v != "false",
                "update_at" => c.update_at = v.parse().unwrap_or(0),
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
            "auto={}\ncostume={}\naccessory={}\nscale={}\n",
            self.auto,
            self.costume.key(),
            self.accessory.key(),
            self.scale
        ) + &format!(
            "skin={}\npep={}\nsounds={}\nremind={}\nauto_quiet={}\nquiet_until={}\ntea_at={}\nupdates={}\nupdate_at={}\nnote={}\n",
            self.skin, self.pep.key(), self.sounds, self.remind, self.auto_quiet, self.quiet_until, self.tea_at, self.updates, self.update_at, self.note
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
        let c = Config { auto: false, costume: Costume::Pirate, accessory: Accessory::Scarf, scale: 4.0, skin: "my = frog".into(), pep: Pep::Lazy, sounds: true, remind: false, auto_quiet: false, quiet_until: 5, tea_at: 7, updates: false, update_at: 9, note: "bread=2, milk".into() };
        assert_eq!(Config::parse(&c.text()).text(), c.text());
        assert_eq!(Config::parse("scale=999\ncostume=???\ngarbage").text(), Config::default().text());
    }
}
