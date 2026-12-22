//! Swallows the input of the session until the code is typed.
//!
//! An event tap on its own thread, so nothing the app does can delay it: macOS turns off a tap
//! that is slow to answer, and input would get through.

use std::cell::{OnceCell, RefCell};
use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};

use dtvlv_core::{now, Kind, Layout, Lock, Passcode, Session};
use objc2_core_foundation::{kCFRunLoopDefaultMode, CFMachPort, CFRetained, CFRunLoop};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventTapProxy, CGEventType,
};

/// Keys, buttons, movement, scroll and tablets, by their `CGEventType` numbers.
const INPUT: [u32; 16] = [1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 22, 23, 24, 25, 26, 27];
/// Media keys such as volume and brightness, and trackpad gestures, by their `NSEventType`
/// numbers. Version 1 let them through.
const SYSTEM: [u32; 7] = [14, 18, 29, 30, 31, 32, 34];

/// How often the thread checks that the tap still works.
const CHECK_SECONDS: f64 = 1.0;

/// How a lock ended.
pub struct Ended {
    pub session: Session,
    /// False when it was stopped without the code.
    pub unlocked: bool,
}

struct Active {
    thread: JoinHandle<Ended>,
    run_loop: SharedRunLoop,
    stopping: Arc<AtomicBool>,
}

struct SharedRunLoop(CFRetained<CFRunLoop>);

// SAFETY: it is only used for CFRunLoopStop, which is documented as thread safe, and for
// reference counting, which is atomic.
unsafe impl Send for SharedRunLoop {}

thread_local! {
    static ACTIVE: RefCell<Option<Active>> = const { RefCell::new(None) };
}

/// Whether the input is locked.
pub fn is_active() -> bool {
    ACTIVE.with_borrow(Option::is_some)
}

/// Starts to swallow the input; false when macOS does not allow it.
pub fn start(passcode: &Passcode, layout: Layout) -> bool {
    let lock = Lock::new(passcode, layout, now());
    let stopping = Arc::new(AtomicBool::new(false));
    let (ready, started) = mpsc::channel();
    let thread = thread::Builder::new().name("lock".into()).spawn({
        let stopping = stopping.clone();
        move || run(lock, &stopping, &ready)
    });
    // The channel closes without a message when the tap could not be created.
    let (Ok(thread), Ok(run_loop)) = (thread, started.recv()) else { return false };
    ACTIVE.set(Some(Active { thread, run_loop, stopping }));
    true
}

/// Ends the lock, if there is one, and waits for its record.
pub fn finish() -> Option<Ended> {
    let active = ACTIVE.take()?;
    active.stopping.store(true, Ordering::Release);
    active.run_loop.0.stop();
    active.thread.join().ok()
}

/// What the callback uses. It never leaves the thread of the tap.
struct State {
    lock: RefCell<Option<Lock>>,
    unlocked: RefCell<Option<Session>>,
    tap: OnceCell<CFRetained<CFMachPort>>,
}

fn run(lock: Lock, stopping: &AtomicBool, ready: &mpsc::Sender<SharedRunLoop>) -> Ended {
    let state = State {
        lock: RefCell::new(Some(lock)),
        unlocked: RefCell::new(None),
        tap: OnceCell::new(),
    };
    let started = listen(&state).and_then(|()| CFRunLoop::current());
    if let Some(run_loop) = started {
        if ready.send(SharedRunLoop(run_loop)).is_ok() {
            swallow(&state, stopping);
            crate::on_main(crate::lock_ended);
        }
    }
    if let Some(tap) = state.tap.get() {
        CGEvent::tap_enable(tap, false);
        // Without this, macOS keeps one unused tap for every lock.
        tap.invalidate();
    }
    match (state.unlocked.take(), state.lock.take()) {
        (Some(session), _) => Ended { session, unlocked: true },
        (None, Some(lock)) => Ended { session: lock.stop(now()), unlocked: false },
        (None, None) => unreachable!("the lock only leaves the state to become a session"),
    }
}

