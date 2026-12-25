//! Helper in the app: quiet and timer menus, sign, sounds, launch at login.

use super::*;
use crate::aide::{self, Signs};
use crate::art::extras;
use crate::autostart::{self, State};
use crate::pet::{Nudge, Pep};
use crate::sound::{Sfx, Sounds};
use crate::update::Outcome;

pub const TEA: [isize; 4] = [5, 15, 25, 45];

pub struct Board {
    pub(super) overlay: Overlay,
    pub(super) w: f64,
    h: f64,
}

#[derive(Default)]
pub struct Helper {
    pub sounds: Option<Sounds>,
    board: Option<Board>,
    /// The last text shown in the menu bar and menu items.
    title: String,
    was: Option<(Act, i64)>,
    step_at: f64,
    mic: bool,
    pub login: Option<State>,
    _observer: Option<Retained<objc2::runtime::ProtocolObject<dyn NSObjectProtocol>>>,
}

impl Helper {
    pub fn new() -> Helper {
        // Browsers tell the Dock when a download ends; the pet does not look at which file it is.
        let block = RcBlock::new(|_: NonNull<NSNotification>| push(Input::Download));
        let center = NSDistributedNotificationCenter::defaultCenter();
        let observer = unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(ns_string!("com.apple.DownloadFileFinished")),
                None,
                Some(&NSOperationQueue::mainQueue()),
                &block,
            )
        };
        Helper { login: Some(autostart::state()), _observer: Some(observer), ..Default::default() }
    }
}

pub fn edit_menu(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    if app.mainMenu().is_none() {
        // Without an Edit menu ⌘W, ⌘C, ⌘V and ⌘A would not work in our windows.
        let (bar, root, edit) = (NSMenu::new(mtm), NSMenuItem::new(mtm), NSMenu::new(mtm));
        for (title, action, key) in [
            ("Close", sel!(performClose:), "w"),
            ("Cut", sel!(cut:), "x"),
            ("Copy", sel!(copy:), "c"),
            ("Paste", sel!(paste:), "v"),
            ("Select All", sel!(selectAll:), "a"),
        ] {
            let i = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm),
                    &NSString::from_str(title),
                    Some(action),
                    &NSString::from_str(key),
                )
            };
            edit.addItem(&i);
        }
        root.setSubmenu(Some(&edit));
        bar.addItem(&root);
        app.setMainMenu(Some(&bar));
    }
}

/// Ask for the sign text. Called straight from the menu item: the dialog spins its own loop.
pub fn ask_note(mtm: MainThreadMarker, old: &str) -> Option<String> {
    edit_menu(mtm);
    let app = NSApplication::sharedApplication(mtm);
    let a = NSAlert::new(mtm);
    a.setMessageText(ns_string!("What should the sign say?"));
    a.setInformativeText(ns_string!("The pet will carry it until you remove it. The text is stored only on this Mac."));
    a.addButtonWithTitle(ns_string!("Hang it up"));
    a.addButtonWithTitle(ns_string!("Cancel"));
    let f = NSTextField::initWithFrame(NSTextField::alloc(mtm), NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(260.0, 24.0)));
    f.setStringValue(&NSString::from_str(old));
    a.setAccessoryView(Some(&f));
    a.window().setInitialFirstResponder(Some(&f));
    // Keep the window above the pet, or it could cover the field.
    a.window().setLevel(26);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    (a.runModal() == NSAlertFirstButtonReturn).then(|| aide::tidy(&f.stringValue().to_string()))
}

pub(super) fn board(mtm: MainThreadMarker, text: &str, scale: f64) -> Board {
    let label = NSTextField::wrappingLabelWithString(&NSString::from_str(text), mtm);
    label.setFont(Some(&NSFont::boldSystemFontOfSize(13.0)));
    label.setTextColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(0.16, 0.12, 0.1, 1.0)));
    label.setAlignment(NSTextAlignment::Center);
    label.setSelectable(false);
    label.setPreferredMaxLayoutWidth(200.0);
    let size = label.sizeThatFits(NSSize::new(200.0, 400.0));
    let (tw, th) = (size.width.ceil().max(24.0), size.height.ceil());
    let pad = 4.0 * scale;
    let px = |v: f64| ((v + 2.0 * pad) / scale).ceil() as i32;
    let mut o = Overlay::new(mtm, Who::Pet, extras::board(px(tw), px(th)));
    o.win.setLevel(21);
    o.resize(scale);
    o.present();
    let (w, h) = (px(tw) as f64 * scale, px(th) as f64 * scale);
    label.setFrame(NSRect::new(NSPoint::new((w - tw) / 2.0, (h - th) / 2.0), NSSize::new(tw, th)));
    o.view.addSubview(&label);
    Board { overlay: o, w, h }
}

