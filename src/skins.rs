//! Costumes from text files: parsing, checking and drawing. Independent of macOS.
//! The files come from strangers, so everything has a size limit and any error is a clear message, not a panic.

use crate::canvas::{Canvas, Rgba, color, rgb};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::rc::Rc;

pub const MAX_SKINS: usize = 100;
const MAX_BYTES: u64 = 64 * 1024;
const MAX_LAYERS: usize = 16;
const MAX_FRAMES: usize = 16;
const MAX_W: usize = 64;
const MAX_H: usize = 48;
const MAX_SHIFT: i32 = 40;
const MAX_NAME: usize = 32;

/// Height and half-width of the standing pet's body.
const BODY_H: i32 = 12;
const BODY_R: i32 = 9;
/// Bottom of the eyes.
const CHIN: i32 = 5;

const GUIDE: (&str, &str) = ("HOW_TO_MAKE_A_COSTUME.txt", include_str!("../examples/costumes/HOW_TO_MAKE_A_COSTUME.txt"));
pub const EXAMPLES: [(&str, &str); 3] = [
    ("frog.txt", include_str!("../examples/costumes/frog.txt")),
    ("sushi.txt", include_str!("../examples/costumes/sushi.txt")),
    ("bee.txt", include_str!("../examples/costumes/bee.txt")),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Anchor {
    Head,
    Face,
    Body,
    Back,
}

#[derive(Debug)]
struct Layer {
    anchor: Anchor,
    x: i32,
    y: i32,
    fps: f64,
    behind: bool,
    mirror: bool,
    look: bool,
    w: i32,
    /// Frames; rows from top to bottom, a transparent pixel is None.
    frames: Vec<Vec<Vec<Option<Rgba>>>>,
}

#[derive(Debug)]
pub struct Skin {
    /// File name without extension: the costume is remembered under it in the settings.
    pub stem: String,
    pub name: String,
    pub author: String,
    layers: Vec<Layer>,
}

/// What we need to know about the pose for the costume to fit.
pub struct Fit {
    pub base: i32,
    pub squash: i32,
    pub wide: i32,
    pub look: (i32, i32),
    pub asleep: bool,
}

/// An error in a file; line 0 means the whole file.
#[derive(Debug, PartialEq)]
pub struct Problem {
    pub line: usize,
    pub text: String,
}

impl Problem {
    pub fn show(&self, file: &str) -> String {
        let file = clean(file, 40);
        if self.line == 0 { format!("{file}: {}", self.text) } else { format!("{file}: line {}: {}", self.line, self.text) }
    }
}

fn bad<T>(line: usize, text: impl Into<String>) -> Result<T, Problem> {
    Err(Problem { line, text: text.into() })
}

/// Text for the menu: no control or invisible characters, at most `max` long.
fn clean(s: &str, max: usize) -> String {
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}')
    };
    let s: String = s.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !hidden(*c)).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        return s;
    }
    s.chars().take(max - 1).collect::<String>().trim_end().to_string() + "…"
}

/// A character in an error message.
fn show(ch: char) -> String {
    match ch {
        '\t' => "a tab".into(),
        c if clean(&c.to_string(), 2).is_empty() => format!("invisible character U+{:04X}", c as u32),
        c => format!("\"{c}\""),
    }
}

fn anchor(s: &str) -> Option<Anchor> {
    Some(match s.trim().to_lowercase().as_str() {
        "head" => Anchor::Head,
        "face" => Anchor::Face,
        "body" => Anchor::Body,
        "back" => Anchor::Back,
        _ => return None,
    })
}

fn number<T: std::str::FromStr>(v: &str) -> Option<T> {
    v.replace(['−', '–'], "-").replace(',', ".").parse().ok()
}

fn yes(v: &str) -> Option<bool> {
    match v.to_lowercase().as_str() {
        "yes" | "true" => Some(true),
        "no" | "false" => Some(false),
        _ => None,
    }
}

