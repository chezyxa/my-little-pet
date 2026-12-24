//! The application: transparent windows, menu and main loop.

use crate::aide::Aide;
use crate::art;
use crate::bits;
use crate::canvas::Canvas;
use crate::character::{self, Character};
use crate::config::{self, Config};
use crate::guests::Status;
use crate::pet::{Accessory, Act, Costume, Effect, Pet, Trick};
use crate::sheet;
use crate::skins::{self, Library};
use crate::skins_menu;
use crate::stage::{Guests, Info};
use crate::sys::{self, Poller, Surf};
use crate::world::{Support, World};
use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_core_graphics::CGImage;
use objc2_foundation::*;
use objc2_quartz_core::kCAFilterNearest;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::Rc;
use std::time::Instant;

mod helper;
mod yard;

#[derive(Clone, Copy, PartialEq)]
enum Who {
    Pet,
    Ball,
}

enum Input {
    Down(Who),
    Up,
    Menu(isize),
    Note(String),
    Download,
}

thread_local! {
    // The queue decouples AppKit handlers from the main loop: a menu spins its own run loop.
    static INPUT: RefCell<Vec<Input>> = const { RefCell::new(Vec::new()) };
    static MENU: RefCell<Option<Retained<NSMenu>>> = const { RefCell::new(None) };
    /// Sign text: the dialog opens outside the main loop.
    static NOTE: RefCell<String> = const { RefCell::new(String::new()) };
}

fn push(i: Input) {
    INPUT.with_borrow_mut(|q| q.push(i));
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "LittlePetView"]
    #[ivars = Cell<Who>]
    struct SpriteView;

    impl SpriteView {
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _e: &NSEvent) {
            push(Input::Down(self.ivars().get()));
        }
        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _e: &NSEvent) {
            push(Input::Up);
        }
        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, e: &NSEvent) {
            if let Some(m) = MENU.with_borrow(|m| m.clone()) {
                NSMenu::popUpContextMenu_withEvent_forView(&m, e, self);
            }
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _e: Option<&NSEvent>) -> bool {
            true
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LittlePetMenuTarget"]
    struct MenuTarget;

    unsafe impl NSObjectProtocol for MenuTarget {}

    impl MenuTarget {
        #[unsafe(method(pick:))]
        fn pick(&self, item: &NSMenuItem) {
            if item.tag() == tag::NOTE {
                let old = NOTE.with_borrow(|n| n.clone());
                if let Some(n) = helper::ask_note(self.mtm(), &old) {
                    push(Input::Note(n));
                }
                return;
            }
            push(Input::Menu(item.tag()));
        }
    }
);

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    static kCGColorSpaceSRGB: *const c_void;
    fn CGColorSpaceCreateWithName(name: *const c_void) -> *const c_void;
    fn CGColorSpaceRelease(cs: *const c_void);
    fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bpc: usize, row: usize, cs: *const c_void, info: u32) -> *mut c_void;
    fn CGBitmapContextCreateImage(ctx: *mut c_void) -> *mut CGImage;
    fn CGContextRelease(ctx: *mut c_void);
    fn CGImageRelease(img: *mut CGImage);
}

struct Image(NonNull<CGImage>);

impl Image {
    fn new(px: &[[u8; 4]], w: i32, h: i32) -> Option<Image> {
        assert_eq!(px.len(), (w * h) as usize);
        let mut data = px.to_vec();
        unsafe {
            let cs = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
            // 1 = kCGImageAlphaPremultipliedLast (RGBA).
            let ctx = CGBitmapContextCreate(data.as_mut_ptr().cast(), w as usize, h as usize, 8, w as usize * 4, cs, 1);
            CGColorSpaceRelease(cs);
            if ctx.is_null() {
                return None;
            }
            let img = CGBitmapContextCreateImage(ctx);
            CGContextRelease(ctx);
            NonNull::new(img).map(Image)
        }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe { CGImageRelease(self.0.as_ptr()) }
    }
}

/// A transparent window above everything that holds a single sprite.
struct Overlay {
    win: Retained<NSPanel>,
    view: Retained<SpriteView>,
    canvas: Canvas,
    shown: Vec<[u8; 4]>,
    pos: (f64, f64),
    visible: bool,
    solid: bool,
}

