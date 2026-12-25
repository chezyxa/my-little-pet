//! The settings window. Controls carry the same tags as the menu, so both go through `App::command`.
//! It is built on first opening; pages are laid out by hand in flipped views.

use super::*;
use crate::aide;
use crate::autostart::State;
use crate::{finds::{self, Rarity, Spot}, home};
use crate::pet::Pep;
use crate::skins::Skin;

const W: f64 = 580.0;
const H: f64 = 430.0;
/// Right edge of the captions and left edge of the controls.
const CAPTION: f64 = 146.0;
const LEFT: f64 = 158.0;
/// The number of the About page.
pub const ABOUT: isize = 5;
const WIDTH: f64 = W - LEFT - 28.0;

pub const SIZES: [(isize, &str); 4] = [(2, "Small"), (3, "Medium"), (4, "Large"), (6, "Huge")];

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "LittlePetPage"]
    struct Flipped;

    impl Flipped {
        #[unsafe(method(isFlipped))]
        fn flipped(&self) -> bool {
            true
        }
    }
);

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

fn set(l: &NSTextField, s: &str) {
    // Comparing first keeps the window from redrawing every second.
    if l.stringValue().to_string() != s {
        l.setStringValue(&NSString::from_str(s));
    }
}

/// Rarities have the colours players are used to.
fn tint(r: Rarity) -> Retained<NSColor> {
    match r {
        Rarity::Common => NSColor::secondaryLabelColor(),
        Rarity::Uncommon => NSColor::systemGreenColor(),
        Rarity::Rare => NSColor::systemBlueColor(),
        Rarity::Epic => NSColor::systemPurpleColor(),
        Rarity::Legendary => NSColor::systemOrangeColor(),
    }
}

/// A small centred label.
fn small(mtm: MainThreadMarker, s: &str, at: NSRect) -> Retained<NSTextField> {
    let l = NSTextField::labelWithString(&NSString::from_str(s), mtm);
    l.setAlignment(NSTextAlignment::Center);
    l.setFont(Some(&NSFont::systemFontOfSize(10.0)));
    l.setFrame(at);
    l
}

/// A page under construction: `y` is where the next row goes.
struct Page<'a> {
    mtm: MainThreadMarker,
    target: &'a MenuTarget,
    view: Retained<Flipped>,
    y: f64,
    buttons: Vec<Retained<NSButton>>,
}

