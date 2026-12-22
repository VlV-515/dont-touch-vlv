//! Menu bar icon and its menu.

use std::cell::RefCell;

use chrono::Local;
use dtvlv_core::{text, Language, Settings, Text};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{
    NSApplication, NSImage, NSMenu, NSMenuDelegate, NSMenuItem, NSSquareStatusItemLength,
    NSStatusBar, NSStatusItem,
};
use objc2_foundation::{
    NSCalendar, NSCalendarUnit, NSDateComponentsFormatter, NSDateComponentsFormatterUnitsStyle,
    NSLocale, NSString,
};

use crate::delegate::Delegate;

/// Longer shortcuts would make the menu too wide.
const LONGEST_SHORTCUT: usize = 8;
const SCHEDULE_TAG: isize = 100;

thread_local! {
    static ITEM: RefCell<Option<Retained<NSStatusItem>>> = const { RefCell::new(None) };
}

/// What a menu item does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Lock = 1,
    Preferences,
    About,
    Quit,
}

impl Choice {
    const ALL: [Self; 4] = [Self::Lock, Self::Preferences, Self::About, Self::Quit];

    /// The number that AppKit keeps in the menu item.
    pub fn from_tag(tag: isize) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| *choice as isize == tag)
    }
}

/// Makes the icon and the menu match the settings and the lock.
pub fn update(settings: &Settings, locked: bool, mtm: MainThreadMarker) {
    let item = ITEM.take().unwrap_or_else(|| {
        NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength)
    });
    if let Some(button) = item.button(mtm) {
        let state = text(settings.language, if locked { Text::Locked } else { Text::Unlocked });
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(settings.icon.symbol(locked)),
            Some(&NSString::from_str(state)),
        );
        button.setImage(image.as_deref());
        button.setToolTip(Some(&NSString::from_str("Dont Touch vlv")));
    }
    item.setMenu(Some(&menu(settings, locked, mtm)));
    ITEM.set(Some(item));
}

fn menu(settings: &Settings, locked: bool, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let t = |key| text(settings.language, key);
    let menu = NSMenu::new(mtm);
    // Otherwise AppKit turns every item with a target back on.
    menu.setAutoenablesItems(false);
    menu.addItem(&label(t(if locked { Text::Locked } else { Text::ReadyToLock }), mtm));
    let schedule = label("", mtm);
    schedule.setTag(SCHEDULE_TAG);
    menu.addItem(&schedule);

    let add = |choice, title: &str, key: &str| {
        let item = choice_item(choice, title, key, mtm);
        item.setEnabled(!locked);
        menu.addItem(&item);
    };
    add(Choice::Lock, &lock_title(settings), "");
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add(Choice::Preferences, t(Text::Preferences), ",");
    add(Choice::About, t(Text::AboutDontTouch), "");
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add(Choice::Quit, t(Text::Quit), "q");

    let delegate = NSApplication::sharedApplication(mtm).delegate().and_then(|delegate| {
        let object: Retained<AnyObject> = delegate.into();
        object.downcast::<Delegate>().ok()
    });
    if let Some(delegate) = delegate {
        // The menu keeps a weak reference, and the delegate lives as long as the app.
        let delegate: &ProtocolObject<dyn NSMenuDelegate> = ProtocolObject::from_ref(&*delegate);
        menu.setDelegate(Some(delegate));
    }
    menu
}

fn lock_title(settings: &Settings) -> String {
    let title = text(settings.language, Text::LockNow);
    match settings.shortcut.map(|shortcut| shortcut.display_text()) {
        Some(keys) if keys.chars().count() <= LONGEST_SHORTCUT => format!("{title} ({keys})"),
        _ => title.to_owned(),
    }
}

fn label(title: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    item.setEnabled(false);
    item
}

fn choice_item(
    choice: Choice,
    title: &str,
    key: &str,
    mtm: MainThreadMarker,
) -> Retained<NSMenuItem> {
    let item = label(title, mtm);
    item.setTag(choice as isize);
    item.setKeyEquivalent(&NSString::from_str(key));
    let delegate = NSApplication::sharedApplication(mtm).delegate();
    let target: Option<&AnyObject> = delegate.as_deref().map(AsRef::as_ref);
    // SAFETY: the delegate implements `choose:` and lives as long as the app.
    unsafe {
        item.setTarget(target);
        item.setAction(Some(sel!(choose:)));
    }
    item
}

/// Writes how long until the schedule starts or ends. AppKit asks when the menu opens.
pub fn update_schedule(menu: &NSMenu, settings: &Settings) {
    if let Some(item) = menu.itemWithTag(SCHEDULE_TAG) {
        let (key, seconds) = settings.schedule.menu_text(&Local::now());
        let left = seconds.map(|s| duration(s, settings.language)).unwrap_or_default();
        let title = text(settings.language, key).replace("%@", &left);
        item.setTitle(&NSString::from_str(&title));
    }
}

/// At most two units, such as `1 hr, 5 min`.
fn duration(seconds: f64, language: Language) -> String {
    let calendar = NSCalendar::currentCalendar();
    let locale = NSLocale::localeWithLocaleIdentifier(&NSString::from_str(language.raw_value()));
    calendar.setLocale(Some(&locale));
    let formatter = NSDateComponentsFormatter::new();
    formatter.setCalendar(Some(&calendar));
    formatter.setAllowedUnits(NSCalendarUnit::Day | NSCalendarUnit::Hour | NSCalendarUnit::Minute);
    formatter.setUnitsStyle(NSDateComponentsFormatterUnitsStyle::Short);
    formatter.setMaximumUnitCount(2);
    formatter.stringFromTimeInterval(seconds).map(|s| s.to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_survives_its_tag() {
        for choice in Choice::ALL {
            assert_eq!(Choice::from_tag(choice as isize), Some(choice));
        }
        assert_eq!(Choice::from_tag(SCHEDULE_TAG), None);
        assert_eq!(Choice::from_tag(0), None);
    }

    #[test]
    fn the_menu_shows_short_shortcuts() {
        let mut settings = Settings::default();
        assert_eq!(lock_title(&settings), "Lock Now (⌥⌘L)");
        settings.shortcut = None;
        settings.language = Language::Spanish;
        assert_eq!(lock_title(&settings), "Bloquear ahora");
    }

    #[test]
    fn durations_follow_the_language() {
        assert_eq!(duration(3900.0, Language::English), "1 hr, 5 min");
        assert_eq!(duration(180_000.0, Language::Spanish), "2 d y 2 h");
    }
}