/// `color A = #ff8800`: a letter and a colour. None means the line is not about colour.
fn color_line(line: &str) -> Option<Result<(char, Rgba), String>> {
    let (word, rest) = line.split_once(char::is_whitespace)?;
    if !matches!(word.to_lowercase().as_str(), "color" | "colour") {
        return None;
    }
    let Some((k, v)) = rest.split_once(['=', ':']) else {
        return Some(Err("a colour is written like this: color A = #ff8800".into()));
    };
    let (mut ks, v) = (k.trim().chars(), v.trim().trim_start_matches('#'));
    let ch = match (ks.next(), ks.next()) {
        (Some(c), None) if c.is_ascii_alphanumeric() => c,
        _ => return Some(Err("a colour is named by one Latin letter or digit".into())),
    };
    let hex = match v.len() {
        3 => v.chars().flat_map(|c| [c, c]).collect(),
        _ => v.to_string(),
    };
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(Err(format!("bad colour \"{}\", expected something like #ff8800", clean(v, 12))));
    }
    Some(Ok((ch, rgb(u32::from_str_radix(&hex, 16).unwrap_or(0)))))
}

struct Draft {
    line: usize,
    layer: Layer,
    /// Line of the last `---` separator that has no drawing after it yet.
    cut: usize,
}

impl Draft {
    fn new(line: usize, anchor: Anchor) -> Self {
        let layer = Layer {
            anchor,
            x: 0,
            y: 0,
            fps: 2.0,
            behind: anchor == Anchor::Back,
            mirror: true,
            look: anchor == Anchor::Face,
            w: 0,
            frames: vec![],
        };
        Draft { line, layer, cut: 0 }
    }

    fn setting(&mut self, n: usize, k: &str, v: &str) -> Result<(), Problem> {
        if !self.layer.frames.is_empty() {
            return bad(n, "layer settings go before the drawing");
        }
        let l = &mut self.layer;
        match k {
            "x" | "y" => match number::<i32>(v).filter(|i| (-MAX_SHIFT..=MAX_SHIFT).contains(i)) {
                Some(i) if k == "x" => l.x = i,
                Some(i) => l.y = i,
                None => return bad(n, format!("{k} must be a whole number from -{MAX_SHIFT} to {MAX_SHIFT}")),
            },
            "fps" => match number::<f64>(v).filter(|f| (0.1..=12.0).contains(f)) {
                Some(f) => l.fps = f,
                None => return bad(n, "fps (frames per second) must be a number from 0.1 to 12"),
            },
            "depth" => match v.to_lowercase().as_str() {
                "front" => l.behind = false,
                "behind" => l.behind = true,
                _ => return bad(n, "depth is either front (in front of the body) or behind (behind the body)"),
            },
            "mirror" | "look" => match yes(v) {
                Some(b) if k == "mirror" => l.mirror = b,
                Some(b) => l.look = b,
                None => return bad(n, format!("{k} is either yes or no")),
            },
            _ => {
                return bad(n, format!("unknown setting \"{}\"; a layer has x, y, fps, depth, mirror, look", clean(k, 20)));
            }
        }
        Ok(())
    }

    fn row(&mut self, n: usize, line: &str, custom: &[(char, Rgba)]) -> Result<(), Problem> {
        let mut row = vec![];
        for ch in line.chars() {
            if row.len() == MAX_W {
                return bad(n, format!("the drawing is wider than {MAX_W} pixels"));
            }
            row.push(match ch {
                '.' | ' ' => None,
                '\t' => return bad(n, "there is a tab in the drawing; replace it with dots"),
                _ => match custom.iter().find(|c| c.0 == ch).map(|c| c.1).or_else(|| color(ch)) {
                    Some(c) => Some(c),
                    None if ('\u{400}'..='\u{4ff}').contains(&ch) => {
                        return bad(n, format!("unknown colour \"{ch}\": this is a Cyrillic letter, but a Latin one is needed"));
                    }
                    None => return bad(n, format!("unknown colour {}", show(ch))),
                },
            });
        }
        let l = &mut self.layer;
        if l.frames.is_empty() || self.cut > 0 {
            if l.frames.len() == MAX_FRAMES {
                return bad(n, format!("the layer has more than {MAX_FRAMES} frames"));
            }
            l.frames.push(vec![]);
            self.cut = 0;
        }
        l.w = l.w.max(row.len() as i32);
        let Some(f) = l.frames.last_mut() else { return Ok(()) };
        if f.len() == MAX_H {
            return bad(n, format!("the drawing is taller than {MAX_H} pixels"));
        }
        f.push(row);
        Ok(())
    }

    fn finish(self) -> Result<Layer, Problem> {
        if self.cut > 0 {
            return bad(self.cut, "there is no frame drawing after ---");
        }
        if self.layer.frames.is_empty() {
            return bad(self.line, "the layer has no drawing");
        }
        Ok(self.layer)
    }
}

