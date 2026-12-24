//! Polling macOS: windows, Dock, cursor, power. All FFI to the C frameworks lives here.
//!
//! Without the Screen Recording permission the window list gives only frames and app names:
//! window titles and contents are neither available to the pet nor needed.

use crate::places::Place;
use crate::world::{Dock, Rect, Win, World};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{NSApplicationActivationPolicy, NSEvent, NSScreen, NSWorkspace};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, NSUserDefaults, ns_string};
use std::ffi::c_void;
use std::ptr::null;

type Cf = *const c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Pair {
    a: f64,
    b: f64,
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative: u32) -> *mut NSArray<NSDictionary<NSString, AnyObject>>;
    fn CGEventSourceSecondsSinceLastEventType(state: i32, kind: u32) -> f64;
    fn CGEventSourceCounterForEventType(state: i32, kind: u32) -> u32;
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: Cf) -> u8;
    fn AXUIElementCreateApplication(pid: i32) -> Cf;
    fn AXUIElementCopyAttributeValue(el: Cf, attr: Cf, out: *mut Cf) -> i32;
    fn AXUIElementSetAttributeValue(el: Cf, attr: Cf, value: Cf) -> i32;
    fn AXUIElementSetMessagingTimeout(el: Cf, seconds: f32) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> Cf;
    fn AXValueGetValue(value: Cf, kind: u32, out: *mut c_void) -> u8;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPSCopyPowerSourcesInfo() -> Cf;
    fn IOPSCopyPowerSourcesList(blob: Cf) -> Cf;
    fn IOPSGetPowerSourceDescription(blob: Cf, source: Cf) -> *const NSDictionary<NSString, AnyObject>;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(x: Cf);
    fn CFRetain(x: Cf) -> Cf;
    fn CFArrayGetCount(a: Cf) -> isize;
    fn CFArrayGetValueAtIndex(a: Cf, i: isize) -> Cf;
}

#[repr(C)]
struct AudioAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectGetPropertyDataSize(id: u32, a: *const AudioAddress, qn: u32, q: Cf, size: *mut u32) -> i32;
    fn AudioObjectGetPropertyData(id: u32, a: *const AudioAddress, qn: u32, q: Cf, size: *mut u32, out: *mut c_void) -> i32;
}

const fn code(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

/// A list of numbers from a CoreAudio property; empty on error.
fn audio(id: u32, selector: &[u8; 4], scope: &[u8; 4]) -> Vec<u32> {
    let a = AudioAddress { selector: code(selector), scope: code(scope), element: 0 };
    unsafe {
        let mut n = 0;
        if AudioObjectGetPropertyDataSize(id, &a, 0, null(), &mut n) != 0 {
            return vec![];
        }
        let mut v = vec![0u32; n as usize / 4];
        if AudioObjectGetPropertyData(id, &a, 0, null(), &mut n, v.as_mut_ptr().cast()) != 0 {
            return vec![];
        }
        v.truncate(n as usize / 4);
        v
    }
}

/// Whether any app is listening to the microphone. The sound itself is unavailable, and no permission is needed.
pub fn mic_in_use() -> bool {
    let procs = audio(1, b"prs#", b"glob");
    if !procs.is_empty() {
        return procs.iter().any(|&p| audio(p, b"piri", b"glob").first() == Some(&1));
    }
    // Before macOS 14 the flag is shared by the whole device, so a headset that also plays sound is not counted.
    let (i, o) = (audio(1, b"dIn ", b"glob"), audio(1, b"dOut", b"glob"));
    i != o && i.first().is_some_and(|&d| audio(d, b"gone", b"glob").first() == Some(&1))
}

/// Sound goes to headphones: wired or Bluetooth.
pub fn headphones() -> Option<bool> {
    let d = *audio(1, b"dOut", b"glob").first()?;
    let kind = *audio(d, b"tran", b"glob").first()?;
    let wired = audio(d, b"ssrc", b"outp").first() == Some(&code(b"hdpn"));
    Some(wired || kind == code(b"blue") || kind == code(b"blea"))
}

/// How many items are in the Trash: only the folder's counter, names are not read.
pub fn trash_count() -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::symlink_metadata(std::path::Path::new(&std::env::var_os("HOME")?).join(".Trash")).ok()?;
    Some(m.nlink().saturating_sub(2) as u32)
}