impl Overlay {
    fn new(mtm: MainThreadMarker, who: Who, canvas: Canvas) -> Overlay {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(canvas.w as f64, canvas.h as f64));
        let win = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            frame,
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        unsafe { win.setReleasedWhenClosed(false) };
        win.setOpaque(false);
        win.setBackgroundColor(Some(&NSColor::clearColor()));
        win.setHasShadow(false);
        win.setHidesOnDeactivate(false);
        win.setIgnoresMouseEvents(true);
        // Above the Dock (20) and the menu bar (24), but below pop-up menus.
        win.setLevel(25);
        win.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        let view: Retained<SpriteView> = {
            let v = SpriteView::alloc(mtm).set_ivars(Cell::new(who));
            unsafe { msg_send![super(v), initWithFrame: frame] }
        };
        view.setWantsLayer(true);
        view.setLayerContentsRedrawPolicy(NSViewLayerContentsRedrawPolicy::Never);
        if let Some(l) = view.layer() {
            l.setMagnificationFilter(unsafe { kCAFilterNearest });
        }
        win.setContentView(Some(&view));
        Overlay { win, view, canvas, shown: vec![], pos: (f64::NAN, 0.0), visible: false, solid: false }
    }

    fn resize(&mut self, scale: f64) {
        self.win.setContentSize(NSSize::new(self.canvas.w as f64 * scale, self.canvas.h as f64 * scale));
        self.pos.0 = f64::NAN;
    }

    fn show(&mut self, on: bool) {
        if on != self.visible {
            self.visible = on;
            if on {
                self.win.orderFrontRegardless();
            } else {
                self.win.orderOut(None);
            }
        }
    }

    /// The window catches the mouse only when the cursor is on the sprite itself.
    fn set_solid(&mut self, on: bool) {
        if on != self.solid {
            self.solid = on;
            self.win.setIgnoresMouseEvents(!on);
        }
    }

    fn place(&mut self, x: f64, y: f64) {
        // Half a point is one physical Retina pixel.
        let p = ((x * 2.0).round() / 2.0, (y * 2.0).round() / 2.0);
        if p != self.pos {
            self.pos = p;
            self.win.setFrameOrigin(NSPoint::new(p.0, p.1));
        }
    }

    fn present(&mut self) {
        if self.shown == self.canvas.px {
            return;
        }
        self.shown.clone_from(&self.canvas.px);
        if let (Some(img), Some(layer)) = (Image::new(&self.canvas.px, self.canvas.w, self.canvas.h), self.view.layer()) {
            // A CGImage is valid layer contents; the layer retains it itself.
            unsafe { layer.setContents(Some(&*img.0.as_ptr().cast::<AnyObject>())) };
        }
    }
}

mod tag {
    pub const QUIT: isize = 1;
    pub const HIDE: isize = 2;
    pub const CALL: isize = 3;
    pub const BALL: isize = 4;
    pub const SURF: isize = 5;
    pub const NOTE: isize = 10;
    pub const NOTE_OFF: isize = 11;
    pub const SOUNDS: isize = 12;
    pub const REMIND: isize = 13;
    pub const LOGIN: isize = 14;
    pub const QUIET_MENU: isize = 20;
    pub const QUIET_HOUR: isize = 21;
    pub const QUIET_EVENING: isize = 22;
    pub const QUIET_MORNING: isize = 23;
    pub const QUIET_OFF: isize = 24;
    pub const AUTO_QUIET: isize = 25;
    pub const PEP: isize = 30;
    pub const PEP_END: isize = 33;
    pub const TEA_MENU: isize = 40;
    pub const TEA_OFF: isize = 41;
    pub const TEA: isize = 42;
    pub const TEA_END: isize = 46;
    pub const AUTO: isize = 99;
    pub const COSTUME: isize = 100;
    pub const ACCESSORY: isize = 200;
    pub const TRICK: isize = 300;
    pub const SURPRISE: isize = 350;
    /// Little scenes from `bits::MENU`.
    pub const BIT: isize = 351;
    pub const SIZE: isize = 400;
    pub const SIZE_END: isize = 420;
    pub const TRAIT: isize = 520;
    pub const DAYS: isize = 530;
    pub const KEEP: isize = 538;
    pub const FORGET: isize = 539;
    pub const GUESTS: isize = 540;
    pub const VISIT: isize = 541;
    pub const RECALL: isize = 542;
    pub const SEE_OFF: isize = 543;
    /// Submenu title and status line.
    pub const GUESTS_MENU: isize = 544;
    pub const GUESTS_INFO: isize = 545;
}

struct App {
    mtm: MainThreadMarker,
    pet: Pet,
    world: World,
    poll: Poller,
    cfg: Config,
    body: Overlay,
    ball: Overlay,
    yard: yard::Yard,
    aide: Aide,
    helper: helper::Helper,
    guests: Guests,
    guest: Option<Overlay>,
    /// What the menu shows about guests.
    guest_info: Info,
    /// During a visit the system must not put the timer to sleep.
    awake: Option<Retained<objc2::runtime::ProtocolObject<dyn NSObjectProtocol>>>,
    surf: Option<Surf>,
    items: Vec<Retained<NSMenuItem>>,
    skins: Library,
    status: Retained<NSStatusItem>,
    _target: Retained<MenuTarget>,
    start: Instant,
    last: f64,
    frame: u64,
    /// Running at a reduced frame rate.
    calm: bool,
    polled: f64,
    hidden: bool,
    asked_ax: bool,
    held: Option<(Who, f64, f64, f64)>,
    ball_prev: (f64, f64),
    log: bool,
    /// `PET_DEMO=2`: play every little scene in turn, two seconds each at most.
    demo: Option<(usize, f64)>,
    logged: Option<Act>,
    /// When the character wording in the menu was last updated.
    worded: f64,
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.win.close();
    }
}