impl Skin {
    pub fn parse(stem: &str, bytes: &[u8]) -> Result<Skin, Problem> {
        if bytes.len() as u64 > MAX_BYTES {
            return bad(0, format!("the file is larger than {} KB", MAX_BYTES / 1024));
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            return bad(0, "this is not plain UTF-8 text");
        };
        let text = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n").replace('\r', "\n");
        if text.starts_with("{\\rtf") {
            return bad(0, "this is RTF; in TextEdit choose Format > Make Plain Text");
        }
        let mut skin = Skin { stem: stem.into(), name: String::new(), author: String::new(), layers: vec![] };
        let mut custom: Vec<(char, Rgba)> = vec![];
        let mut draft: Option<Draft> = None;
        for (n, line) in text.split('\n').enumerate().map(|(i, l)| (i + 1, l.trim_end())) {
            let word = line.trim_start();
            if word.is_empty() || word.starts_with('#') {
                continue;
            }
            if let Some(s) = word.strip_prefix('[') {
                let Some(a) = s.strip_suffix(']').and_then(anchor) else {
                    return bad(n, format!("unknown layer \"{}\"; available: [head], [face], [body], [back]", clean(word, 20)));
                };
                if let Some(d) = draft.take() {
                    skin.layers.push(d.finish()?);
                }
                if skin.layers.len() == MAX_LAYERS {
                    return bad(n, format!("more than {MAX_LAYERS} layers"));
                }
                draft = Some(Draft::new(n, a));
                continue;
            }
            if let Some(c) = color_line(word) {
                if draft.is_some() {
                    return bad(n, "colours are declared at the start of the file, before the first layer");
                }
                match c {
                    // The last declaration of a letter wins.
                    Ok(c) => {
                        custom.retain(|o| o.0 != c.0);
                        custom.push(c);
                    }
                    Err(e) => return bad(n, e),
                }
                continue;
            }
            let pair = word.split_once(':').map(|(k, v)| (k.trim().to_lowercase(), v.trim()));
            match (&mut draft, pair) {
                (Some(d), Some((k, v))) => d.setting(n, &k, v)?,
                (Some(d), None) if word.len() >= 3 && word.bytes().all(|b| b == b'-') => {
                    if d.cut > 0 {
                        return bad(d.cut, "there is no frame drawing after ---");
                    }
                    // A separator before the first frame is harmless.
                    if !d.layer.frames.is_empty() {
                        d.cut = n;
                    }
                }
                (Some(d), None) => d.row(n, line, &custom)?,
                (None, Some((k, v))) => match k.as_str() {
                    "name" => skin.name = clean(v, MAX_NAME),
                    "author" => skin.author = clean(v, MAX_NAME),
                    _ => return bad(n, format!("unknown line \"{}\"; before the layers only name, author and color are allowed", clean(&k, 20))),
                },
                (None, None) => {
                    return bad(n, "expected \"key: value\" or a layer, for example [head]");
                }
            }
        }
        if let Some(d) = draft {
            skin.layers.push(d.finish()?);
        }
        if skin.layers.is_empty() {
            return bad(0, "there are no layers, for example [head]");
        }
        if skin.name.is_empty() {
            return bad(0, "there is no name: add a line \"name: …\"");
        }
        Ok(skin)
    }

    /// Draws the layers behind the body (`behind`) or in front of it.
    pub fn draw(&self, c: &mut Canvas, fit: &Fit, clock: f64, behind: bool) {
        for l in self.layers.iter().filter(|l| l.behind == behind) {
            // The nightcap wins: while asleep only what is on the back remains.
            if fit.asleep && !(behind && l.anchor == Anchor::Back) {
                continue;
            }
            let frame = &l.frames[(clock.max(0.0) * l.fps) as usize % l.frames.len()];
            let (lx, ly) = if l.look { fit.look } else { (0, 0) };
            let from = l.y
                + ly
                + match l.anchor {
                    Anchor::Head => BODY_H,
                    Anchor::Face => CHIN,
                    Anchor::Body | Anchor::Back => 0,
                };
            for (j, row) in frame.iter().rev().enumerate() {
                // When crouching the pet is lower: rows below the eyes fold up, the eyes stay visible.
                let v = match from + j as i32 {
                    v if v < CHIN - fit.squash => v,
                    v if v < CHIN => continue,
                    v => v - fit.squash,
                };
                for (i, px) in row.iter().enumerate() {
                    let Some(px) = *px else { continue };
                    let i = if c.flip && !l.mirror { l.w - 1 - i as i32 } else { i as i32 };
                    // The body's sides widen, and the costume widens with them.
                    let u = l.x + i - l.w / 2;
                    let (a, b) = match u {
                        u if u < -BODY_R => (u - fit.wide, u - fit.wide),
                        u if u == -BODY_R => (u - fit.wide, u),
                        u if u == BODY_R - 1 => (u, u + fit.wide),
                        u if u >= BODY_R => (u + fit.wide, u + fit.wide),
                        u => (u, u),
                    };
                    for u in a..=b {
                        c.set(u + lx, fit.base + v, px);
                    }
                }
            }
        }
    }
}