/// Creates the tap and connects it to this thread.
fn listen(state: &State) -> Option<()> {
    let mask = INPUT.iter().chain(&SYSTEM).fold(0, |mask, kind| mask | 1 << kind);
    // SAFETY: `on_event` has the expected signature, and `state` outlives the tap, which is
    // invalidated in `run` before the state is dropped.
    let tap = unsafe {
        CGEvent::tap_create(
            CGEventTapLocation::SessionEventTap,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::Default,
            mask,
            Some(on_event),
            ptr::from_ref(state).cast_mut().cast(),
        )
    }?;
    let source = CFMachPort::new_run_loop_source(None, Some(&tap), 0)?;
    // SAFETY: a constant of the framework.
    let mode = unsafe { kCFRunLoopDefaultMode };
    CFRunLoop::current()?.add_source(Some(&source), mode);
    CGEvent::tap_enable(&tap, true);
    let _ = state.tap.set(tap);
    Some(())
}

/// Runs until the code, a stop, or the end of the permission.
fn swallow(state: &State, stopping: &AtomicBool) {
    let Some(tap) = state.tap.get() else { return };
    // SAFETY: a constant of the framework.
    let mode = unsafe { kCFRunLoopDefaultMode };
    while state.unlocked.borrow().is_none() && !stopping.load(Ordering::Acquire) {
        CFRunLoop::run_in_mode(mode, CHECK_SECONDS, false);
        if !tap.is_valid() {
            return;
        }
        if state.unlocked.borrow().is_none() && !CGEvent::tap_is_enabled(tap) {
            CGEvent::tap_enable(tap, true);
            if !CGEvent::tap_is_enabled(tap) {
                return;
            }
        }
    }
}

unsafe extern "C-unwind" fn on_event(
    _: CGEventTapProxy,
    kind: CGEventType,
    event: NonNull<CGEvent>,
    state: *mut c_void,
) -> *mut CGEvent {
    // SAFETY: `listen` passed a State that outlives the tap, used only on this thread.
    let state = unsafe { &*state.cast::<State>() };
    let pass = event.as_ptr();
    if kind == CGEventType::TapDisabledByTimeout || kind == CGEventType::TapDisabledByUserInput {
        if let Some(tap) = state.tap.get() {
            CGEvent::tap_enable(tap, true);
        }
        return pass;
    }
    let mut lock = state.lock.borrow_mut();
    // Unlocked, but this event was already on its way.
    let Some(active) = lock.as_mut() else { return pass };
    // SAFETY: the event is valid during the callback.
    let event = unsafe { event.as_ref() };
    if kind == CGEventType::KeyDown {
        let code = field(event, CGEventField::KeyboardEventKeycode);
        if active.key(code, CGEvent::flags(Some(event)).0, now()) {
            state.unlocked.replace(lock.take().map(|lock| lock.unlock(now())));
            if let Some(run_loop) = CFRunLoop::current() {
                run_loop.stop();
            }
        }
    } else if let Some(kind) = recorded(kind, event) {
        active.record(kind, now());
    }
    ptr::null_mut()
}

fn field(event: &CGEvent, field: CGEventField) -> i64 {
    CGEvent::integer_value_field(Some(event), field)
}

/// What the activity calls an event, if it keeps it.
fn recorded(kind: CGEventType, event: &CGEvent) -> Option<Kind> {
    match kind {
        CGEventType::LeftMouseDown => Some(Kind::PrimaryClick),
        CGEventType::RightMouseDown => Some(Kind::SecondaryClick),
        CGEventType::OtherMouseDown => Some(Kind::OtherClick),
        CGEventType::ScrollWheel => {
            // Small trackpad movements only have points. Sideways ones are not recorded: version 1
            // called them "up".
            let lines = field(event, CGEventField::ScrollWheelEventDeltaAxis1);
            let points = field(event, CGEventField::ScrollWheelEventPointDeltaAxis1);
            match if lines == 0 { points } else { lines } {
                0 => None,
                1.. => Some(Kind::ScrollUp),
                _ => Some(Kind::ScrollDown),
            }
        }
        _ => None,
    }
}