fn build_menu(mtm: MainThreadMarker, target: &MenuTarget) -> (Retained<NSMenu>, Vec<Retained<NSMenuItem>>) {
    let items = RefCell::new(vec![]);
    let item = |menu: &NSMenu, title: &str, t: isize| {
        let i = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                Some(sel!(pick:)),
                ns_string!(""),
            )
        };
        i.setTag(t);
        unsafe { i.setTarget(Some(target)) };
        menu.addItem(&i);
        items.borrow_mut().push(i);
    };
    let menu = NSMenu::new(mtm);
    let sub = |title: &str| {
        let i = NSMenuItem::new(mtm);
        i.setTitle(&NSString::from_str(title));
        let m = NSMenu::new(mtm);
        i.setSubmenu(Some(&m));
        menu.addItem(&i);
        m
    };
    let line = |m: &NSMenu| m.addItem(&NSMenuItem::separatorItem(mtm));

    item(&menu, "Call to the cursor", tag::CALL);
    item(&menu, "Throw a ball", tag::BALL);
    let m = sub("Ask to");
    for (i, t) in Trick::ALL.iter().enumerate() {
        item(&m, t.label(), tag::TRICK + i as isize);
    }
    line(&m);
    item(&m, "Surprise me", tag::SURPRISE);
    for (i, b) in bits::MENU.iter().enumerate() {
        item(&m, b.label(), tag::BIT + i as isize);
    }
    let named = |t: isize| {
        if let Some(i) = menu.itemArray().lastObject() {
            i.setTag(t);
            items.borrow_mut().push(i);
        }
    };
    line(&menu);
    let m = sub("Tea timer");
    named(tag::TEA_MENU);
    for (i, n) in helper::TEA.iter().enumerate() {
        item(&m, &format!("{n} minutes"), tag::TEA + i as isize);
    }
    item(&m, "Cancel timer", tag::TEA_OFF);
    item(&menu, "Sign…", tag::NOTE);
    item(&menu, "Remove sign", tag::NOTE_OFF);
    let m = sub("Quiet mode");
    named(tag::QUIET_MENU);
    item(&m, "For an hour", tag::QUIET_HOUR);
    item(&m, "Until evening (19:00)", tag::QUIET_EVENING);
    item(&m, "Until morning (8:00)", tag::QUIET_MORNING);
    item(&m, "Turn off", tag::QUIET_OFF);
    line(&m);
    item(&m, "Automatically while the microphone is on", tag::AUTO_QUIET);
    let m = sub("Activity");
    for (i, p) in crate::pet::Pep::ALL.iter().enumerate() {
        item(&m, p.label(), tag::PEP + i as isize);
    }
    line(&menu);
    let m = sub("Costume");
    item(&m, "Changes outfits on its own", tag::AUTO);
    line(&m);
    for (i, c) in Costume::ALL.iter().enumerate() {
        item(&m, c.label(), tag::COSTUME + i as isize);
    }
    let m = sub("Accessory");
    for (i, a) in Accessory::ALL.iter().enumerate() {
        item(&m, a.label(), tag::ACCESSORY + i as isize);
    }
    let m = sub("Size");
    for (n, l) in [(2, "Small"), (3, "Medium"), (4, "Large"), (6, "Huge")] {
        item(&m, l, tag::SIZE + n);
    }
    let m = sub("Character");
    for i in 0..character::LINES as isize {
        item(&m, "", tag::TRAIT + i);
    }
    line(&m);
    item(&m, "", tag::DAYS);
    line(&m);
    // Reset only takes effect after a second, confirming choice.
    let again = NSMenuItem::new(mtm);
    again.setTitle(ns_string!("Start character over"));
    let sure = NSMenu::new(mtm);
    item(&sure, "No, keep it", tag::KEEP);
    item(&sure, "Yes, forget everything", tag::FORGET);
    again.setSubmenu(Some(&sure));
    m.addItem(&again);
    let m = sub("Guests");
    // We set item availability ourselves.
    m.setAutoenablesItems(false);
    if let Some(i) = menu.itemArray().lastObject() {
        i.setTag(tag::GUESTS_MENU);
        items.borrow_mut().push(i);
    }
    item(&m, "", tag::GUESTS_INFO);
    item(&m, "Go visiting", tag::VISIT);
    item(&m, "Call home", tag::RECALL);
    item(&m, "See the guest off", tag::SEE_OFF);
    line(&m);
    item(&m, "Allow guests from the local network", tag::GUESTS);
    line(&menu);
    item(&menu, "Sounds", tag::SOUNDS);
    item(&menu, "Remind me to take breaks", tag::REMIND);
    item(&menu, "Launch at login", tag::LOGIN);
    item(&menu, "Allow moving windows", tag::SURF);
    item(&menu, "Hide", tag::HIDE);
    line(&menu);
    item(&menu, "Quit", tag::QUIT);
    (menu, items.into_inner())
}