impl<'a> Page<'a> {
    fn new(mtm: MainThreadMarker, target: &'a MenuTarget, w: f64, h: f64) -> Page<'a> {
        let view: Retained<Flipped> = unsafe { msg_send![Flipped::alloc(mtm), initWithFrame: rect(0.0, 0.0, w, h)] };
        Page { mtm, target, view, y: 26.0, buttons: vec![] }
    }

    fn caption(&self, s: &str) {
        let l = NSTextField::labelWithString(&NSString::from_str(s), self.mtm);
        l.setAlignment(NSTextAlignment::Right);
        l.setFrame(rect(8.0, self.y, CAPTION - 8.0, 18.0));
        self.view.addSubview(&l);
    }

    /// Wrapping text; `lines` is the space it may take.
    fn text(&mut self, s: &str, lines: usize, small: bool) -> Retained<NSTextField> {
        let l = NSTextField::wrappingLabelWithString(&NSString::from_str(s), self.mtm);
        l.setSelectable(false);
        let h = if small {
            l.setFont(Some(&NSFont::systemFontOfSize(11.0)));
            l.setTextColor(Some(&NSColor::secondaryLabelColor()));
            14.0
        } else {
            17.0
        } * lines as f64;
        l.setFrame(rect(LEFT, self.y, WIDTH, h));
        self.view.addSubview(&l);
        self.y += h + 6.0;
        l
    }

    fn check(&mut self, title: &str, tag: isize, hint: &str) {
        let b = unsafe { NSButton::checkboxWithTitle_target_action(&NSString::from_str(title), Some(self.target), Some(sel!(press:)), self.mtm) };
        b.setTag(tag);
        b.setFrame(rect(LEFT - 2.0, self.y - 1.0, WIDTH, 20.0));
        self.view.addSubview(&b);
        self.buttons.push(b);
        self.y += 22.0;
        if !hint.is_empty() {
            let lines = hint.lines().count();
            let l = self.text(hint, lines, true);
            l.setFrameOrigin(NSPoint::new(LEFT + 18.0, l.frame().origin.y));
        }
        self.y += 6.0;
    }

    /// Push buttons in one line, starting at `x`.
    fn row(&mut self, mut x: f64, all: &[(&str, isize)]) {
        for (title, tag) in all {
            let b = unsafe { NSButton::buttonWithTitle_target_action(&NSString::from_str(title), Some(self.target), Some(sel!(press:)), self.mtm) };
            b.setTag(*tag);
            b.sizeToFit();
            let s = b.frame().size;
            b.setFrameOrigin(NSPoint::new(x, self.y - 4.0));
            x += s.width + 6.0;
            self.view.addSubview(&b);
            self.buttons.push(b);
        }
        self.y += 34.0;
    }

    fn segments(&mut self, tag: isize, labels: &[&str]) -> Retained<NSSegmentedControl> {
        let names: Vec<_> = labels.iter().map(|s| NSString::from_str(s)).collect();
        let c = unsafe {
            NSSegmentedControl::segmentedControlWithLabels_trackingMode_target_action(
                &NSArray::from_retained_slice(&names),
                NSSegmentSwitchTracking::SelectOne,
                Some(self.target),
                Some(sel!(segment:)),
                self.mtm,
            )
        };
        c.setTag(tag);
        c.sizeToFit();
        c.setFrameOrigin(NSPoint::new(LEFT, self.y - 4.0));
        self.view.addSubview(&c);
        self.y += 40.0;
        c
    }
}

/// The pet in a given outfit, for a button.
fn thumb(costume: Costume, accessory: Accessory, skin: Option<Rc<Skin>>) -> Option<Retained<NSImage>> {
    let mut p = Pet::new(0.0, 0.0, 3.0, 1);
    p.act = Act::Idle;
    (p.costume, p.accessory, p.skin) = (costume, accessory, skin);
    let mut c = art::pet_canvas();
    art::draw(&mut c, &p, &World::default());
    let (w, h, z) = (38, 32, 3);
    let (x0, y0) = (art::W / 2 - w / 2, art::H - art::FEET_FROM_BOTTOM - h + 2);
    let px: Vec<_> = (0..w * z * h * z).map(|k| c.px[((y0 + k / (w * z) / z) * art::W + x0 + k % (w * z) / z) as usize]).collect();
    let img = Image::new(&px, w * z, h * z)?;
    // One and a half points per pixel is exactly three pixels on Retina.
    let size = NSSize::new(w as f64 * 1.5, h as f64 * 1.5);
    Some(NSImage::initWithCGImage_size(NSImage::alloc(), unsafe { img.0.as_ref() }, size))
}

const CELL: (f64, f64) = (98.0, 78.0);
const COLUMNS: usize = 5;

pub struct Prefs {
    pub win: Retained<NSWindow>,
    tabs: Retained<NSTabViewController>,
    buttons: Vec<Retained<NSButton>>,
    /// Outfit buttons; rebuilt together with the costumes folder.
    outfits: Vec<Retained<NSButton>>,
    wardrobe: Retained<NSScrollView>,
    size: Retained<NSSegmentedControl>,
    pep: Retained<NSSegmentedControl>,
    note: Retained<NSTextField>,
    /// What the sign said when the field was last filled in.
    noted: String,
    quiet: Retained<NSTextField>,
    tea: Retained<NSTextField>,
    traits: Retained<NSTextField>,
    days: Retained<NSTextField>,
    records: Retained<NSTextField>,
    /// The collection: picture, caption and the count they show.
    finds: Vec<(Retained<NSImageView>, Retained<NSTextField>, Option<u32>)>,
    found: Retained<NSTextField>,
    /// The heading and the progress of every place.
    spots: Vec<Retained<NSTextField>>,
    shelf: Retained<NSScrollView>,
    gifts: Retained<NSTextField>,
    version: Retained<NSTextField>,
}

impl Prefs {
    fn new(mtm: MainThreadMarker, target: &MenuTarget) -> Prefs {
        let page = || Page::new(mtm, target, W, H);

        let mut g = page();
        g.caption("Size:");
        let size = g.segments(tag::SIZE, &SIZES.map(|s| s.1));
        g.caption("Activity:");
        let pep = g.segments(tag::PEP, &Pep::ALL.map(|p| p.label()));
        g.caption("Behaviour:");
        g.check("Sounds", tag::SOUNDS, "Quiet steps, bubbles and a chime when the tea is ready.");
        g.y += 10.0;
        g.caption("System:");
        g.check("Launch at login", tag::LOGIN, "");
        g.row(LEFT, &[("Allow in Login Items…", tag::OPEN_LOGIN)]);

        let mut o = page();
        o.y = 18.0;
        o.check("Changes outfits on its own", tag::AUTO, "Choosing an outfit below turns this off.");
        for b in &o.buttons {
            b.setFrameOrigin(NSPoint::new(24.0, b.frame().origin.y));
        }
        for v in o.view.subviews().iter().skip(1) {
            v.setFrameOrigin(NSPoint::new(44.0, v.frame().origin.y));
        }
        let wardrobe = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), rect(24.0, o.y, W - 48.0, H - o.y - 56.0));
        wardrobe.setHasVerticalScroller(true);
        wardrobe.setBorderType(NSBorderType::LineBorder);
        o.view.addSubview(&wardrobe);
        o.y = H - 40.0;
        o.row(24.0, &[("Open Costumes Folder", skins_menu::FOLDER), ("Reload Costumes", skins_menu::RELOAD)]);

