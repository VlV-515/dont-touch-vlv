//! The Accessibility permission.

use objc2_application_services::{
    kAXTrustedCheckOptionPrompt, AXIsProcessTrusted, AXIsProcessTrustedWithOptions,
};
use objc2_core_foundation::{CFBoolean, CFDictionary};

/// Whether the user granted the permission.
pub fn is_trusted() -> bool {
    // SAFETY: takes no arguments and only reads the permission.
    unsafe { AXIsProcessTrusted() }
}

/// Shows the macOS dialog that leads to the permission.
pub fn request() {
    // SAFETY: the key is a constant of the framework and the value a CFBoolean, as documented.
    unsafe {
        let options =
            CFDictionary::from_slices(&[kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)]);
        AXIsProcessTrustedWithOptions(Some(options.as_opaque()));
    }
}