/// The pet's silhouette with cut-out eyes. macOS tints a template image itself: for a light bar,
/// a dark one, or an open menu.
fn icon_pixels() -> (i32, i32, Vec<crate::canvas::Rgba>) {
    let mut c = art::pet_canvas();
    sheet::portrait(&mut c, Costume::None);
    let eye = crate::canvas::color('k');
    let (w, h, z) = (26, 18, 2);
    let mut px = Vec::with_capacity((w * h * z * z) as usize);
    for y in 0..h * z {
        for x in 0..w * z {
            let (sx, sy) = (art::W / 2 - w / 2 + x / z, art::H - art::FEET_FROM_BOTTOM - h + 1 + y / z);
            let q = c.px[(sy * art::W + sx) as usize];
            // Only alpha matters; the translucent outline would blur the shape.
            px.push(if q[3] == 255 && Some(q) != eye { [0, 0, 0, 255] } else { [0; 4] });
        }
    }
    (w * z, h * z, px)
}

fn status_icon() -> Option<Retained<NSImage>> {
    let (w, h, px) = icon_pixels();
    let img = Image::new(&px, w, h)?;
    let size = NSSize::new(w as f64 / 2.0, h as f64 / 2.0);
    let icon = NSImage::initWithCGImage_size(NSImage::alloc(), unsafe { img.0.as_ref() }, size);
    icon.setTemplate(true);
    Some(icon)
}

impl App {
    fn new(mtm: MainThreadMarker) -> App {
        let cfg = Config::load();
        let mut world = World::default();
        let mut poll = Poller::new();
        poll.slow(&mut world, mtm, 0.0);
        poll.windows(&mut world);
        world.rebuild();
        let s = world.nearest_screen(1.0, 1.0);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let mut pet = Pet::new(s.x0 + s.w() * 0.6, s.y0 + 60.0, cfg.scale, seed);
        pet.auto_costume = cfg.auto;
        pet.costume = cfg.costume;
        pet.accessory = cfg.accessory;
        pet.character = Character::load(config::dir().join("character.txt"));

        let target: Retained<MenuTarget> = unsafe { msg_send![MenuTarget::alloc(mtm), init] };
        let (menu, items) = build_menu(mtm, &target);
        let status = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
        if let Some(b) = status.button(mtm) {
            b.setImage(status_icon().as_deref());
            b.setToolTip(Some(ns_string!("My little pet")));
        }
        status.setMenu(Some(&menu));
        let yard = yard::Yard::new(mtm, &menu, cfg.scale);
        MENU.set(Some(menu));

        let mut guests = Guests::new();
        guests.enable(cfg.guests, 0.0, &mut pet);
        let mut app = App {
            mtm,
            pet,
            world,
            poll,
            body: Overlay::new(mtm, Who::Pet, art::pet_canvas()),
            ball: Overlay::new(mtm, Who::Ball, art::ball_canvas()),
            yard,
            aide: Aide::new(cfg.quiet_until, cfg.tea_at),
            helper: helper::Helper::new(),
            guest_info: guests.info(),
            guests,
            guest: None,
            awake: None,
            surf: None,
            items,
            skins: Library::default(),
            status,
            _target: target,
            start: Instant::now(),
            last: 0.0,
            frame: 0,
            calm: false,
            polled: 0.0,
            hidden: false,
            asked_ax: false,
            held: None,
            ball_prev: (0.0, 0.0),
            log: std::env::var_os("PET_LOG").is_some(),
            demo: std::env::var("PET_DEMO").ok().map(|s| (0, s.parse().unwrap_or(f64::INFINITY))),
            logged: None,
            worded: 0.0,
            cfg,
        };
        app.body.resize(app.cfg.scale);
        app.ball.resize(app.cfg.scale);
        app.load_skins();
        app.tune();
        app.word_helper();
        app.refresh_menu();
        app
    }

    fn refresh_menu(&self) {
        self.refresh_character();
        for i in &self.items {
            let t = i.tag();
            let on = match t {
                tag::AUTO => self.cfg.auto,
                tag::SURF => self.cfg.surf,
                tag::GUESTS => self.cfg.guests,
                tag::HIDE => self.hidden,
                tag::COSTUME..tag::ACCESSORY => {
                    !self.cfg.auto && self.pet.skin.is_none() && Costume::ALL.get((t - tag::COSTUME) as usize) == Some(&self.cfg.costume)
                }
                tag::ACCESSORY..tag::TRICK => {
                    !self.cfg.auto && Accessory::ALL.get((t - tag::ACCESSORY) as usize) == Some(&self.cfg.accessory)
                }
                skins_menu::SKIN..skins_menu::END => {
                    let s = self.skins.skins.get((t - skins_menu::SKIN) as usize);
                    !self.cfg.auto && s.is_some() && s.map(|s| &s.stem) == self.pet.skin.as_ref().map(|s| &s.stem)
                }
                tag::SIZE..tag::SIZE_END => (t - tag::SIZE) as f64 == self.cfg.scale,
                _ => self.helper_item(i, t),
            };
            i.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
            self.guest_item(i, t);
        }
    }