impl App {
    pub(super) fn unix() -> i64 {
        yard::unix_now()
    }

    /// Once a second, after polling the system.
    pub(super) fn help(&mut self, now: f64) {
        let unix = Self::unix();
        // Ask CoreAudio every other time: there is no hurry.
        if now as i64 % 2 == 0 {
            self.helper.mic = sys::mic_in_use();
        }
        let signs = Signs { idle: self.world.idle, mic: self.helper.mic, phones: sys::headphones(), trash: sys::trash_count() };
        self.aide.second(now, unix, signs);
        if (self.cfg.quiet_until, self.cfg.tea_at) != (self.aide.quiet_until, self.aide.tea_at) {
            (self.cfg.quiet_until, self.cfg.tea_at) = (self.aide.quiet_until, self.aide.tea_at);
            self.cfg.save();
        }
        self.pet.hush(self.aide.quiet(unix));
        self.offer_tea();
        self.word_helper();
        if self.log {
            println!("{now:7.1} signs: {signs:?} quiet={}", self.pet.quiet, signs = (signs.mic, signs.phones, signs.trash));
        }
    }

    /// Once a second: news about updates. The first minute is for the Mac to start up and get online.
    pub(super) fn update(&mut self, now: f64) {
        let was = (self.updater.busy(), self.cfg.update_at);
        let r = self.updater.second(self.cfg.updates && now > 60.0, &mut self.cfg.update_at, Self::unix());
        if self.cfg.update_at != was.1 {
            self.cfg.save();
        }
        if self.updater.busy() != was.0 {
            self.refresh_menu();
        }
        match r {
            Outcome::Nothing => {}
            // The pet carries a parcel around: something has arrived.
            Outcome::Found => self.aide.add(Nudge::Parcel, self.last),
            Outcome::Restart(app) => {
                update::start_after_exit(&app);
                self.command(tag::QUIT);
            }
        }
    }

    /// Bring the tea as soon as the pet is home, visible and not being held.
    fn offer_tea(&mut self) {
        if !self.aide.ready {
            return;
        }
        let (cx, cy) = self.world.cursor;
        if self.hidden || self.held.is_some() || self.poll.fullscreen_at(cx, cy) {
            return;
        }
        self.aide.ready = false;
        let s = self.world.nearest_screen(cx, cy);
        let pad = 20.0 * self.cfg.scale;
        // To the side of the cursor, so as not to cover what is under it.
        let side = if cx + 3.0 * pad < s.x1 { 2.0 * pad } else { -2.0 * pad };
        self.pet.bring_tea((cx + side).clamp(s.x0 + pad, s.x1 - pad), (cy - 40.0).max(s.y0 + 60.0));
        self.sfx(Sfx::Ding);
    }

    pub(super) fn react(&mut self) {
        let (pet, world) = (&mut self.pet, &self.world);
        self.aide.deliver(|n| pet.nudge(n, world));
    }

    pub(super) fn downloaded(&mut self) {
        self.aide.add(Nudge::Parcel, self.last);
    }

    fn sfx(&self, s: Sfx) {
        if let Some(all) = self.helper.sounds.as_ref().filter(|_| !self.pet.quiet && !self.helper.mic) {
            all.play(s);
        }
    }

    pub(super) fn tune(&mut self) {
        self.aide.remind = self.cfg.remind;
        self.aide.auto_quiet = self.cfg.auto_quiet;
        self.pet.pep = self.cfg.pep;
        if self.cfg.sounds != self.helper.sounds.is_some() {
            self.helper.sounds = if self.cfg.sounds { Sounds::new() } else { None };
        }
        self.pet.sign = !self.cfg.note.is_empty();
        self.helper.board = self.pet.sign.then(|| board(self.mtm, &self.cfg.note, self.cfg.scale));
        NOTE.set(self.cfg.note.clone());
    }

    /// Sounds driven by pose changes and steps.
    pub(super) fn listen(&mut self, now: f64) {
        if self.helper.sounds.is_none() {
            return;
        }
        let beat = match self.pet.act {
            Act::Walk | Act::Run => (self.pet.phase / 8.0) as i64,
            Act::Brew if self.pet.t > 3.0 => (self.pet.t * 5.0) as i64,
            Act::Bubbles => (self.pet.t * 2.5) as i64,
            _ => 0,
        };
        let key = (self.pet.act, beat);
        let Some(old) = self.helper.was.replace(key).filter(|o| *o != key) else { return };
        let fresh = old.0 != key.0;
        let s = match key.0 {
            Act::Walk | Act::Run if !fresh => Sfx::Step,
            Act::Brew | Act::Bubbles if !fresh => Sfx::Bubble,
            Act::Land | Act::Dizzy if fresh => Sfx::Land,
            Act::Startle | Act::Love | Act::Held if fresh => Sfx::Squeak,
            _ => return,
        };
        if now - self.helper.step_at >= 0.16 {
            self.helper.step_at = now;
            self.sfx(s);
        }
    }

