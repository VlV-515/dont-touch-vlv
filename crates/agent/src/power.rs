//! Keeps the Mac and its display awake.

use std::cell::Cell;

use objc2_core_foundation::CFString;
use objc2_io_kit::{IOPMAssertionCreateWithName, IOPMAssertionRelease};

const LEVEL_ON: u32 = 255;
const KINDS: [&str; 2] = ["PreventUserIdleSystemSleep", "PreventUserIdleDisplaySleep"];

thread_local! {
    static HELD: Cell<Option<[u32; 2]>> = const { Cell::new(None) };
}

/// Holds or releases the power assertions; does nothing when they already match.
pub fn keep_awake(on: bool) {
    match (HELD.get(), on) {
        (None, true) => HELD.set(hold()),
        (Some(held), false) => {
            HELD.set(None);
            held.into_iter().for_each(release);
        }
        _ => {}
    }
}

/// Both assertions or none.
fn hold() -> Option<[u32; 2]> {
    match KINDS.map(create) {
        [Some(system), Some(display)] => Some([system, display]),
        partial => {
            partial.into_iter().flatten().for_each(release);
            None
        }
    }
}

fn create(kind: &'static str) -> Option<u32> {
    let mut id = 0;
    // SAFETY: both strings are valid and `id` is a valid out pointer.
    let status = unsafe {
        IOPMAssertionCreateWithName(
            Some(&CFString::from_static_str(kind)),
            LEVEL_ON,
            Some(&CFString::from_static_str("Dont Touch vlv is running")),
            &mut id,
        )
    };
    (status == 0).then_some(id)
}

fn release(id: u32) {
    IOPMAssertionRelease(id);
}