    fn guest_item(&self, i: &NSMenuItem, t: isize) {
        let Info { on, online, peers, status } = self.guest_info;
        let title = |s: &str| i.setTitle(&NSString::from_str(s));
        match t {
            tag::GUESTS_MENU => title(match status {
                Status::Away => "Pet is away visiting",
                Status::Hosting => "Pet has a guest",
                _ => "Guests",
            }),
            tag::GUESTS_INFO => {
                i.setEnabled(false);
                title(&match status {
                    _ if !on => "Guests are off".into(),
                    _ if !online => "Network unavailable".into(),
                    Status::Away => "Pet is away visiting".into(),
                    Status::Hosting => "Pet has a guest".into(),
                    Status::Asking => "Knocking on a neighbour's door…".into(),
                    Status::Leaving => "Getting ready to visit…".into(),
                    Status::Home if peers == 0 => "No one nearby".into(),
                    Status::Home => format!("Ready to host: {peers}"),
                });
            }
            tag::VISIT => i.setEnabled(online && peers > 0 && status == Status::Home),
            tag::RECALL => i.setEnabled(matches!(status, Status::Asking | Status::Leaving | Status::Away)),
            tag::SEE_OFF => i.setEnabled(status == Status::Hosting),
            _ => {}
        }
    }

    /// The menu and staying awake follow the visit.
    fn guests_changed(&mut self) {
        let info = self.guests.info();
        if info == self.guest_info {
            return;
        }
        self.guest_info = info;
        self.refresh_menu();
        let process = NSProcessInfo::processInfo();
        if info.status == Status::Home {
            if let Some(a) = self.awake.take() {
                unsafe { process.endActivity(&a) };
            }
        } else if self.awake.is_none() {
            let how = NSActivityOptions::UserInitiatedAllowingIdleSystemSleep;
            self.awake = Some(process.beginActivityWithOptions_reason(how, ns_string!("Pet is away visiting")));
        }
    }

    /// Character lines: no action, hence grey; unused ones are hidden.
    fn refresh_character(&self) {
        let lines = self.pet.character.lines();
        for i in &self.items {
            let text = match i.tag() {
                tag::DAYS => Some(self.pet.character.together()),
                t @ tag::TRAIT..tag::DAYS => lines.get((t - tag::TRAIT) as usize).cloned(),
                _ => continue,
            };
            unsafe { i.setAction(None) };
            i.setHidden(text.is_none());
            i.setTitle(&NSString::from_str(&text.unwrap_or_default()));
        }
    }

    fn command(&mut self, t: isize) {
        let (cx, cy) = self.world.cursor;
        match t {
            tag::QUIT => {
                // Say goodbye: guest and host learn at once, not by timeout.
                self.guests.enable(false, self.last, &mut self.pet);
                self.surf = None;
                self.pet.character.save();
                NSApplication::sharedApplication(self.mtm).terminate(None);
            }
            tag::HIDE => self.hidden = !self.hidden,
            tag::CALL => {
                self.hidden = false;
                if !self.guests.away() {
                    self.pet.call_to(cx, cy + 60.0);
                }
                self.guests.recall(self.last);
            }
            tag::BALL => {
                self.pet.character.played();
                self.pet.throw_ball(cx, cy + 40.0);
            }
            tag::FORGET => self.pet.character.reset(),
            tag::GUESTS => {
                self.cfg.guests = !self.cfg.guests;
                self.guests.enable(self.cfg.guests, self.last, &mut self.pet);
            }
            tag::VISIT => {
                self.hidden = false;
                self.guests.go(self.last, &self.pet);
            }
            tag::RECALL => self.guests.recall(self.last),
            tag::SEE_OFF => self.guests.see_off(self.last),
            tag::SURF => {
                self.cfg.surf = !self.cfg.surf;
                if self.cfg.surf && !sys::accessibility() && !self.asked_ax {
                    self.asked_ax = true;
                    sys::ask_accessibility();
                }
            }
            tag::AUTO => {
                self.cfg.auto = !self.cfg.auto;
                self.pet.auto_costume = self.cfg.auto;
                (self.cfg.costume, self.cfg.accessory) = (self.pet.costume, self.pet.accessory);
                self.cfg.skin = self.pet.skin.as_ref().map_or(String::new(), |s| s.stem.clone());
            }
            tag::COSTUME..tag::ACCESSORY => {
                if let Some(c) = Costume::ALL.get((t - tag::COSTUME) as usize) {
                    self.dress(*c, self.pet.accessory);
                }
            }
            tag::ACCESSORY..tag::TRICK => {
                if let Some(a) = Accessory::ALL.get((t - tag::ACCESSORY) as usize) {
                    match self.pet.skin.clone() {
                        Some(s) => self.dress_skin(s, *a),
                        None => self.dress(self.pet.costume, *a),
                    }
                }
            }
            skins_menu::FIRST..skins_menu::END => self.skin_command(t),
            tag::SURPRISE..tag::SIZE => {
                if self.pet.support.is_some() {
                    self.pet.character.played();
                    match bits::MENU.get((t - tag::BIT) as usize) {
                        Some(b) if t >= tag::BIT => self.pet.show_bit(*b, &self.world),
                        _ => self.pet.play_bit(&self.world),
                    }
                }
            }
            tag::TRICK..tag::SURPRISE => {
                if let Some(k) = Trick::ALL.get((t - tag::TRICK) as usize) {
                    self.pet.character.played();
                    self.pet.trick(*k, &self.world);
                }
            }
            tag::SIZE..tag::SIZE_END => {
                self.cfg.scale = (t - tag::SIZE) as f64;
                self.pet.scale = self.cfg.scale;
                self.body.resize(self.cfg.scale);
                self.ball.resize(self.cfg.scale);
                self.yard.resize(self.cfg.scale);
                self.tune();
                self.yard.settle(&mut self.world, self.cfg.scale);
                self.guest = None;
            }
            _ => {
                self.helper_command(t);
            }
        }
        self.cfg.save();
        self.refresh_menu();
    }