/// An owning reference to a CoreFoundation object.
struct Owned(Cf);

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) }
        }
    }
}

fn cf(s: &NSString) -> Cf {
    s as *const NSString as Cf
}

fn num(d: &NSDictionary<NSString, AnyObject>, key: &NSString) -> Option<f64> {
    let v = d.objectForKey(key)?;
    Some(v.downcast_ref::<NSNumber>()?.doubleValue())
}

fn attr(el: Cf, name: &NSString) -> Option<Owned> {
    let mut out = null();
    let err = unsafe { AXUIElementCopyAttributeValue(el, cf(name), &mut out) };
    (err == 0 && !out.is_null()).then_some(Owned(out))
}

fn ax_rect(el: Cf) -> Option<Rect> {
    let (p, s) = (attr(el, ns_string!("AXPosition"))?, attr(el, ns_string!("AXSize"))?);
    let (mut a, mut b) = (Pair::default(), Pair::default());
    let ok = unsafe {
        AXValueGetValue(p.0, 1, &mut a as *mut _ as *mut c_void) != 0
            && AXValueGetValue(s.0, 2, &mut b as *mut _ as *mut c_void) != 0
    };
    ok.then(|| Rect::new(a.a, a.b, b.a, b.b))
}

fn ax_app(pid: i32) -> Option<Owned> {
    let app = Owned(unsafe { AXUIElementCreateApplication(pid) });
    if app.0.is_null() {
        return None;
    }
    unsafe { AXUIElementSetMessagingTimeout(app.0, 0.1) };
    Some(app)
}

pub fn accessibility() -> bool {
    unsafe { AXIsProcessTrusted() != 0 }
}

/// Show the system prompt for Accessibility access.
pub fn ask_accessibility() -> bool {
    let yes = NSNumber::new_bool(true);
    let d = NSDictionary::from_slices(&[ns_string!("AXTrustedCheckOptionPrompt")], &[&*yes]);
    unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&d) as Cf) != 0 }
}

/// The window being surfed right now. Goes back to its place when dropped.
pub struct Surf {
    pub id: u32,
    el: Owned,
    home: Pair,
    last: f64,
}

impl Surf {
    pub fn start(win: &Win) -> Option<Surf> {
        let app = ax_app(win.pid)?;
        let list = attr(app.0, ns_string!("AXWindows"))?;
        for i in 0..unsafe { CFArrayGetCount(list.0) } {
            let el = unsafe { CFArrayGetValueAtIndex(list.0, i) };
            let Some(r) = ax_rect(el) else { continue };
            let same = (r.x0 - win.rect.x0).abs() < 2.0
                && (r.y0 - win.rect.y0).abs() < 2.0
                && (r.w() - win.rect.w()).abs() < 2.0;
            if same {
                let el = Owned(unsafe { CFRetain(el) });
                unsafe { AXUIElementSetMessagingTimeout(el.0, 0.1) };
                return Some(Surf { id: win.id, el, home: Pair { a: r.x0, b: r.y0 }, last: 0.0 });
            }
        }
        None
    }

    pub fn offset(&mut self, dx: f64) {
        if (dx - self.last).abs() < 0.5 {
            return;
        }
        self.last = dx;
        self.put(dx);
    }

    fn put(&self, dx: f64) {
        let p = Pair { a: self.home.a + dx, b: self.home.b };
        unsafe {
            let v = Owned(AXValueCreate(1, &p as *const _ as *const c_void));
            if !v.0.is_null() {
                AXUIElementSetAttributeValue(self.el.0, cf(ns_string!("AXPosition")), v.0);
            }
        }
    }
}

impl Drop for Surf {
    fn drop(&mut self) {
        self.put(0.0);
    }
}

#[derive(Default)]
pub struct Poller {
    /// Height of the main screen: converts AppKit coordinates (Y up) to global ones (Y down).
    pub primary_h: f64,
    pub apps: usize,
    keys: u32,
    key_log: Vec<(f64, u32)>,
    dock_ax: Option<Rect>,
    own_pid: i32,
    /// A full-screen app on the pet's screen.
    fullscreens: Vec<Rect>,
}