/// Reads only regular files, up to the limit.
pub fn read(path: &Path, links: bool) -> Result<Vec<u8>, Problem> {
    let err = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => Problem { line: 0, text: "file not found".into() },
        std::io::ErrorKind::PermissionDenied => Problem { line: 0, text: "no permission to read".into() },
        _ => Problem { line: 0, text: format!("cannot be read ({e})") },
    };
    let meta = if links { std::fs::metadata(path) } else { std::fs::symlink_metadata(path) }.map_err(err)?;
    if meta.is_symlink() {
        return bad(0, "this is a link, but the file itself is needed");
    }
    // The file may be swapped between check and open: do not follow a link or block on a pipe.
    let flags = libc::O_NONBLOCK | if links { 0 } else { libc::O_NOFOLLOW };
    if !meta.is_file() {
        return bad(0, "this is not a regular file");
    }
    let f = std::fs::OpenOptions::new().read(true).custom_flags(flags).open(path).map_err(err)?;
    if !f.metadata().map_err(err)?.is_file() {
        return bad(0, "this is not a regular file");
    }
    let mut out = vec![];
    f.take(MAX_BYTES + 1).read_to_end(&mut out).map_err(err)?;
    Ok(out)
}

#[derive(Default)]
pub struct Library {
    pub skins: Vec<Rc<Skin>>,
    pub errors: Vec<String>,
}

impl Library {
    pub fn load(dir: &Path) -> Library {
        let mut lib = Library::default();
        let entries = match std::fs::read_dir(dir) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return lib,
            Err(e) => {
                lib.fail(format!("the costumes folder cannot be read: {e}"));
                return lib;
            }
        };
        let mut files: Vec<_> = entries
            .take(5000)
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")) && !name.starts_with('.') && !is_guide(&name)
            })
            .collect();
        files.sort();
        if files.len() > MAX_SKINS {
            lib.fail(format!("more than {MAX_SKINS} files, the rest were skipped"));
            files.truncate(MAX_SKINS);
        }
        for p in files {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            let stem = p.file_stem().and_then(|s| s.to_str()).filter(|s| !s.contains(char::is_control));
            let skin = match stem {
                Some(stem) => read(&p, false).and_then(|b| Skin::parse(stem, &b)),
                None => bad(0, "the file name has invalid characters"),
            };
            match skin {
                Ok(s) => lib.skins.push(Rc::new(s)),
                Err(e) => lib.fail(e.show(&name)),
            }
        }
        lib
    }

    fn fail(&mut self, e: String) {
        eprintln!("costumes: {e}");
        self.errors.push(e);
    }

    pub fn find(&self, stem: &str) -> Option<Rc<Skin>> {
        self.skins.iter().find(|s| s.stem == stem).cloned()
    }
}

/// The guide (and its copies) is not a costume.
pub fn is_guide(name: &str) -> bool {
    name.starts_with(GUIDE.0.trim_end_matches(".txt"))
}