        let mut f = page();
        f.caption("Tea timer:");
        let min = helper::TEA.map(|n| format!("{n} min"));
        let mut all: Vec<(&str, isize)> = min.iter().zip(tag::TEA..).map(|(s, t)| (s.as_str(), t)).collect();
        all.push(("Cancel", tag::TEA_OFF));
        f.row(LEFT, &all);
        let tea = f.text("", 1, true);
        f.y += 14.0;
        f.caption("Quiet mode:");
        f.row(LEFT, &[("For an Hour", tag::QUIET_HOUR), ("Until 19:00", tag::QUIET_EVENING), ("Until 8:00", tag::QUIET_MORNING), ("Turn Off", tag::QUIET_OFF)]);
        let quiet = f.text("", 1, true);
        f.y += 4.0;
        f.check("Turn on while the microphone is in use", tag::AUTO_QUIET, "The pet sleeps through your calls. It never hears the sound itself.");
        f.y += 8.0;
        f.caption("Breaks:");
        f.check("Remind me to take breaks", tag::REMIND, "The pet yawns and stretches after 50 minutes of work.");
        f.y += 8.0;
        f.caption("Sign:");
        let note = NSTextField::initWithFrame(NSTextField::alloc(mtm), rect(LEFT, f.y - 3.0, WIDTH, 24.0));
        note.setPlaceholderString(Some(ns_string!("What should the sign say?")));
        note.setTag(tag::NOTE_SET);
        unsafe {
            note.setTarget(Some(target));
            note.setAction(Some(sel!(press:)));
        }
        if let Some(c) = note.cell() {
            // Return hangs the sign up; merely leaving the field does not.
            c.setSendsActionOnEndEditing(false);
        }
        f.view.addSubview(&note);
        f.y += 34.0;
        f.row(LEFT, &[("Hang It Up", tag::NOTE_SET), ("Remove", tag::NOTE_OFF)]);
        f.text("Up to 120 characters, stored only on this Mac.", 1, true);

        let mut c = page();
        c.caption("History:");
        let days = c.text("", 2, false);
        c.text("The character grows out of your habits: when you work, what you do and how you treat the pet. It settles in about a month. Only the traits are stored, not what you did.", 3, true);
        c.y += 12.0;
        c.caption("Your pet is:");
        let traits = c.text("", character::LINES, false);
        c.caption("Games:");
        let records = c.text("", 2, false);
        c.y = H - 44.0;
        c.row(LEFT, &[("Start a New Life…", tag::NEW_LIFE_ASK)]);