impl Poller {
    pub fn new() -> Self {
        Poller { own_pid: std::process::id() as i32, ..Default::default() }
    }

    pub fn fast(&mut self, w: &mut World) {
        let m = NSEvent::mouseLocation();
        w.cursor = (m.x, self.primary_h - m.y);
    }

    pub fn windows(&mut self, w: &mut World) {
        autoreleasepool(|_| {
            // Only visible windows, without desktop elements.
            let Some(list) = (unsafe { Retained::from_raw(CGWindowListCopyWindowInfo(1 | 16, 0)) }) else {
                return;
            };
            w.windows.clear();
            self.fullscreens.clear();
            for d in list.iter() {
                let layer = num(&d, ns_string!("kCGWindowLayer")).unwrap_or(99.0);
                let pid = num(&d, ns_string!("kCGWindowOwnerPID")).unwrap_or(0.0) as i32;
                let alpha = num(&d, ns_string!("kCGWindowAlpha")).unwrap_or(0.0);
                if !(0.0..=8.0).contains(&layer) || pid == self.own_pid || alpha < 0.1 {
                    continue;
                }
                let Some(b) = d.objectForKey(ns_string!("kCGWindowBounds")) else { continue };
                // CGRectCreateDictionaryRepresentation: an NSString -> NSNumber dictionary.
                let b: Retained<NSDictionary<NSString, AnyObject>> = unsafe { Retained::cast_unchecked(b) };
                let g = |k: &NSString| num(&b, k).unwrap_or(0.0);
                let rect = Rect::new(g(ns_string!("X")), g(ns_string!("Y")), g(ns_string!("Width")), g(ns_string!("Height")));
                if rect.w() < 40.0 || rect.h() < 40.0 {
                    continue;
                }
                if layer == 0.0 {
                    if let Some(s) = w.screens.iter().find(|s| {
                        (rect.w() - s.w()).abs() < 1.0 && (rect.x0 - s.x0).abs() < 1.0
                            && (rect.y1 - s.y1).abs() < 1.0 && rect.h() > s.h() - 45.0
                    }) {
                        self.fullscreens.push(*s);
                    }
                }
                let id = num(&d, ns_string!("kCGWindowNumber")).unwrap_or(0.0) as u32;
                w.windows.push(Win { id, pid, rect });
            }
            let pids: Vec<i32> = w.windows.iter().map(|x| x.pid).collect();
            w.places.sync(&pids, bundle_id);
        });
    }

    pub fn fullscreen_at(&self, x: f64, y: f64) -> bool {
        self.fullscreens.iter().any(|s| s.contains(x, y - 1.0))
    }

