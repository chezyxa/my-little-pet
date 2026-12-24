//! The "costumes from files" section at the end of the Costume menu; rebuilt without a restart.

use crate::skins::{Library, Skin};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSMenu, NSMenuItem, NSWorkspace};
use objc2_foundation::{NSString, NSURL, ns_string};
use std::path::Path;

/// Tags 600–899 belong to this section.
pub const FIRST: isize = 600;
pub const FOLDER: isize = 600;
pub const RELOAD: isize = 601;
/// Separators and error lines: only so they can be found when rebuilding.
const DECOR: isize = 619;
pub const SKIN: isize = 620;
pub const END: isize = 900;

pub const MAX_ERRORS: usize = 6;

/// The file and its author.
pub fn tip(s: &Skin) -> String {
    if s.author.is_empty() { format!("{}.txt", s.stem) } else { format!("{}.txt, by {}", s.stem, s.author) }
}

/// Removes the old section and builds a new one; returns the items that can be chosen.
pub fn rebuild(mtm: MainThreadMarker, menu: &NSMenu, target: &AnyObject, lib: &Library) -> Vec<Retained<NSMenuItem>> {
    for i in menu.itemArray() {
        if (FIRST..END).contains(&i.tag()) {
            menu.removeItem(&i);
        }
    }
    let mut out = vec![];
    let line = || {
        let i = NSMenuItem::separatorItem(mtm);
        i.setTag(DECOR);
        menu.addItem(&i);
    };
    let mut item = |title: &str, tag: isize, tip: &str| {
        let i = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                (tag != DECOR).then_some(sel!(pick:)),
                ns_string!(""),
            )
        };
        i.setTag(tag);
        if !tip.is_empty() {
            i.setToolTip(Some(&NSString::from_str(tip)));
        }
        if tag == DECOR {
            i.setEnabled(false);
        } else {
            unsafe { i.setTarget(Some(target)) };
            out.push(i.clone());
        }
        menu.addItem(&i);
    };
    line();
    for (s, tag) in lib.skins.iter().zip(SKIN..END) {
        item(&s.name, tag, &tip(s));
    }
    for e in lib.errors.iter().take(MAX_ERRORS) {
        item(&format!("⚠ {e}"), DECOR, "");
    }
    if lib.errors.len() > MAX_ERRORS {
        item(&format!("⚠ and more errors: {}", lib.errors.len() - MAX_ERRORS), DECOR, "");
    }
    if !lib.skins.is_empty() || !lib.errors.is_empty() {
        line();
    }
    item("Open costumes folder", FOLDER, "");
    item("Reload costumes", RELOAD, "");
    out
}

pub fn open(dir: &Path) {
    let url = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(&dir.to_string_lossy()), true);
    if !NSWorkspace::sharedWorkspace().openURL(&url) {
        eprintln!("could not open the folder {}", dir.display());
    }
}
