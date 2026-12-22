//! Receives the events of the application and of its menu.

use dtvlv_core::Pane;
use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{define_class, msg_send, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSMenu, NSMenuDelegate, NSMenuItem};
use objc2_foundation::{NSNotification, NSObjectProtocol};

use crate::status_item::{self, Choice};
use crate::{lock, preferences, By};

define_class!(
    // SAFETY: NSObject has no subclassing requirements and the class does not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    pub struct Delegate;

    // SAFETY: NSObjectProtocol has no safety requirements.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the methods have the signatures that the protocol declares.
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _: &NSNotification) {
            crate::start(self.mtm());
        }

        #[unsafe(method(applicationWillTerminate:))]
        fn will_terminate(&self, _: &NSNotification) {
            crate::stop();
        }

        /// Opening the app again shows Preferences, also when the menu bar has no room.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn should_handle_reopen(&self, _: &NSApplication, _: bool) -> bool {
            if !lock::is_active() {
                preferences::show(Pane::General);
            }
            false
        }
    }

    // SAFETY: the method has the signature that the protocol declares.
    unsafe impl NSMenuDelegate for Delegate {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            status_item::update_schedule(menu, &crate::settings());
        }
    }

    impl Delegate {
        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            match Choice::from_tag(item.tag()) {
                Some(Choice::Lock) => crate::lock(By::User),
                Some(Choice::Preferences) => preferences::show(Pane::General),
                Some(Choice::About) => preferences::show(Pane::About),
                Some(Choice::Quit) => NSApplication::sharedApplication(self.mtm()).terminate(None),
                None => {}
            }
        }
    }
);

impl Delegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: `init` of NSObject takes no arguments.
        unsafe { msg_send![super(this), init] }
    }
}