/// Creates the folder with examples and the guide. Leaves existing files alone
/// and does not bring back deleted examples.
pub fn prepare(dir: &Path) -> std::io::Result<()> {
    let fresh = !dir.exists();
    std::fs::create_dir_all(dir)?;
    let examples = if fresh { &EXAMPLES[..] } else { &[] };
    for (name, text) in std::iter::once(&GUIDE).chain(examples) {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(name)) {
            Ok(mut f) => f.write_all(text.as_bytes())?,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art;
    use crate::pet::{Accessory, Act, Costume, Pet, Rng};
    use crate::world::{Rect, World};
    use std::path::PathBuf;

    const FIT: Fit = Fit { base: 4, squash: 0, wide: 0, look: (0, 0), asleep: false };

    struct Temp(PathBuf);

    impl Temp {
        fn new(tag: &str) -> Temp {
            let p = std::env::temp_dir().join(format!("my-little-pet-skins-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            Temp(p)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn parse(s: &str) -> Result<Skin, Problem> {
        Skin::parse("t", s.as_bytes())
    }

    fn error(s: &str) -> String {
        parse(s).unwrap_err().show("t.txt")
    }

    /// Occupied pixels: (u, v from the feet).
    fn cells(s: &Skin, fit: &Fit, flip: bool, behind: bool) -> Vec<(i32, i32)> {
        let mut c = art::pet_canvas();
        c.flip = flip;
        s.draw(&mut c, fit, 0.0, behind);
        let mut out = vec![];
        for y in 0..art::H {
            for x in 0..art::W {
                if c.px[(y * art::W + x) as usize][3] > 0 {
                    out.push((x - art::W / 2, art::H - art::FEET_FROM_BOTTOM - 1 - y));
                }
            }
        }
        out
    }

    #[test]
    fn examples_are_valid() {
        for (f, text) in EXAMPLES {
            let s = Skin::parse(f, text.as_bytes()).unwrap_or_else(|e| panic!("{}", e.show(f)));
            assert!(!s.name.is_empty());
        }
    }

    #[test]
    fn guide_example_is_valid() {
        let start = GUIDE.1.find("name: Cap").unwrap();
        let end = start + GUIDE.1[start..].find("====").unwrap();
        parse(&GUIDE.1[start..end]).unwrap();
    }

    #[test]
    fn bom_crlf_russian_keys_and_own_colors() {
        let s = parse("\u{feff}Name: Test\r\nauthor: Me\r\ncolour A = #f80\r\ncolor k = #010203\r\n\r\n[Head]\r\ny: −1\r\nfps: 0,5\r\nA.k  \r\n---\r\n.A.\r\n").unwrap();
        assert_eq!((s.name.as_str(), s.author.as_str()), ("Test", "Me"));
        let l = &s.layers[0];
        assert_eq!((l.y, l.fps, l.w, l.frames.len()), (-1, 0.5, 3, 2));
        assert_eq!(l.frames[0][0], [Some(rgb(0xff8800)), None, Some(rgb(0x010203))]);
        assert!(parse("name: a\r[head]\rkk\r").is_ok());
    }

    #[test]
    fn errors_are_human() {
        let h = "name: a\n[head]\n";
        assert_eq!(error(&format!("{h}kk\nkzk")), "t.txt: line 4: unknown colour \"z\"");
        assert!(error(&format!("{h}k\u{043e}k")).contains("Cyrillic letter"));
        assert!(error(&format!("{h}k\tk")).contains("a tab"));
        assert!(error(&format!("{h}k\u{200b}k")).contains("U+200B"));
        assert!(error(&format!("{h}kk\n---\n")).contains("line 4: there is no frame"));
        assert!(error(h).contains("line 2: the layer has no drawing"));
        assert!(error(&format!("{h}x: 999999999999\nk")).contains("line 3: x"));
        assert!(error(&format!("{h}fps: NaN\nk")).contains("fps"));
        assert!(error(&format!("{h}k\nx: 1")).contains("before the drawing"));
        assert!(error(&format!("{h}color A = #fff\nA")).contains("before the first layer"));
        assert!(error("name: a\n[hat]\nk").contains("unknown layer"));
        assert!(error("name: a\ncolor A = #zzz\n").contains("bad colour"));
        assert!(error("name: a\ncolor A = #ééé\n").contains("bad colour"));
        assert!(error("[head]\nk").contains("there is no name"));
        assert!(error("").contains("no layers"));
        assert!(error("{\\rtf1 hello").contains("RTF"));
        assert!(Skin::parse("t", &[0xff, 0xfe, 0]).unwrap_err().text.contains("UTF-8"));
    }

    #[test]
    fn limits_hold() {
        let h = "name: a\n[head]\n";
        assert!(parse(&format!("{h}{}", "k".repeat(MAX_W))).is_ok());
        assert!(error(&format!("{h}{}", "k".repeat(MAX_W + 1))).contains("wider"));
        assert!(error(&format!("{h}{}", "k\n".repeat(MAX_H + 1))).contains("taller"));
        assert!(error(&format!("{h}{}k", "k\n---\n".repeat(MAX_FRAMES))).contains("frames"));
        assert!(error(&format!("name: a\n{}", "[head]\nk\n".repeat(MAX_LAYERS + 1))).contains("layers"));
        assert!(error(&"#".repeat(MAX_BYTES as usize + 1)).contains("KB"));
        let s = parse("name: \u{202e}bad\u{7}  and\ta very-very-very-very long title goes here\n[head]\nk").unwrap();
        assert!(s.name.starts_with("bad and a") && s.name.chars().count() <= MAX_NAME, "{}", s.name);
    }

    #[test]
    fn layers_follow_the_pose() {
        let head = parse("name: a\n[head]\nkk").unwrap();
        assert_eq!(cells(&head, &FIT, false, false), [(-1, 16), (0, 16)]);
        let low = Fit { squash: 3, wide: 2, ..FIT };
        assert_eq!(cells(&head, &low, false, false), [(-1, 13), (0, 13)]);
        assert!(cells(&head, &Fit { asleep: true, ..FIT }, false, false).is_empty());
        // A full costume squashes with the body and widens.
        let suit = parse(&format!("name: a\n[body]\n{}", format!("{}\n", "k".repeat(18)).repeat(12))).unwrap();
        assert_eq!(cells(&suit, &FIT, false, false).len(), 18 * 12);
        let c = cells(&suit, &low, false, false);
        assert_eq!(c.len(), 22 * 9);
        assert!(c.iter().all(|p| (-11..=10).contains(&p.0) && (4..13).contains(&p.1)));
        let face = parse("name: a\n[face]\nkk").unwrap();
        assert_eq!(cells(&face, &Fit { look: (2, -1), ..FIT }, false, false), [(1, 8), (2, 8)]);
        // Overalls never creep over the eyes in any pose.
        let low_suit = parse(&format!("name: a\n[body]\n{}", "k\n".repeat(5))).unwrap();
        assert!(cells(&low_suit, &low, false, false).iter().all(|p| p.1 < 4 + 12 - 3 - 7));
        let back = parse("name: a\n[back]\nx: -12\nkk").unwrap();
        assert!(cells(&back, &FIT, false, false).is_empty());
        assert_eq!(cells(&back, &Fit { asleep: true, ..FIT }, false, true).len(), 2);
    }

    #[test]
    fn mirror_can_be_turned_off() {
        let on = parse("name: a\n[body]\nx: 4\nk..").unwrap();
        let off = parse("name: a\n[body]\nx: 4\nmirror: no\nk..").unwrap();
        assert_eq!(cells(&on, &FIT, false, false), [(3, 4)]);
        assert_eq!(cells(&off, &FIT, false, false), [(3, 4)]);
        assert_eq!(cells(&on, &FIT, true, false), [(-4, 4)]);
        assert_eq!(cells(&off, &FIT, true, false), [(-6, 4)]);
    }

    /// Damaged files crash neither parsing nor drawing.
    #[test]
    fn garbage_never_panics() {
        let mut r = Rng::new(42);
        let bits: [&[u8]; 14] = [
            b"[", b"]", b":", b"---\n", b"\n", b"[face]\n", b"color ", b"= #", b"\xff", "é".as_bytes(), b"x: -40\n", b"\t", b"look: yes\n", b"\r",
        ];
        let mut good = 0;
        let mut c = art::pet_canvas();
        for i in 0..6000 {
            let mut b = EXAMPLES[i % 3].1.as_bytes().to_vec();
            for _ in 0..1 + i % 4 {
                let at = (r.f() * b.len() as f64) as usize;
                match (r.f() * 4.0) as i32 {
                    0 => b[at] = (r.f() * 256.0) as u8,
                    1 => b.truncate(at + 1),
                    2 => {
                        let to = (at + (r.f() * 40.0) as usize).min(b.len() - 1);
                        b.drain(at..to);
                    }
                    _ => drop(b.splice(at..at, r.pick(&bits).iter().copied())),
                }
            }
            match Skin::parse("x", &b) {
                Ok(s) => {
                    good += 1;
                    c.flip = i % 2 == 0;
                    c.rot = (i % 4) as u8;
                    let sq = (i % 4) as i32;
                    let fit = Fit { squash: sq, wide: (sq + 1) / 2, look: (2, -1), ..FIT };
                    s.draw(&mut c, &fit, r.f() * 1e6, true);
                    s.draw(&mut c, &fit, r.f() * 1e6, false);
                }
                Err(e) => assert!(!e.show("x.txt").contains('\n')),
            }
        }
        assert!(good > 100, "{good}");
        for _ in 0..3000 {
            let b: Vec<u8> = (0..(r.f() * 200.0) as usize).map(|_| (r.f() * 256.0) as u8).collect();
            let _ = Skin::parse("x", &b);
        }
    }

    #[test]
    fn folder_is_prepared_once_and_never_overwritten() {
        let t = Temp::new("prepare");
        let dir = t.0.join("costumes");
        assert!(Library::load(&dir).errors.is_empty());
        prepare(&dir).unwrap();
        let lib = Library::load(&dir);
        assert_eq!((lib.skins.len(), lib.errors.len()), (3, 0));
        assert!(lib.find("frog").is_some() && lib.find("none").is_none());
        std::fs::write(dir.join("frog.txt"), "mine").unwrap();
        std::fs::write(dir.join(GUIDE.0), "mine").unwrap();
        std::fs::remove_file(dir.join("bee.txt")).unwrap();
        prepare(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("frog.txt")).unwrap(), "mine");
        assert_eq!(std::fs::read_to_string(dir.join(GUIDE.0)).unwrap(), "mine");
        assert!(!dir.join("bee.txt").exists());
        let lib = Library::load(&dir);
        assert_eq!(lib.skins.len(), 1);
        assert!(lib.errors[0].starts_with("frog.txt: line 1"));
    }

    #[test]
    fn only_small_regular_files_are_read() {
        let t = Temp::new("files");
        let dir = &t.0;
        std::fs::create_dir_all(dir.join("dir.txt")).unwrap();
        std::fs::write(dir.join("ok.TXT"), "name: ok\n[head]\nk").unwrap();
        std::fs::write(dir.join("note.md"), "ignored").unwrap();
        std::fs::write(dir.join(".hidden.txt"), "ignored").unwrap();
        std::fs::write(dir.join("big.txt"), vec![b'#'; 300_000]).unwrap();
        std::fs::write(dir.join("new\nline.txt"), "name: ok\n[head]\nk").unwrap();
        std::os::unix::fs::symlink("/etc/hosts", dir.join("link.txt")).unwrap();
        std::os::unix::fs::symlink("none", dir.join("broken.txt")).unwrap();
        let pipe = std::ffi::CString::new(dir.join("pipe.txt").to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
        let lib = Library::load(dir);
        assert_eq!(lib.skins.len(), 1);
        assert_eq!(lib.errors.len(), 6, "{:?}", lib.errors);
        assert!(lib.errors.iter().all(|e| !e.contains('\n')));
        for i in 0..MAX_SKINS + 5 {
            std::fs::write(dir.join(format!("a{i:03}.txt")), "name: ok\n[head]\nk").unwrap();
        }
        let lib = Library::load(dir);
        assert_eq!((lib.skins.len(), lib.errors.len()), (MAX_SKINS, 1));
    }

    #[test]
    fn wearing_and_auto_outfits() {
        let mut w = World { screens: vec![Rect::new(0.0, 0.0, 1728.0, 1117.0)], hour: 12, month: 6, ..Default::default() };
        w.rebuild();
        let mut p = Pet::new(800.0, 900.0, 3.0, 77);
        p.skins = EXAMPLES.iter().map(|(f, t)| Rc::new(Skin::parse(f, t.as_bytes()).unwrap())).collect();
        p.costume = Costume::King;
        p.wear_skin(p.skins[0].clone(), Accessory::Scarf);
        assert_eq!((p.costume, p.accessory), (Costume::None, Accessory::Scarf));
        p.wear(Costume::None, Accessory::Scarf);
        assert!(p.skin.is_none());
        let (mut own, mut built_in) = (0, 0);
        let mut c = art::pet_canvas();
        for i in 0..20 * 3600 * 12 {
            p.update(&w, 0.05);
            if i % 200 == 0 {
                art::draw(&mut c, &p, &w);
                if p.skin.is_some() {
                    own += 1;
                    assert_eq!(p.costume, Costume::None);
                } else {
                    built_in += 1;
                }
            }
        }
        assert!(own > 100 && built_in > own, "{own} {built_in}");
        p.act = Act::Sleep;
        art::draw(&mut c, &p, &w);
    }
}