        let mut v = page();
        v.y = 16.0;
        let wide = |l: &NSTextField| {
            let r = l.frame();
            l.setFrame(rect(28.0, r.origin.y, W - 56.0, r.size.height));
        };
        let found = v.text("", 1, false);
        wide(&found);
        wide(&v.text("Every place has its own set. Repeats are not wasted: each one makes the missing finds likelier. It is all pretend, your files are never touched.", 2, true));
        v.y += 4.0;
        // The columns are the same in every set, so the rarities are named once.
        let (left, cw) = (24.0, (W - 48.0 - 16.0) / finds::SET as f64);
        for (k, r) in finds::RARITIES.into_iter().enumerate() {
            let l = small(mtm, r.label(), rect(left + k as f64 * cw, v.y, cw, 15.0));
            l.setTextColor(Some(&tint(r)));
            v.view.addSubview(&l);
        }
        v.y += 19.0;
        let shelf = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), rect(left, v.y, W - 48.0, H - v.y - 52.0));
        shelf.setHasVerticalScroller(true);
        shelf.setBorderType(NSBorderType::LineBorder);
        let mut p = Page::new(mtm, target, shelf.contentSize().width, 0.0);
        p.y = 10.0;
        let (mut finds, mut spots) = (vec![], vec![]);
        for s in Spot::ALL {
            let l = NSTextField::labelWithString(ns_string!(""), mtm);
            l.setFont(Some(&NSFont::boldSystemFontOfSize(12.0)));
            l.setFrame(rect(12.0, p.y, W - 90.0, 17.0));
            p.view.addSubview(&l);
            spots.push(l);
            let l = small(mtm, s.hint(), rect(12.0, p.y + 17.0, W - 90.0, 15.0));
            l.setAlignment(NSTextAlignment::Left);
            l.setFont(Some(&NSFont::systemFontOfSize(11.0)));
            l.setTextColor(Some(&NSColor::secondaryLabelColor()));
            p.view.addSubview(&l);
            p.y += 40.0;
            for (k, i) in s.range().enumerate() {
                let x = k as f64 * cw;
                let pic = NSImageView::initWithFrame(NSImageView::alloc(mtm), rect(x + (cw - 33.0) / 2.0, p.y, 33.0, 33.0));
                let name = small(mtm, "", rect(x, p.y + 36.0, cw, 28.0));
                name.setTextColor(Some(&tint(finds::rarity(i))));
                name.setMaximumNumberOfLines(2);
                name.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
                p.view.addSubview(&pic);
                p.view.addSubview(&name);
                finds.push((pic, name, None));
            }
            p.y += 74.0;
        }
        p.view.setFrameSize(NSSize::new(shelf.contentSize().width, p.y));
        shelf.setDocumentView(Some(&p.view));
        v.view.addSubview(&shelf);
        v.y = H - 44.0;
        let gifts = v.text("", 2, true);
        wide(&gifts);

        let mut a = page();
        if let Some(i) = thumb(Costume::None, Accessory::None, None) {
            i.setSize(NSSize::new(152.0, 128.0));
            let iv = NSImageView::imageViewWithImage(&i, mtm);
            iv.setFrame(rect((W - 152.0) / 2.0, 12.0, 152.0, 128.0));
            a.view.addSubview(&iv);
        }
        a.y = 152.0;
        let line = |a: &mut Page, s: &str, lines: usize, small: bool| {
            let l = a.text(s, lines, small);
            l.setAlignment(NSTextAlignment::Center);
            let r = l.frame();
            l.setFrame(rect(60.0, r.origin.y, W - 120.0, r.size.height));
            l
        };
        line(&mut a, "My little pet", 1, false).setFont(Some(&NSFont::boldSystemFontOfSize(14.0)));
        let version = line(&mut a, "", 1, true);
        a.y += 6.0;
        a.row(0.0, &[("Check for Updates", tag::UPDATE)]);
        a.check("Check for updates once a day", tag::UPDATES, "");
        if let Some(b) = a.buttons.last() {
            b.sizeToFit();
            b.setFrameOrigin(NSPoint::new((W - b.frame().size.width) / 2.0, b.frame().origin.y));
        }
        a.y += 6.0;
        line(&mut a, "A fan project made for fun. Not affiliated with, endorsed by, or sponsored by Anthropic or any other brand. All names and trademarks belong to their respective owners.", 3, true);
        a.y += 10.0;
        let from = a.buttons.len();
        a.row(0.0, &[("Project on GitHub", tag::OPEN_SITE), ("Open Settings Folder", tag::OPEN_DIR)]);
        let row = &a.buttons[from..];
        if let Some(end) = row.last().map(|b| b.frame().origin.x + b.frame().size.width) {
            for b in row {
                let p = b.frame().origin;
                b.setFrameOrigin(NSPoint::new(p.x + (W - end) / 2.0, p.y));
            }
        }

        let tabs = NSTabViewController::new(mtm);
        tabs.setTabStyle(NSTabViewControllerTabStyle::Toolbar);
        let mut buttons = vec![];
        for (title, symbol, p) in [
            ("General", "gearshape", g),
            ("Outfits", "tshirt", o),
            ("Focus", "cup.and.saucer", f),
            ("Character", "heart", c),
            ("Collection", "shippingbox", v),
            ("About", "info.circle", a),
        ] {
            let title = NSString::from_str(title);
            let vc = NSViewController::new(mtm);
            vc.setView(&p.view);
            vc.setTitle(Some(&title));
            vc.setPreferredContentSize(NSSize::new(W, H));
            let item = NSTabViewItem::tabViewItemWithViewController(&vc);
            item.setLabel(&title);
            item.setImage(NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(symbol), Some(&title)).as_deref());
            tabs.addTabViewItem(&item);
            buttons.extend(p.buttons);
        }
        let win = NSWindow::windowWithContentViewController(&tabs);
        win.setStyleMask(NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable);
        win.setToolbarStyle(NSWindowToolbarStyle::Preference);
        unsafe { win.setReleasedWhenClosed(false) };
        // Open on the Space the user is looking at.
        win.setCollectionBehavior(NSWindowCollectionBehavior::MoveToActiveSpace);
        win.setContentSize(NSSize::new(W, H));
        win.center();
        Prefs { win, tabs, buttons, outfits: vec![], wardrobe, size, pep, note, noted: String::new(), quiet, tea, traits, days, records, finds, found, spots, shelf, gifts, version }
    }

    /// Fills the wardrobe: costumes, costumes from files, accessories.
    fn stock(&mut self, mtm: MainThreadMarker, target: &MenuTarget, lib: &Library) {
        let w = self.wardrobe.contentSize().width;
        let mut p = Page::new(mtm, target, w, 0.0);
        p.y = 10.0;
        let gap = (w - CELL.0 * COLUMNS as f64) / 2.0;
        let mut out = vec![];
        let mut section = |p: &mut Page, title: &str, all: Vec<(String, String, isize, Option<Retained<NSImage>>)>| {
            let l = p.text(title, 1, false);
            l.setFont(Some(&NSFont::boldSystemFontOfSize(12.0)));
            l.setFrameOrigin(NSPoint::new(gap + 6.0, l.frame().origin.y));
            let rows = all.len().div_ceil(COLUMNS);
            for (i, (name, tip, tag, img)) in all.into_iter().enumerate() {
                let b = unsafe { NSButton::buttonWithTitle_target_action(&NSString::from_str(&name), Some(target), Some(sel!(press:)), mtm) };
                b.setTag(tag);
                b.setBordered(false);
                b.setButtonType(NSButtonType::MomentaryChange);
                b.setImage(img.as_deref());
                b.setImagePosition(NSCellImagePosition::ImageAbove);
                b.setFont(Some(&NSFont::systemFontOfSize(11.0)));
                b.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
                b.setToolTip(Some(&NSString::from_str(if tip.is_empty() { &name } else { &tip })));
                b.setWantsLayer(true);
                if let Some(l) = b.layer() {
                    l.setCornerRadius(8.0);
                }
                let (col, row) = (i % COLUMNS, i / COLUMNS);
                b.setFrame(rect(gap + col as f64 * CELL.0 + 2.0, p.y + row as f64 * CELL.1, CELL.0 - 4.0, CELL.1 - 4.0));
                p.view.addSubview(&b);
                out.push(b);
            }
            p.y += rows as f64 * CELL.1 + 10.0;
        };
        let none = String::new;
        section(&mut p, "Costumes", Costume::ALL.iter().zip(tag::COSTUME..).map(|(c, t)| (c.label().into(), none(), t, thumb(*c, Accessory::None, None))).collect());
        if !lib.skins.is_empty() {
            let mine = lib.skins.iter().zip(skins_menu::SKIN..skins_menu::END);
            section(&mut p, "Your costumes", mine.map(|(s, t)| (s.name.clone(), skins_menu::tip(s), t, thumb(Costume::None, Accessory::None, Some(s.clone())))).collect());
        }
        section(&mut p, "Accessories", Accessory::ALL.iter().zip(tag::ACCESSORY..).map(|(a, t)| (a.label().into(), none(), t, thumb(Costume::None, *a, None))).collect());
        if !lib.errors.is_empty() {
            let text: Vec<_> = lib.errors.iter().take(skins_menu::MAX_ERRORS).map(|e| format!("⚠ {e}")).collect();
            let l = p.text(&text.join("\n"), text.len() * 2, true);
            let r = l.frame();
            l.setFrame(rect(gap + 6.0, r.origin.y, w - 2.0 * gap - 12.0, r.size.height));
        }
        p.view.setFrameSize(NSSize::new(w, p.y));
        self.wardrobe.setDocumentView(Some(&p.view));
        self.outfits = out;
    }

    fn turn(&self, page: isize, dark: bool) {
        let name = unsafe { if dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua } };
        self.win.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
        self.tabs.setSelectedTabViewItemIndex(page);
    }

    /// Draw a page to a PNG: the app may always look at its own window.
    fn shoot(&self, page: isize, dark: bool, dir: &str) {
        let Some(v) = self.win.contentView().and_then(|c| unsafe { c.superview() }) else { return };
        save(&v, &format!("{dir}/{page}{}.png", if dark { "-dark" } else { "" }));
        // The whole shelf, including what is scrolled out of sight.
        if let Some(all) = self.shelf.documentView().filter(|_| page == 4) {
            save(&all, &format!("{dir}/{page}{}-all.png", if dark { "-dark" } else { "" }));
        }
    }
}