    /// The board above the head; the pet draws the pole itself.
    pub(super) fn render_note(&mut self, visible: bool) {
        let Some(b) = &mut self.helper.board else { return };
        let p = &self.pet;
        let on = visible && extras::sign_up(p);
        if on {
            let s = self.world.nearest_screen(p.x, p.y - 1.0);
            let x = (p.x - b.w / 2.0).clamp(s.x0 + 2.0, (s.x1 - b.w - 2.0).max(s.x0 + 2.0));
            let y = (p.y - extras::POLE as f64 * self.cfg.scale).max(s.y0 + 30.0 + b.h);
            b.overlay.place(x, self.poll.primary_h - y);
        }
        b.overlay.show(on);
    }

    /// Text in the menu and next to the icon: how much is left, what is on.
    pub(super) fn word_helper(&mut self) {
        let unix = Self::unix();
        let left = self.aide.minutes(unix);
        let cup = match left {
            Some(m) => format!(" {m} min"),
            None if self.aide.ready || self.pet.serving() => " Tea is ready".into(),
            None => String::new(),
        };
        let quiet = if self.aide.quiet_until > unix {
            format!("Quiet until {}", aide::hhmm(self.aide.quiet_until))
        } else if self.aide.on_call() {
            "Quiet: on a call".into()
        } else {
            "Quiet mode".into()
        };
        let all = format!("{cup}|{quiet}");
        if all == self.helper.title {
            return;
        }
        if let Some(b) = self.status.button(self.mtm) {
            b.setImagePosition(NSCellImagePosition::ImageLeft);
            b.setTitle(&NSString::from_str(&cup));
        }
        self.helper.title = all;
        for i in &self.items {
            match i.tag() {
                tag::TEA_MENU => i.setTitle(&NSString::from_str(&match left {
                    Some(m) => format!("Tea timer: {m} min"),
                    None => "Tea timer".into(),
                })),
                tag::QUIET_MENU => i.setTitle(&NSString::from_str(&quiet)),
                tag::TEA_OFF => i.setHidden(left.is_none()),
                tag::QUIET_OFF => i.setHidden(self.aide.quiet_until <= unix),
                _ => {}
            }
        }
    }

    pub(super) fn helper_on(&self, t: isize) -> bool {
        match t {
            tag::PEP..tag::PEP_END => Pep::ALL[(t - tag::PEP) as usize] == self.cfg.pep,
            tag::SOUNDS => self.cfg.sounds,
            tag::REMIND => self.cfg.remind,
            tag::AUTO_QUIET => self.cfg.auto_quiet,
            tag::UPDATES => self.cfg.updates,
            tag::LOGIN => matches!(self.helper.login, Some(State::On | State::Waiting)),
            _ => false,
        }
    }

    /// Menu commands; `false` means not ours.
    pub(super) fn helper_command(&mut self, t: isize) -> bool {
        let unix = Self::unix();
        match t {
            tag::QUIET_HOUR => self.aide.quiet_until = unix + 3600,
            tag::QUIET_EVENING => self.aide.quiet_until = aide::next_hour(unix, 19),
            tag::QUIET_MORNING => self.aide.quiet_until = aide::next_hour(unix, 8),
            tag::QUIET_OFF => self.aide.quiet_until = 0,
            tag::AUTO_QUIET => self.cfg.auto_quiet = !self.cfg.auto_quiet,
            tag::PEP..tag::PEP_END => self.cfg.pep = Pep::ALL[(t - tag::PEP) as usize],
            tag::TEA..tag::TEA_END => {
                self.aide.tea_at = unix + TEA[(t - tag::TEA) as usize] as i64 * 60;
                self.aide.ready = false;
                self.pet.brew();
            }
            tag::TEA_OFF => (self.aide.tea_at, self.aide.ready) = (0, false),
            tag::SOUNDS => self.cfg.sounds = !self.cfg.sounds,
            tag::REMIND => self.cfg.remind = !self.cfg.remind,
            tag::NOTE_OFF => self.cfg.note.clear(),
            tag::LOGIN => {
                let on = !matches!(autostart::state(), State::On | State::Waiting);
                self.helper.login = Some(autostart::set(on));
            }
            _ => return false,
        }
        (self.cfg.quiet_until, self.cfg.tea_at) = (self.aide.quiet_until, self.aide.tea_at);
        self.tune();
        self.pet.hush(self.aide.quiet(unix));
        self.word_helper();
        true
    }

    pub(super) fn set_note(&mut self, text: String) {
        self.cfg.note = text;
        self.cfg.save();
        self.tune();
        self.refresh_menu();
    }
}
