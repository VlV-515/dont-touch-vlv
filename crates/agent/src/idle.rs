//! The periodic check, and how long the Mac has been without input.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};

const SECONDS: f64 = 10.0;
/// Lets macOS join this check with others and save energy.
const TOLERANCE: f64 = 1.0;
/// `kCGAnyInputEventType`.
const ANY_INPUT: CGEventType = CGEventType(u32::MAX);

/// Runs `check` periodically, on the main thread.
pub fn start(check: fn()) {
    let block = RcBlock::new(move |_: NonNull<NSTimer>| check());
    // SAFETY: the timer runs on the main run loop, the thread that owns the block.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(SECONDS, true, &block);
        timer.setTolerance(TOLERANCE);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
    }
}

/// Seconds since the last key, click or movement in this session.
pub fn seconds() -> f64 {
    CGEventSource::seconds_since_last_event_type(
        CGEventSourceStateID::CombinedSessionState,
        ANY_INPUT,
    )
}