fn save(v: &NSView, path: &str) {
    let Some(rep) = v.bitmapImageRepForCachingDisplayInRect(v.bounds()) else { return };
    v.cacheDisplayInRect_toBitmapImageRep(v.bounds(), &rep);
    if let Some(d) = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) } {
        if let Err(e) = std::fs::write(path, d.to_vec()) {
            eprintln!("{path}: {e}");
        }
    }
}

/// Runs its own loop, so it is called straight from the button, outside the main loop.
pub fn ask_new_life(mtm: MainThreadMarker) -> bool {
    let a = NSAlert::new(mtm);
    a.setMessageText(ns_string!("Start a new life?"));
    a.setInformativeText(ns_string!("The pet turns back into an egg and starts from nothing. It loses:\n\n• its age and the days you have spent together\n• its character and habits\n• the house and the flower\n• the whole collection\n• game records and learned tricks\n\nSettings and costumes stay. The app has no way back, but a copy of the old life is kept in the “past lives” folder next to the settings."));
    // Cancel comes first, so Return is harmless.
    a.addButtonWithTitle(ns_string!("Cancel"));
    a.addButtonWithTitle(ns_string!("Start a New Life")).setHasDestructiveAction(true);
    a.window().setLevel(26);
    a.runModal() == NSAlertSecondButtonReturn
}