    /// Choosing by hand turns off automatic outfit changes.
    fn dress(&mut self, c: Costume, a: Accessory) {
        self.cfg.auto = false;
        self.pet.auto_costume = false;
        (self.cfg.costume, self.cfg.accessory) = (c, a);
        self.cfg.skin.clear();
        self.pet.wear(c, a);
    }

    fn dress_skin(&mut self, s: Rc<skins::Skin>, a: Accessory) {
        self.cfg.auto = false;
        self.pet.auto_costume = false;
        (self.cfg.costume, self.cfg.accessory) = (Costume::None, a);
        self.cfg.skin = s.stem.clone();
        self.pet.wear_skin(s, a);
    }

    fn skin_command(&mut self, t: isize) {
        match t {
            skins_menu::FOLDER => {
                let dir = config::dir().join("costumes");
                match skins::prepare(&dir) {
                    Ok(()) => skins_menu::open(&dir),
                    Err(e) => eprintln!("could not create the costumes folder: {e}"),
                }
                self.load_skins();
            }
            skins_menu::RELOAD => self.load_skins(),
            _ => {
                if let Some(s) = self.skins.skins.get((t - skins_menu::SKIN) as usize) {
                    self.dress_skin(s.clone(), self.pet.accessory);
                }
            }
        }
    }

    /// Rereads the costumes folder and updates the menu. Files are read only here.
    fn load_skins(&mut self) {
        self.skins = Library::load(&config::dir().join("costumes"));
        self.pet.skins = self.skins.skins.clone();
        // The name stays in the settings: once fixed, the file is worn again.
        let worn = match &self.pet.skin {
            _ if !self.cfg.auto => self.cfg.skin.clone(),
            Some(s) => s.stem.clone(),
            None => String::new(),
        };
        self.pet.skin = self.skins.find(&worn);
        if self.pet.skin.is_some() {
            self.pet.costume = Costume::None;
        }
        // The section lives in the same submenu as "Changes outfits on its own".
        let menu = self.items.iter().find(|i| i.tag() == tag::AUTO).and_then(|i| unsafe { i.menu() });
        if let Some(m) = menu {
            self.items.retain(|i| !(skins_menu::FIRST..skins_menu::END).contains(&i.tag()));
            self.items.extend(skins_menu::rebuild(self.mtm, &m, &self._target, &self.skins));
        }
    }

    /// Pause before the next frame: 60 fps in motion, fewer when the pet stays put.
    fn pace(&mut self) -> f64 {
        let (cx, cy) = self.world.cursor;
        let p = &self.pet;
        let still = p.act.grounded() && !matches!(p.act, Act::Walk | Act::Run | Act::Skate | Act::Surf | Act::Kick);
        let still = still && !matches!(p.act, Act::Bit(b) if b.drift(0.5) != 0.0);
        let near = (cx - p.x).hypot(cy - p.y) < 120.0 && self.world.idle < 2.0;
        let riding = matches!(p.support, Some(Support::Window(_))) && NSEvent::pressedMouseButtons() != 0;
        let busy = self.held.is_some() || p.ball.active || near || riding || self.guests.lively();
        let pause = if self.hidden || self.guests.away() {
            0.25
        } else if busy || !still {
            1.0 / 60.0
        } else if matches!(p.act, Act::Sleep | Act::Home) {
            1.0 / 8.0
        } else {
            // Poses change 12 times a second, so drawing more often is pointless.
            1.0 / 15.0
        };
        self.calm = pause > 0.02;
        pause
    }

