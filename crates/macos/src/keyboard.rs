//! The current keyboard layout, and whether macOS is hiding the keyboard from apps.

use std::ffi::c_void;
use std::ptr;

use dtvlv_core::Layout;

const KEYS: u16 = 128;
const KEY_DOWN: u16 = 0;
const SHIFT: u32 = 1 << 1;
const NO_DEAD_KEYS: u32 = 1;

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    static kTISPropertyUnicodeKeyLayoutData: *const c_void;
    fn TISCopyCurrentKeyboardLayoutInputSource() -> *mut c_void;
    fn TISGetInputSourceProperty(source: *mut c_void, key: *const c_void) -> *const c_void;
    fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const c_void,
        key: u16,
        action: u16,
        modifiers: u32,
        keyboard_type: u32,
        options: u32,
        dead_key_state: *mut u32,
        capacity: usize,
        length: *mut usize,
        text: *mut u16,
    ) -> i32;
    fn IsSecureEventInputEnabled() -> u8;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
    fn CFRelease(object: *const c_void);
}

/// Reads the layout. Call on the main thread, where macOS requires it.
///
/// Input methods without a layout give an empty one, which means the US positions.
pub fn current_layout() -> Layout {
    // SAFETY: the source is released once, after the last use of the data it owns. A property
    // of an input source is a CFData, whose bytes are the layout that UCKeyTranslate expects.
    unsafe {
        let source = TISCopyCurrentKeyboardLayoutInputSource();
        if source.is_null() {
            return Layout::default();
        }
        let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
        let layout = if data.is_null() {
            Layout::default()
        } else {
            let bytes = CFDataGetBytePtr(data).cast();
            Layout::new((0..KEYS).map(|k| [0, SHIFT].map(|m| character(bytes, k, m))).collect())
        };
        CFRelease(source);
        layout
    }
}

/// # Safety
///
/// `layout` must point to the data of a Unicode keyboard layout.
unsafe fn character(layout: *const c_void, key: u16, modifiers: u32) -> Option<char> {
    let (mut dead, mut length, mut text) = (0, 0, [0u16; 4]);
    // SAFETY: the caller gives a valid layout, and every out pointer lives through the call.
    let status = unsafe {
        UCKeyTranslate(
            layout,
            key,
            KEY_DOWN,
            modifiers,
            LMGetKbdType().into(),
            NO_DEAD_KEYS,
            &mut dead,
            text.len(),
            &mut length,
            ptr::from_mut(&mut text).cast(),
        )
    };
    let mut characters = char::decode_utf16(text.into_iter().take(length)).flatten();
    if status == 0 {
        characters.next()
    } else {
        None
    }
}

/// Whether a password field, or an app, keeps the keyboard private.
///
/// macOS then hides key presses from every other app, so an unlock code could not be read.
pub fn is_secure_input_on() -> bool {
    // SAFETY: takes no arguments and only reads a flag.
    unsafe { IsSecureEventInputEnabled() != 0 }
}

#[cfg(test)]
mod tests {
    use dtvlv_core::describe;

    #[test]
    fn the_layout_has_names_for_letters() {
        // Return never comes from the layout, in any keyboard.
        assert_eq!(describe(36, 0, &super::current_layout()), "RETURN");
    }
}
