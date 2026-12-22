//! Dont Touch vlv: input lock, global shortcut, idle lock, keep-awake and menu bar.
//!
//! This is the process that stays open, so it has no web view. Preferences run in their own
//! process, see [`preferences`]. The rules live in `dtvlv-core`; calls to macOS need `unsafe`,
//! and every block states why it is sound.
//!
//! All state changes happen on the main thread. Only the event tap has a thread, see [`lock`].
#![warn(clippy::undocumented_unsafe_blocks)]

mod delegate;
mod hotkey;
mod idle;
mod lock;
mod overlay;
mod power;
mod preferences;
mod status_item;

use std::cell::{Cell, RefCell};
use std::thread;

use block2::RcBlock;
use chrono::Local;
use dtvlv_core::{Pane, Request, Session, Settings, Text, Toggle};
use dtvlv_macos::{accessibility, activity, keyboard, login_item, sound, store::Store};
use objc2::runtime::ProtocolObject;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
use objc2_foundation::NSOperationQueue;

thread_local! {
    static SETTINGS: RefCell<Settings> = RefCell::new(Settings::default());
    /// The idle lock asks for the permission once, not on every check.
    static ASKED_WHILE_IDLE: Cell<bool> = const { Cell::new(false) };
}

/// Who wants to lock.
#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    User,
    Inactivity,
}

fn main() {
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    // The application only keeps a weak reference; this one lives until the app quits.
    let delegate = delegate::Delegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}

fn settings() -> Settings {
    SETTINGS.with_borrow(Clone::clone)
}

/// Runs once, when macOS finishes launching the app.
fn start(mtm: MainThreadMarker) {
    hotkey::install(|| lock(By::User));
    reload(mtm, false);
    let settings = settings();
    // Preferences repeat this and show the reason if it fails.
    if let Err(error) = login_item::set(settings.is_on(Toggle::LaunchAtLogin)) {
        eprintln!("login item: {error}");
    }
    idle::start(tick);
    if settings.is_on(Toggle::ShowPreferencesOnLaunch) {
        preferences::show(Pane::General);
    }
}

/// Reads the stored settings and applies them.
///
/// While recording, the registered shortcut must reach the recorder instead of locking.
fn reload(mtm: MainThreadMarker, recording: bool) {
    SETTINGS.set(Store::standard().load());
    refresh(mtm, recording);
}

/// Makes the shortcut, keep-awake and the menu match the settings and the lock.
fn refresh(mtm: MainThreadMarker, recording: bool) {
    let settings = settings();
    let locked = lock::is_active();
    let shortcut = settings.shortcut.filter(|_| !recording && !locked);
    let accepted = hotkey::register(shortcut);
    preferences::tell(if accepted { Request::ShortcutReady } else { Request::ShortcutTaken });
    keep_awake(&settings);
    status_item::update(&settings, locked, mtm);
}

fn keep_awake(settings: &Settings) {
    power::keep_awake(
        settings.is_on(Toggle::KeepMacAwake) && settings.schedule.allows(&Local::now()),
    );
}

/// Every few seconds: the schedule may have changed, or the Mac may be idle.
fn tick() {
    let settings = settings();
    keep_awake(&settings);
    let limit = f64::from(settings.idle_minutes()) * 60.0;
    if settings.is_on(Toggle::IdleLock)
        && !lock::is_active()
        && settings.schedule.allows(&Local::now())
        && idle::seconds() >= limit
    {
        lock(By::Inactivity);
    }
}

/// Locks the input, or explains why not.
fn lock(by: By) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    if lock::is_active() {
        return;
    }
    let settings = settings();
    if !settings.passcode.is_typable() {
        return refuse(by, Pane::Security, Some(Text::PasscodeUnusable));
    }
    if !accessibility::is_trusted() {
        return refuse(by, Pane::General, None);
    }
    // The code could not be read, and the mouse would stay locked.
    if keyboard::is_secure_input_on() {
        if by == By::User {
            overlay::show(overlay::Art::Warning, Text::CannotLock, Text::SecureInput, &settings);
        }
        return;
    }
    if !lock::start(&settings.passcode, keyboard::current_layout()) {
        return refuse(by, Pane::General, None);
    }
    ASKED_WHILE_IDLE.set(false);
    preferences::close();
    refresh(mtm, false);
    sound::play(settings.lock_sound);
}

fn refuse(by: By, pane: Pane, reason: Option<Text>) {
    if by == By::Inactivity && ASKED_WHILE_IDLE.replace(true) {
        return;
    }
    if let Some(reason) = reason {
        overlay::show(overlay::Art::Warning, Text::CannotLock, reason, &settings());
    }
    preferences::show(pane);
}

/// The lock ended: with the code, or because macOS took the permission away.
fn lock_ended(mtm: MainThreadMarker) {
    let Some(ended) = lock::finish() else { return };
    refresh(mtm, false);
    if ended.unlocked {
        let settings = settings();
        sound::play(settings.unlock_sound);
        overlay::show(
            overlay::Art::Unlocked,
            Text::UnlockedTitle,
            Text::UnlockedSubtitle,
            &settings,
        );
    }
    thread::spawn(move || save(ended.session));
}

fn save(session: Session) {
    if let Err(error) = activity::add(&activity::standard(), session) {
        eprintln!("activity: {error}");
    }
}

/// Runs before the app quits.
fn stop() {
    if let Some(ended) = lock::finish() {
        save(ended.session);
    }
    hotkey::register(None);
    power::keep_awake(false);
    preferences::close();
}

fn on_main(work: impl Fn(MainThreadMarker) + Send + 'static) {
    let block = RcBlock::new(move || {
        if let Some(mtm) = MainThreadMarker::new() {
            work(mtm);
        }
    });
    // SAFETY: the closure is Send, and the main queue runs it on the main thread.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&block) };
}
