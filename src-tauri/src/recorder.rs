//! Captures the next key press for a new shortcut.
//!
//! A native monitor sees the press before the web view and the menus, so combinations such as
//! Command+W can be recorded, with the exact key code that Carbon needs.

use std::cell::RefCell;
use std::ptr::{self, NonNull};

use block2::RcBlock;
use dtvlv_core::{modifiers, KeyPress, Shortcut};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask};

thread_local! {
    static MONITOR: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
}

/// Swallows key presses and passes them on until [`stop`].
pub fn start(done: impl Fn(KeyPress) + 'static) {
    stop();
    let block = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: the event is valid during the callback.
        let event = unsafe { event.as_ref() };
        let modifiers = modifiers::from_event_flags(event.modifierFlags().0);
        done(Shortcut::from_key_press(event.keyCode().into(), modifiers));
        ptr::null_mut()
    });
    // SAFETY: the block returns null, which AppKit documents as "drop the event".
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &block)
    };
    MONITOR.set(monitor);
}

/// Stops listening.
pub fn stop() {
    if let Some(monitor) = MONITOR.take() {
        // SAFETY: it came from `addLocalMonitor…` and is removed once.
        unsafe { NSEvent::removeMonitor(&monitor) };
    }
}
