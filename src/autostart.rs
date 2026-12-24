//! Launch at login through SMAppService (macOS 13+). Only the user turns it on, from the menu.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2::msg_send;
use objc2_foundation::NSBundle;

#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Off,
    On,
    /// Enabled, but macOS is waiting for approval in Login Items.
    Waiting,
    /// Old macOS, or not running from an .app.
    Unavailable,
}

fn service() -> Option<Retained<AnyObject>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    let class = AnyClass::get(c"SMAppService")?;
    unsafe { msg_send![class, mainAppService] }
}

pub fn state() -> State {
    let Some(s) = service() else { return State::Unavailable };
    let n: isize = unsafe { msg_send![&s, status] };
    match n {
        1 => State::On,
        2 => State::Waiting,
        _ => State::Off,
    }
}

pub fn set(on: bool) -> State {
    if let Some(s) = service() {
        let none = std::ptr::null_mut::<*mut AnyObject>();
        let ok: Bool = unsafe {
            if on { msg_send![&s, registerAndReturnError: none] } else { msg_send![&s, unregisterAndReturnError: none] }
        };
        if !ok.as_bool() {
            eprintln!("launch at login: macOS refused");
        }
    }
    state()
}