    /// Once a second: screens, Dock, battery, load, time, active app.
    pub fn slow(&mut self, w: &mut World, mtm: MainThreadMarker, now: f64) {
        autoreleasepool(|_| {
            let screens = NSScreen::screens(mtm);
            let Some(first) = screens.firstObject() else { return };
            self.primary_h = first.frame().size.height;
            w.screens = screens
                .iter()
                .map(|s| {
                    let f = s.frame();
                    Rect::new(f.origin.x, self.primary_h - f.origin.y - f.size.height, f.size.width, f.size.height)
                })
                .collect();
            self.dock(w, &screens);

            w.idle = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
            // Only a counter of key presses: which keys were pressed cannot be known.
            let keys = unsafe { CGEventSourceCounterForEventType(0, 10) };
            if self.keys != 0 {
                self.key_log.push((now, keys.wrapping_sub(self.keys)));
            }
            self.keys = keys;
            self.key_log.retain(|k| now - k.0 < 4.0);
            w.typing = self.key_log.iter().map(|k| k.1).sum::<u32>() > 10;

            let ws = NSWorkspace::sharedWorkspace();
            let front = ws.frontmostApplication().and_then(|a| a.bundleIdentifier()).map(|b| b.to_string());
            w.front_place = front.as_deref().and_then(Place::of);
            w.music = front.is_some_and(|b| {
                b == "com.apple.Music" || b == "com.spotify.client" || b == "ru.yandex.desktop.music"
            });
            self.apps = ws
                .runningApplications()
                .iter()
                .filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular)
                .count();
            battery(w);
        });
        let mut load = [0f64; 1];
        unsafe {
            if libc::getloadavg(load.as_mut_ptr(), 1) == 1 {
                let n = std::thread::available_parallelism().map_or(8, |n| n.get());
                w.load = load[0] / n as f64;
            }
            let t = libc::time(std::ptr::null_mut());
            let mut tm: libc::tm = std::mem::zeroed();
            libc::localtime_r(&t, &mut tm);
            (w.hour, w.month, w.day) = (tm.tm_hour as u32, tm.tm_mon as u32 + 1, tm.tm_mday as u32);
        }
        w.can_move_windows = accessibility();
    }

    fn dock(&mut self, w: &mut World, screens: &NSArray<NSScreen>) {
        w.dock = None;
        let Some(p) = NSUserDefaults::initWithSuiteName(
            objc2::AnyThread::alloc(),
            Some(ns_string!("com.apple.dock")),
        ) else {
            return;
        };
        let tile = match p.doubleForKey(ns_string!("tilesize")) {
            t if t > 0.0 => t,
            _ => 64.0,
        };
        let large = p.doubleForKey(ns_string!("largesize"));
        let magnify = if p.boolForKey(ns_string!("magnification")) { (large - tile).max(0.0) } else { 0.0 };
        for (s, r) in screens.iter().zip(w.screens.clone()) {
            let inset = s.visibleFrame().origin.y - s.frame().origin.y;
            if inset < 12.0 {
                continue; // The Dock is hidden, on the side or on another screen.
            }
            if accessibility() {
                self.dock_ax = dock_by_ax().or(self.dock_ax);
            }
            let rect = match self.dock_ax {
                Some(a) if a.w() > 50.0 && a.y1 > r.y1 - 40.0 => a,
                _ => {
                    // Without Accessibility access the width is estimated from the number of icons.
                    let n = |k: &NSString| p.arrayForKey(k).map_or(0, |a| a.count());
                    let pinned = n(ns_string!("persistent-apps"));
                    let others = n(ns_string!("persistent-others"));
                    let recent = n(ns_string!("recent-apps"));
                    let icons = (pinned + others + recent + 2) as f64;
                    let width = (icons * (tile + tile * 0.09) + tile * 0.9).min(r.w() - 8.0);
                    let cx = (r.x0 + r.x1) / 2.0;
                    Rect { x0: cx - width / 2.0, y0: r.y1 - inset + 4.0, x1: cx + width / 2.0, y1: r.y1 }
                }
            };
            w.dock = Some(Dock { rect, tile, magnify });
            break;
        }
    }
}

fn bundle_id(pid: i32) -> Option<String> {
    let app = objc2_app_kit::NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
    Some(app.bundleIdentifier()?.to_string())
}

fn dock_by_ax() -> Option<Rect> {
    let apps = objc2_app_kit::NSRunningApplication::runningApplicationsWithBundleIdentifier(ns_string!("com.apple.dock"));
    let app = ax_app(apps.firstObject()?.processIdentifier())?;
    let kids = attr(app.0, ns_string!("AXChildren"))?;
    if unsafe { CFArrayGetCount(kids.0) } < 1 {
        return None;
    }
    ax_rect(unsafe { CFArrayGetValueAtIndex(kids.0, 0) })
}

fn battery(w: &mut World) {
    w.battery = None;
    w.charging = false;
    unsafe {
        let blob = Owned(IOPSCopyPowerSourcesInfo());
        if blob.0.is_null() {
            return;
        }
        let list = Owned(IOPSCopyPowerSourcesList(blob.0));
        if list.0.is_null() || CFArrayGetCount(list.0) == 0 {
            return;
        }
        if let Some(d) = IOPSGetPowerSourceDescription(blob.0, CFArrayGetValueAtIndex(list.0, 0)).as_ref() {
            let max = num(d, ns_string!("Max Capacity")).unwrap_or(100.0).max(1.0);
            w.battery = num(d, ns_string!("Current Capacity")).map(|c| c / max);
            w.charging = d.objectForKey(ns_string!("Power Source State")).is_some_and(|s| {
                let ac: bool = msg_send![&*s, isEqual: ns_string!("AC Power")];
                ac
            });
        }
    }
}