fn open(url: &str) {
    if !NSURL::URLWithString(&NSString::from_str(url)).is_some_and(|u| NSWorkspace::sharedWorkspace().openURL(&u)) {
        eprintln!("could not open {url}");
    }
}

impl App {
    pub(super) fn open_prefs(&mut self) {
        helper::edit_menu(self.mtm);
        if self.prefs.is_none() {
            let mut p = Prefs::new(self.mtm, &self._target);
            p.stock(self.mtm, &self._target, &self.skins);
            self.prefs = Some(p);
        }
        // Login Items may have been changed in System Settings.
        self.helper.login = Some(crate::autostart::state());
        self.refresh_prefs();
        if let Some(p) = &self.prefs {
            #[allow(deprecated)]
            NSApplication::sharedApplication(self.mtm).activateIgnoringOtherApps(true);
            p.win.makeKeyAndOrderFront(None);
        }
    }

    /// The window is on screen, so clicks in it should be answered at once.
    pub(super) fn prefs_open(&self) -> bool {
        self.prefs.as_ref().is_some_and(|p| p.win.isVisible())
    }

    pub(super) fn restock_prefs(&mut self) {
        if let Some(p) = &mut self.prefs {
            p.stock(self.mtm, &self._target, &self.skins);
        }
    }

    pub(super) fn refresh_prefs(&mut self) {
        let Some(p) = &self.prefs else { return };
        let unix = yard::unix_now();
        let left = self.aide.minutes(unix);
        let login = self.helper.login.unwrap_or(State::Unavailable);
        for b in &p.buttons {
            let t = b.tag();
            b.setState(if self.is_on(t) { NSControlStateValueOn } else { NSControlStateValueOff });
            match t {
                tag::TEA_OFF => b.setEnabled(left.is_some() || self.aide.ready),
                tag::QUIET_OFF => b.setEnabled(self.aide.quiet_until > unix),
                tag::NOTE_OFF => b.setEnabled(!self.cfg.note.is_empty()),
                tag::UPDATE => {
                    b.setEnabled(!self.updater.busy());
                    let title = self.updater.button();
                    if b.title().to_string() != title || b.frame().origin.x == 0.0 {
                        b.setTitle(&NSString::from_str(&title));
                        b.sizeToFit();
                        b.setFrameOrigin(NSPoint::new((W - b.frame().size.width) / 2.0, b.frame().origin.y));
                    }
                }
                tag::OPEN_LOGIN => b.setHidden(login != State::Waiting),
                tag::LOGIN => b.setEnabled(login != State::Unavailable),
                _ => {}
            }
        }
        for b in &p.outfits {
            let on = self.is_on(b.tag());
            b.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
            if let Some(l) = b.layer() {
                let c = if on { NSColor::controlAccentColor().colorWithAlphaComponent(0.3) } else { NSColor::clearColor() };
                l.setBackgroundColor(Some(&c.CGColor()));
            }
        }
        p.size.setSelectedSegment(SIZES.iter().position(|s| s.0 as f64 == self.cfg.scale).map_or(-1, |i| i as isize));
        p.pep.setSelectedSegment(Pep::ALL.iter().position(|x| *x == self.cfg.pep).map_or(-1, |i| i as isize));
        set(&p.tea, &match left {
            Some(m) => format!("{m} min left. The pet will bring the cup to your cursor."),
            None if self.aide.ready || self.pet.serving() => "The tea is ready.".into(),
            None => "The pet will bring a cup when the time is up.".into(),
        });
        set(&p.quiet, &if self.aide.quiet_until > unix {
            format!("On until {}. The pet sleeps and ignores events.", aide::hhmm(self.aide.quiet_until))
        } else if self.aide.on_call() {
            "On: the microphone is in use.".into()
        } else {
            "Off.".into()
        });
        set(&p.traits, &self.pet.character.lines().join("\n"));
        let age = self.yard.age().filter(|_| !self.unborn()).map_or("Still in the egg".into(), crate::home::age_words);
        set(&p.days, &format!("{age}\n{}", self.pet.character.together()));
        set(&p.records, &self.records());
        set(&p.version, &self.updater.words());
        let kinds = self.yard.distinct();
        let lucky = Spot::lucky(self.world.month, self.world.day);
        set(&p.found, &format!("Found {kinds} of {}. Lucky place today: {}.", finds::ALL.len(), lucky.label()));
        for (s, l) in Spot::ALL.into_iter().zip(&p.spots) {
            let n = s.range().filter(|i| self.yard.count(*i) > 0).count();
            let mark = if n == finds::SET { "  ✓" } else { "" };
            let luck = if s == lucky { "  ★ lucky today: more finds, rare ones twice as likely" } else { "" };
            set(l, &format!("{}  {n}/{}{mark}{luck}", s.label(), finds::SET));
        }
        let gifts: Vec<_> = home::PORCH.iter().chain(&home::CREST).map(|(what, n)| if kinds >= *n { format!("{what} ✓") } else { format!("{what} at {n}") }).collect();
        set(&p.gifts, &format!("Rewards for the finished house: {}.", gifts.join(", ")));
        if p.noted != self.cfg.note {
            set(&p.note, &self.cfg.note);
        }
        if let Some(p) = &mut self.prefs {
            p.noted.clone_from(&self.cfg.note);
            for (i, (pic, name, shown)) in p.finds.iter_mut().enumerate() {
                let n = self.yard.count(i);
                if shown.replace(n) == Some(n) {
                    continue;
                }
                let f = &finds::ALL[i];
                pic.setImage(yard::icon(i, n > 0).as_deref());
                set(name, &match n {
                    0 => "???".into(),
                    1 => f.name.to_string(),
                    _ => format!("{} ×{n}", f.name),
                });
                let what = if n > 0 { f.name } else { "Not found yet" };
                let tip = NSString::from_str(&format!("{what} ({}, {})", finds::rarity(i).label().to_lowercase(), finds::spot(i).label()));
                pic.setToolTip(Some(&tip));
                name.setToolTip(Some(&tip));
            }
        }
    }