    fn tick(&mut self) {
        let now = self.start.elapsed().as_secs_f64();
        self.frame += 1;
        let inputs = INPUT.take();
        // At rest frames are rare, so the time step is longer too.
        let dt = (now - self.last).clamp(0.0, if self.calm { 0.1 } else { 0.05 });
        let second = now.floor() != self.last.floor();
        self.last = now;

        self.poll.fast(&mut self.world);
        if second {
            let apps = self.poll.apps;
            self.poll.slow(&mut self.world, self.mtm, now);
            self.world.can_move_windows &= self.cfg.surf;
            self.yard.settle(&mut self.world, self.cfg.scale);
            if apps != self.poll.apps {
                self.pet.app_event(self.poll.apps > apps);
                // The very first poll is not an app launch.
                if apps != 0 && self.poll.apps > apps {
                    self.pet.character.app_opened();
                }
            }
            self.help(now);
            self.pet.character.observe(now, &self.world, self.surf.is_some());
            if now - self.worded >= 60.0 {
                self.worded = now;
                self.refresh_character();
            }
        }
        for i in inputs {
            match i {
                Input::Menu(t) => self.command(t),
                Input::Note(n) => self.set_note(n),
                Input::Download => self.downloaded(),
                Input::Down(who) => {
                    let (x, y) = self.world.cursor;
                    self.held = Some((who, x, y, now));
                    if who == Who::Ball {
                        self.pet.ball.held = true;
                        self.ball_prev = (x, y);
                    }
                }
                Input::Up => self.release(now),
            }
        }
        self.guests.poll(now, &mut self.pet, self.hidden);
        self.guests_changed();
        if self.hidden || self.guests.away() {
            self.surf = None;
            self.guest = None;
            self.body.show(false);
            self.ball.show(false);
            self.render_note(false);
            if self.hidden {
                self.yard.hide();
            } else {
                // The owner is away visiting, but the house and flower stay in place.
                if now - self.polled >= 1.0 {
                    self.polled = now;
                    self.poll.windows(&mut self.world);
                    self.world.rebuild();
                }
                self.yard.render(&self.pet, &mut self.world, &self.poll);
            }
            return;
        }
        let buttons = NSEvent::pressedMouseButtons();
        if self.held.is_some_and(|h| now - h.3 > 0.1) && buttons & 1 == 0 {
            self.release(now);
        }
        self.drag(dt);

        // Poll windows more often only while they are probably being moved with the pet on top.
        let riding = matches!(self.pet.support, Some(Support::Window(_)));
        let moving = self.surf.is_some() || (riding && buttons & 1 == 1);
        let every = if moving { 0.0 } else if self.calm { 0.24 } else { 0.1 };
        if now - self.polled >= every {
            self.polled = now;
            self.poll.windows(&mut self.world);
            self.world.rebuild();
        }

        if !self.guests.frame(now, dt, &mut self.pet, &mut self.world) {
            self.demo();
            self.pet.update(&self.world, dt);
            self.react();
        }
        self.listen(now);
        for e in std::mem::take(&mut self.pet.effects) {
            match e {
                Effect::SurfOffset(id, dx) => {
                    if self.surf.as_ref().is_none_or(|s| s.id != id) {
                        self.surf = self.world.window(id).and_then(|w| Surf::start(&w));
                    }
                    match &mut self.surf {
                        // The user has grabbed the mouse, so stay out of the way.
                        Some(_) if buttons != 0 => self.pet.dur = 0.0,
                        Some(s) => s.offset(dx),
                        None => self.pet.dur = 0.0,
                    }
                }
                Effect::SurfEnd => self.surf = None,
                Effect::Home(e) => self.yard.apply(e, &mut self.world, self.cfg.scale),
            }
        }
        if self.log && self.logged != Some(self.pet.act) {
            self.logged = Some(self.pet.act);
            println!("{now:7.1} {:?} x={:.0} y={:.0} {:?} {:?}", self.pet.act, self.pet.x, self.pet.y, self.pet.support, self.pet.costume);
        }
        self.render();
    }

    fn demo(&mut self) {
        let Some((n, secs)) = &mut self.demo else { return };
        let playing = matches!(self.pet.act, Act::Bit(_)) && self.pet.t < *secs;
        if !playing && self.pet.support.is_some() && self.pet.act != Act::Held {
            let b = bits::Bit::ALL[*n % bits::Bit::ALL.len()];
            *n += 1;
            self.pet.show_bit(b, &self.world);
        }
    }

    fn release(&mut self, now: f64) {
        let Some((who, x, y, t0)) = self.held.take() else { return };
        match who {
            Who::Ball => {
                self.pet.ball.held = false;
                self.pet.character.played();
                if now - t0 < 0.25 && self.pet.ball.vx.hypot(self.pet.ball.vy) < 60.0 {
                    self.pet.ball.vy = -420.0;
                    self.pet.ball.vx = 140.0;
                }
            }
            Who::Pet if self.pet.act == Act::Held => self.pet.release(),
            Who::Pet => {
                let (cx, cy) = self.world.cursor;
                if (cx - x).hypot(cy - y) < 6.0 {
                    self.pet.poke();
                }
            }
        }
    }

