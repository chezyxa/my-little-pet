//! Updates from GitHub Releases. Checking asks one question: which release is the latest.
//! Nothing is downloaded or replaced until the user presses the button.
//! The slow work runs in a thread and uses the tools that come with macOS.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};

const REPO: &str = env!("CARGO_PKG_REPOSITORY");
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const BUNDLE: &str = "io.github.chezyxa.my-little-pet";
const DAY: i64 = 24 * 3600;

type Version = (u32, u32, u32);

fn version(s: &str) -> Option<Version> {
    let mut n = s.split('.').map(|p| p.parse::<u32>().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit())));
    let v = (n.next()??, n.next()??, n.next()??);
    n.next().is_none().then_some(v)
}

/// The version from the address `releases/latest` leads to, if it is newer than ours.
fn newer(address: &str, ours: &str) -> Result<Option<String>, String> {
    let tag = address.trim().strip_prefix(REPO).and_then(|s| s.strip_prefix("/releases/tag/v"));
    let v = tag.and_then(version).ok_or("GitHub gave an unexpected answer")?;
    Ok((Some(v) > version(ours)).then(|| format!("{}.{}.{}", v.0, v.1, v.2)))
}

/// Run a tool and return what it printed.
fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let name = cmd.rsplit('/').next().unwrap_or(cmd);
    let out = Command::new(cmd).args(args).output().map_err(|e| format!("{name}: {e}"))?;
    if !out.status.success() {
        eprintln!("{name}: {}", String::from_utf8_lossy(&out.stderr).trim());
        return Err(format!("{name} failed"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn curl(args: &[&str]) -> Result<String, String> {
    // `-q` ignores the user's own curl settings; only HTTPS is allowed, redirects included.
    let safe = ["-q", "-fsS", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15"];
    run("/usr/bin/curl", &[&safe, args].concat()).map_err(|_| "Could not reach GitHub".into())
}

pub fn check() -> Result<Option<String>, String> {
    let url = format!("{REPO}/releases/latest");
    newer(&curl(&["--max-time", "30", "-o", "/dev/null", "-w", "%{redirect_url}", &url])?, CURRENT)
}

/// The app we are running from; `None` for a bare binary.
fn app() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let app = exe.parent()?.parent()?.parent()?;
    (app.extension()? == "app").then(|| app.to_path_buf())
}

fn work_dir() -> PathBuf {
    crate::config::dir().join("update")
}

/// The new version is prepared here, next to the app, so that the swap is a single step.
fn stage_of(app: &Path) -> Option<PathBuf> {
    Some(app.with_file_name(format!(".{}.update", app.file_name()?.to_str()?)))
}

/// Remove what an interrupted update left behind.
pub fn tidy() {
    let dir = work_dir();
    if dir.exists() {
        if dir.join("disk/Applications").symlink_metadata().is_ok() {
            let _ = run("/usr/bin/hdiutil", &["detach", "-force", "-quiet", &dir.join("disk").to_string_lossy()]);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    if let Some(s) = app().and_then(|a| stage_of(&a)).filter(|s| s.exists()) {
        let _ = std::fs::remove_dir_all(s);
    }
}

/// Download, check and put the new version in place of this one. Returns the app to start.
pub fn install(v: &str) -> Result<PathBuf, String> {
    let app = app().ok_or("This copy was not started from an app")?;
    if app.starts_with("/Volumes") || app.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err("Move the app to Applications first".into());
    }
    let stage = stage_of(&app).ok_or("The app has an odd name")?;
    tidy();
    let r = prepare(v, &stage).and_then(|_| swap(&stage, &app));
    // On success the old version is what lies there now.
    tidy();
    r.map(|_| app)
}

fn prepare(v: &str, stage: &Path) -> Result<(), String> {
    let dir = work_dir();
    let (dmg, disk) = (dir.join("update.dmg"), dir.join("disk"));
    std::fs::create_dir_all(&disk).map_err(|e| format!("No place for the download: {e}"))?;
    let (dmg, disk, to) = (dmg.to_string_lossy(), disk.to_string_lossy(), stage.to_string_lossy());
    let url = format!("{REPO}/releases/download/v{v}/My-little-pet.dmg");
    curl(&["-L", "--max-time", "300", "--max-filesize", "50000000", "-o", &dmg, &url])?;
    run("/usr/bin/hdiutil", &["attach", "-quiet", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint", &disk, &dmg]).map_err(|_| "The download is damaged")?;
    let copied = run("/usr/bin/ditto", &[&format!("{disk}/My little pet.app"), &to]);
    let _ = run("/usr/bin/hdiutil", &["detach", "-force", "-quiet", &disk]);
    copied.map_err(|_| "No permission to replace the app")?;
    verify(v, stage)
}

/// The app must be whole, ours, of the promised version and able to start on this Mac.
fn verify(v: &str, app: &Path) -> Result<(), String> {
    let path = app.to_string_lossy();
    run("/usr/bin/codesign", &["--verify", "--deep", "--strict", &path]).map_err(|_| "The download is damaged")?;
    let plist = format!("{path}/Contents/Info.plist");
    let key = |k| run("/usr/bin/plutil", &["-extract", k, "raw", &plist]);
    if key("CFBundleIdentifier")? != BUNDLE || key("CFBundleShortVersionString")? != v {
        return Err("The download is not the promised version".into());
    }
    let says = run(&format!("{path}/Contents/MacOS/my-little-pet"), &["--version"]);
    if says.ok().as_deref() != Some(v) {
        return Err("The new version does not start on this Mac".into());
    }
    Ok(())
}

/// Exchange two folders in one step: there is no moment without a working app.
fn swap(a: &Path, b: &Path) -> Result<(), String> {
    use std::os::unix::ffi::OsStrExt;
    let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|_| "The app has an odd name".to_string());
    let (a, b) = (c(a)?, c(b)?);
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) } != 0 {
        eprintln!("swap: {}", std::io::Error::last_os_error());
        return Err("No permission to replace the app".into());
    }
    Ok(())
}

/// Start the app as soon as this process is gone: two pets cannot run at once.
pub fn start_after_exit(app: &Path) {
    let wait = "while /bin/kill -0 \"$1\" 2>/dev/null; do /bin/sleep 0.2; done; /usr/bin/open \"$2\"";
    let pid = std::process::id().to_string();
    if let Err(e) = Command::new("/bin/sh").args(["-c", wait, "update", &pid]).arg(app).spawn() {
        eprintln!("could not restart: {e}");
    }
}

/// `--update`: the same from the command line, without a restart.
pub fn cli() -> Result<(), String> {
    match check()? {
        None => println!("{CURRENT} is the latest version"),
        Some(v) => {
            println!("installing {v}");
            println!("updated {}", install(&v)?.display());
        }
    }
    Ok(())
}

enum News {
    Checked(Result<Option<String>, String>),
    Installed(Result<PathBuf, String>),
}

/// What the app knows about updates.
#[derive(Default)]
pub struct Updater {
    rx: Option<Receiver<News>>,
    /// A newer version that can be installed.
    pub found: Option<String>,
    note: String,
    /// The user asked, so failures are worth mentioning.
    asked: bool,
}

/// What has just happened.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Nothing,
    Found,
    Restart(PathBuf),
}

impl Updater {
    pub fn busy(&self) -> bool {
        self.rx.is_some()
    }

    fn go(&mut self, note: String, f: impl FnOnce() -> News + Send + 'static) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.note = note;
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
    }

    /// The button: look for a new version, or install the one found.
    pub fn press(&mut self) {
        if self.busy() {
            return;
        }
        self.asked = true;
        match self.found.clone() {
            Some(v) => self.go(format!("Installing {v}…"), move || News::Installed(install(&v))),
            None => self.go("Checking…".into(), || News::Checked(check())),
        }
    }

    /// Once a second. `at` is when the last automatic check took place.
    pub fn second(&mut self, auto: bool, at: &mut i64, now: i64) -> Outcome {
        if let Some(n) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.rx = None;
            return self.hear(n);
        }
        // A mark from the future means that the clock was set back.
        if auto && !self.busy() && self.found.is_none() && !(0..DAY).contains(&(now - *at)) && app().is_some() {
            *at = now;
            self.asked = false;
            self.go(String::new(), || News::Checked(check()));
        }
        Outcome::Nothing
    }

    fn hear(&mut self, n: News) -> Outcome {
        self.note.clear();
        match n {
            News::Checked(Ok(Some(v))) => {
                self.found = Some(v);
                return Outcome::Found;
            }
            News::Checked(Ok(None)) => self.note = "You have the latest version.".into(),
            News::Installed(Ok(app)) => {
                self.note = "Restarting…".into();
                return Outcome::Restart(app);
            }
            News::Checked(Err(e)) if !self.asked => eprintln!("update check: {e}"),
            News::Checked(Err(e)) | News::Installed(Err(e)) => self.note = format!("{e}. Try again later or download it from GitHub."),
        }
        Outcome::Nothing
    }

    pub fn button(&self) -> String {
        match &self.found {
            Some(v) => format!("Update to {v} and Restart"),
            None => "Check for Updates".into(),
        }
    }

    pub fn words(&self) -> String {
        match &self.found {
            _ if !self.note.is_empty() => self.note.clone(),
            Some(v) => format!("Version {v} is available, you have {CURRENT}."),
            None => format!("Version {CURRENT}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_versions_from_our_repository_count() {
        let at = |v: &str| format!("{REPO}/releases/tag/v{v}");
        assert_eq!(newer(&at("0.4.0"), "0.3.9"), Ok(Some("0.4.0".into())));
        assert_eq!(newer(&at("0.10.0"), "0.9.9"), Ok(Some("0.10.0".into())), "numbers, not text");
        assert_eq!(newer(&at("0.4.0"), "0.4.0"), Ok(None));
        assert_eq!(newer(&at("0.3.0"), "0.4.0"), Ok(None), "never back");
        for bad in ["", "https://example.com/releases/tag/v9.9.9", &format!("{REPO}/releases"), &at("1.2"), &at("1.2.3.4"), &at("1.2.3/../x"), &at("+1.2.3"), &at("1.2.3-beta")] {
            assert!(newer(bad, "0.1.0").is_err(), "{bad}");
        }
        assert!(version(CURRENT).is_some() && REPO.starts_with("https://github.com/"));
    }

    #[test]
    fn news_change_the_words() {
        let mut u = Updater::default();
        assert_eq!(u.hear(News::Checked(Ok(None))), Outcome::Nothing);
        assert!(u.words().contains("latest"));
        // An automatic check fails silently, one the user asked for does not.
        u.hear(News::Checked(Err("offline".into())));
        assert!(!u.words().contains("offline"));
        u.asked = true;
        u.hear(News::Checked(Err("offline".into())));
        assert!(u.words().contains("offline"));
        assert_eq!(u.hear(News::Checked(Ok(Some("9.0.0".into())))), Outcome::Found);
        assert!(u.button().contains("9.0.0") && u.words().contains("9.0.0"));
        // After a failure the version stays on offer.
        u.hear(News::Installed(Err("no".into())));
        assert!(u.button().contains("9.0.0") && u.words().contains("no"));
        assert_eq!(u.hear(News::Installed(Ok("/a.app".into()))), Outcome::Restart("/a.app".into()));
    }

    #[test]
    fn swap_exchanges_folders_or_leaves_them_alone() {
        let dir = std::env::temp_dir().join(format!("my-little-pet-swap-{}", std::process::id()));
        let (a, b) = (dir.join("a"), dir.join("b"));
        for (d, s) in [(&a, "new"), (&b, "old")] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join("x"), s).unwrap();
        }
        swap(&a, &b).unwrap();
        let read = |d: &Path| std::fs::read_to_string(d.join("x")).unwrap();
        assert_eq!((read(&a), read(&b)), ("old".into(), "new".into()));
        assert!(swap(&dir.join("none"), &b).is_err());
        assert_eq!(read(&b), "new");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_bare_binary_is_never_replaced() {
        assert!(app().is_none());
        assert!(install("9.9.9").is_err());
        let (mut u, mut at) = (Updater::default(), 0);
        assert_eq!(u.second(true, &mut at, 1_790_000_000), Outcome::Nothing);
        assert!(!u.busy() && at == 0);
    }
}