    /// Records and tricks from games with the cursor.
    fn records(&self) -> String {
        use crate::pet::play::{FIVES, Gesture, KEEPY, LEARNED};
        let n = &self.world.nest;
        let mut out = vec![];
        if n.best[KEEPY] > 0 {
            out.push(format!("ball kept up {} in a row", n.best[KEEPY]));
        }
        if n.best[FIVES] > 0 {
            out.push(format!("{} high fives in a row", n.best[FIVES]));
        }
        for (g, k) in Gesture::ALL.iter().zip(n.skill).filter(|x| x.1 > 0) {
            out.push(if k >= LEARNED { format!("{} learned", g.label()) } else { format!("{} {k}/{LEARNED}", g.label()) });
        }
        if out.is_empty() { "No records yet. Try Play with the cursor in the menu.".into() } else { out.join(", ") }
    }

    pub(super) fn open_prefs_at(&mut self, page: isize) {
        self.open_prefs();
        if let Some(p) = &self.prefs {
            p.tabs.setSelectedTabViewItemIndex(page);
        }
    }

    /// Commands that exist only in the window; `false` means not ours.
    pub(super) fn prefs_command(&mut self, t: isize) -> bool {
        match t {
            tag::SETTINGS => self.open_prefs(),
            tag::NOTE_SET => {
                let Some(p) = &mut self.prefs else { return true };
                self.cfg.note = aide::tidy(&p.note.stringValue().to_string());
                // Show the text the way it ended up on the sign.
                set(&p.note, &self.cfg.note);
                self.tune();
            }
            tag::OPEN_LOGIN => open("x-apple.systempreferences:com.apple.LoginItems-Settings.extension"),
            tag::OPEN_SITE => open(env!("CARGO_PKG_REPOSITORY")),
            tag::OPEN_DIR => skins_menu::open(&config::dir()),
            _ => return false,
        }
        true
    }

    /// `PET_SHOTS=dir`: save a picture of every settings page, light and dark, one a second.
    pub(super) fn shoot_prefs(&mut self) {
        let Some((n, dir)) = self.shots.take() else { return };
        if n == 0 {
            self.open_prefs();
        }
        let Some(p) = &self.prefs else { return };
        // The page had a second to settle after it was turned.
        if n > 0 {
            p.shoot((n - 1) % 6, n > 6, &dir);
        }
        if n < 12 {
            p.turn(n % 6, n >= 6);
        }
        if n < 12 {
            self.shots = Some((n + 1, dir));
        } else {
            println!("settings pages saved to {dir}");
        }
    }
}