    fn drag(&mut self, dt: f64) {
        let Some((who, x, y, _)) = self.held else { return };
        let (cx, cy) = self.world.cursor;
        match who {
            Who::Pet => {
                if self.pet.act != Act::Held && (cx - x).hypot(cy - y) > 5.0 {
                    self.pet.grab();
                }
                if self.pet.act == Act::Held {
                    self.pet.drag(cx, cy, dt);
                }
            }
            Who::Ball => {
                let b = &mut self.pet.ball;
                let k = (dt * 14.0).min(1.0);
                let d = dt.max(0.004);
                b.vx += (((cx - self.ball_prev.0) / d).clamp(-1600.0, 1600.0) - b.vx) * k;
                b.vy += (((cy - self.ball_prev.1) / d).clamp(-1600.0, 1600.0) - b.vy) * k;
                (b.x, b.y) = (cx, cy + 5.0 * self.pet.scale);
                self.ball_prev = (cx, cy);
            }
        }
    }

    fn render(&mut self) {
        let s = self.cfg.scale;
        let top = self.poll.primary_h;
        let full = self.poll.fullscreen_at(self.pet.x, self.pet.y);
        self.body.show(!full);
        let (cx, cy) = self.world.cursor;
        let holding = |w: Who| self.held.is_some_and(|h| h.0 == w);
        let (hold_pet, hold_ball) = (holding(Who::Pet), holding(Who::Ball));
        self.body.set_solid(hold_pet || self.pet.hit(cx, cy));
        // Physics runs at 60 fps, drawing at 30.
        if self.calm || self.frame % 2 == 0 || self.body.shown.is_empty() {
            art::draw(&mut self.body.canvas, &self.pet, &self.world);
            self.body.present();
        }
        self.body.place(
            self.pet.x - art::W as f64 * s / 2.0,
            top - self.pet.y - art::FEET_FROM_BOTTOM as f64 * s,
        );

        let b = self.pet.ball;
        if b.active {
            art::draw_ball(&mut self.ball.canvas, b.spin);
            self.ball.present();
            self.ball.place(b.x - 6.0 * s, top - b.y - 3.0 * s);
            let near = (cx - b.x).hypot(cy - (b.y - 5.0 * s)) < 7.0 * s;
            self.ball.set_solid(hold_ball || near);
        }
        self.ball.show(b.active && !full);
        self.render_note(!full);
        self.yard.render(&self.pet, &mut self.world, &self.poll);
        self.render_guest();
    }

    /// The guest window exists only while the guest is here; it never catches the mouse.
    fn render_guest(&mut self) {
        let Some(g) = &self.guests.guest else {
            self.guest = None;
            return;
        };
        let s = self.cfg.scale;
        let full = self.poll.fullscreen_at(g.pet.x, g.pet.y);
        let o = self.guest.get_or_insert_with(|| {
            let mut o = Overlay::new(self.mtm, Who::Pet, art::pet_canvas());
            o.resize(s);
            o
        });
        if self.calm || self.frame % 2 == 0 || o.shown.is_empty() {
            art::draw(&mut o.canvas, &g.pet, &self.world);
            o.present();
        }
        o.place(
            g.pet.x - art::W as f64 * s / 2.0,
            self.poll.primary_h - g.pet.y - art::FEET_FROM_BOTTOM as f64 * s,
        );
        o.show(!full);
    }
}

/// Do not let two pets run at once.
fn single_instance() -> Option<std::fs::File> {
    use std::os::fd::AsRawFd;
    std::fs::create_dir_all(config::dir()).ok()?;
    let f = std::fs::File::create(config::dir().join("lock")).ok()?;
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(f)
}

pub fn run() {
    let Some(_lock) = single_instance() else {
        eprintln!("The pet is already walking around the desktop.");
        return;
    };
    let mtm = MainThreadMarker::new().expect("must run on the main thread");
    let ns = NSApplication::sharedApplication(mtm);
    ns.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    ns.finishLaunching();
    let app = Rc::new(RefCell::new(App::new(mtm)));
    let block = RcBlock::new(move |t: NonNull<NSTimer>| {
        autoreleasepool(|_| {
            if let Ok(mut a) = app.try_borrow_mut() {
                a.tick();
                let pause = a.pace();
                if a.calm {
                    // Push the next firing back so the CPU is not woken for nothing.
                    let next = NSDate::dateWithTimeIntervalSinceNow(pause);
                    unsafe { t.as_ref() }.setFireDate(&next);
                }
            }
        })
    });
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(1.0 / 60.0, true, &block) };
    // Common modes: the pet does not freeze while a menu is open.
    unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    ns.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_icon_is_a_two_tone_silhouette_with_eyes() {
        let (w, h, px) = icon_pixels();
        assert!(px.iter().all(|p| *p == [0, 0, 0, 255] || *p == [0; 4]));
        let row = |y: i32| (0..w).map(|x| if px[(y * w + x) as usize][3] > 0 { '#' } else { '.' }).collect::<String>();
        let art: Vec<_> = (0..h).step_by(2).map(row).collect();
        println!("{}", art.join("\n"));
        // Somewhere two holes are surrounded by the body.
        assert!(art.iter().any(|r| r.trim_matches('.').split('#').filter(|s| !s.is_empty()).count() == 2));
    }
}
